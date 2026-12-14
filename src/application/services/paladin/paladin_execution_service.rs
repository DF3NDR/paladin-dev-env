//! Paladin Execution Service
//!
//! This module provides the core execution service for Paladins, handling LLM interactions,
//! retry logic, circuit breaking, timeout enforcement, and execution metadata tracking.
//!
//! # Overview
//!
//! The `PaladinExecutionService` orchestrates the execution of a Paladin's reasoning loop,
//! wrapping LLM calls with resilience patterns including:
//! - Exponential backoff retry logic
//! - Circuit breaker pattern for fault tolerance
//! - Timeout enforcement
//! - Stop word detection
//! - Execution metadata tracking
//!
//! # Examples
//!
//! ```rust,no_run
//! use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
//! use paladin::application::services::paladin::paladin_builder::PaladinBuilder;
//! use paladin::infrastructure::resilience::circuit_breaker::CircuitBreaker;
//! use paladin_ports::output::llm_port::LlmPort;
//! use std::sync::Arc;
//! use std::time::Duration;
//!
//! # async fn example(llm_port: Arc<dyn LlmPort>) -> Result<(), Box<dyn std::error::Error>> {
//! // Create circuit breaker
//! let circuit_breaker = Arc::new(CircuitBreaker::new(3, 2, Duration::from_secs(30)));
//!
//! // Create execution service
//! let service = PaladinExecutionService::new(llm_port.clone(), circuit_breaker, None, None);
//!
//! // Build paladin
//! let paladin = PaladinBuilder::new(llm_port)
//!     .system_prompt("You are a helpful assistant")
//!     .max_loops(5)
//!     .retry_attempts(3)
//!     .timeout_seconds(300)
//!     .build().await?;
//!
//! // Execute
//! let result = service.execute(&paladin, "What is Rust?").await?;
//! println!("Output: {}", result.output);
//! println!("Loops: {}, Tokens: {}", result.loop_count, result.usage.total_tokens);
//! # Ok(())
//! # }
//! ```

use crate::application::services::arsenal::composite_arsenal::CompositeArsenalPort;
use crate::application::services::arsenal::vault_tools::VaultTools;
use crate::application::services::paladin::error::PaladinError;
use crate::application::services::paladin::handoff_service::HandoffService;
use crate::application::services::paladin::middleware::{
    BeforeOutcome, ExecutionMiddleware, LlmResponseView, ModelCallContext, PromptAssembly,
    ToolCallContext, ToolCallKind, ToolFlow, run_after, run_around_tool, run_before,
};
use crate::application::services::paladin::planning_service::PlanningService;
use crate::application::services::paladin::prompt_generation_service::PromptGenerationService;
use crate::application::services::paladin::vault_confined::ConfinedVault;
use crate::application::services::sanctum::memory_extraction_service::{
    MemoryExtractionService, MemoryExtractionStrategy,
};
use crate::application::services::sanctum::rag_retrieval_service::{
    RagRetrievalResult, RagRetrievalService, rag_omission_marker,
};
use crate::config::agent_runtime::{ToolErrorConfig, ToolErrorMode};
use crate::core::base::entity::Entity;
use crate::core::platform::container::arsenal::{ArmamentCall, ArsenalError};
use crate::core::platform::container::garrison::{ConversationRole, GarrisonEntry};
use crate::core::platform::container::heartbeat::HeartbeatHandle;
use crate::core::platform::container::herald::{ExecutionMetadata, Herald};
use crate::core::platform::container::paladin::Paladin;
use crate::core::platform::container::prompt::{
    PromptData, PromptItem, PromptParameters, PromptType, UserPrompt,
};
#[cfg(feature = "vision")]
use crate::core::platform::container::vision::VisionContent;
use crate::infrastructure::adapters::arsenal::tool_result_formatter::ToolResultFormatter;
use crate::infrastructure::resilience::circuit_breaker::CircuitBreaker;
use log::{debug, error, info, warn};
use paladin_battalion::llm_failure::to_paladin_error;
use paladin_core::platform::container::allowance::{AllowanceWarning, DerivedTokenBudget};
use paladin_core::platform::container::cost::{Cost, CostTally};
use paladin_core::platform::container::run::RunId;
use paladin_core::platform::container::run_scope::RunScope;
use paladin_core::platform::container::structured::render_instruction_block;
use paladin_core::platform::container::transience::Transience;
use paladin_core::platform::container::treasury_ledger::{
    LedgerScope, SettleOutcome, SettleRequest, SettlementKey,
};
use paladin_core::platform::container::vault::Namespace;
use paladin_core::platform::container::waypoint::NodeId;
use paladin_llm::fallback::SERVED_BY_METADATA_KEY;
use paladin_llm::registry::UNPROFILED_MODEL_METADATA_KEY;
use paladin_llm::sampling::PARAMS_OMITTED_METADATA_KEY;
use paladin_ports::output::arsenal_port::ArsenalPort;
use paladin_ports::output::garrison_port::GarrisonPort;
use paladin_ports::output::llm_port::{
    BilledUsage, FunctionCall, LlmPort, LlmRequest, ResponseFormat,
};
use paladin_ports::output::orchestrator_port::OrchestratorPort;
use paladin_ports::output::paladin_executor_port::PaladinExecutorPort;
use paladin_ports::output::paladin_port::{
    ChunkMetadata, PaladinResult, PaladinStream, PaladinStreamChunk, StopReason,
};
use paladin_ports::output::spend_scope::{
    ATTEMPT_SPEND, HOPPED_BILLS, HoppedBills, SpendScope, cut_in_flight_failure,
    record_incurred_spend,
};
use paladin_ports::output::streaming_executor_port::StreamingExecutorPort;
use paladin_ports::output::structured_executor_port::{
    Structured, StructuredExecutorPort, StructuredOptions, run_structured,
};
use paladin_ports::output::token_counter_port::TokenCounterPort;
use paladin_ports::output::trace_sink_port::{
    MiddlewareAction, NodeProgressKind, TraceEmitter, TraceEvent, current_trace_emitter,
};
use paladin_ports::output::treasury_ledger_port::TreasuryLedgerPort;
use paladin_ports::output::vault_port::VaultPort;
#[cfg(feature = "vision")]
use paladin_ports::output::vision_port::VisionPort;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::mpsc;
use tokio::time::{Duration, sleep, timeout};

/// Paladin Execution Service
///
/// Orchestrates the execution of Paladin reasoning loops with resilience patterns.
///
/// # Features
///
/// - **Retry Logic**: Exponential backoff (100ms, 200ms, 400ms, etc.)
/// - **Circuit Breaker**: Prevents cascading failures
/// - **Timeout Enforcement**: Respects configured timeout limits
/// - **Stop Word Detection**: Halts execution on detected stop words
/// - **Metadata Tracking**: Records execution time, loops, and token usage
/// - **Memory Management**: Stores conversation history in Garrison when provided
///
/// # Thread Safety
///
/// This service is thread-safe and can be shared across threads using `Arc<PaladinExecutionService>`.
pub struct PaladinExecutionService {
    /// LLM port for model interactions
    llm_port: Arc<dyn LlmPort>,

    /// Circuit breaker for fault tolerance
    circuit_breaker: Arc<CircuitBreaker>,

    /// Optional Garrison for conversation memory
    garrison: Option<Arc<dyn GarrisonPort>>,

    /// Optional Arsenal for tool execution
    arsenal: Option<Arc<dyn ArsenalPort>>,

    /// Optional Herald for output formatting
    herald: Option<Arc<dyn Herald>>,

    /// Tool result formatter for context injection
    formatter: ToolResultFormatter,

    /// Optional RAG retrieval service for context augmentation
    rag_retrieval_service: Option<Arc<RagRetrievalService>>,

    /// Optional memory extraction service for storing important information
    memory_extraction_service: Option<Arc<MemoryExtractionService>>,

    /// Vision adapters registry (provider name → adapter)
    #[cfg(feature = "vision")]
    vision_adapters: HashMap<String, Arc<dyn VisionPort>>,

    /// Optional planning service for autonomous task decomposition (Layer 1)
    planning_service: Option<Arc<PlanningService>>,

    /// Optional prompt generation service for dynamic system prompts (Layer 1)
    prompt_generation_service: Option<Arc<PromptGenerationService>>,

    /// Optional handoff service for agent delegation (Layer 3)
    handoff_service: Option<Arc<HandoffService>>,

    /// Optional Agent → Orchestrator bridge port for scheduling jobs, queuing
    /// items, firing events, and sending notifications from agent execution.
    orchestrator_port: Option<Arc<dyn OrchestratorPort>>,

    /// Ordered `ExecutionMiddleware` chain (Doc 05 RT-01, D-01…D-06): fires
    /// `before_model`/`after_model` around every model call of the
    /// reasoning loop and `around_tool` around every Arsenal and handoff
    /// dispatch. Empty by default -- an empty chain reproduces today's
    /// prompt bytes, port call count and `PaladinResult` exactly (D-02).
    middleware: Vec<Arc<dyn ExecutionMiddleware>>,

    /// Synchronous, infallible token-counting port (Doc 05 RT-FR-10, D-13).
    /// Defaults to `HeuristicTokenCounter`. Budget-shaped built-ins
    /// (`HistoryTrimmer`, and a future `SummarizationMiddleware`) consume
    /// this port rather than each constructing or hard-coding their own,
    /// so a caller assembling the middleware chain reads it from here
    /// (`token_counter()`) instead of duplicating the choice.
    token_counter: Arc<dyn TokenCounterPort>,

    /// Overrides the hard-coded `recall_recent(20)` call once a
    /// `HistoryTrimmer` middleware is installed (D-14). `None` (the
    /// default) keeps today's behavior byte-for-byte; a caller that
    /// installs `HistoryTrimmer` via `with_middleware` is responsible for
    /// also calling `with_recall_limit(config.recall_limit)` so the two
    /// stay consistent (X-03: recall_limit is opt-in, exactly like
    /// installing the trimmer itself).
    recall_limit: Option<u32>,

    /// The Vault store this service confines runs into, if any (Doc 05
    /// RT-04, D-21). Installed via [`PaladinExecutionService::with_vault`].
    /// `None` by default -- a service with no vault store confines no run,
    /// no matter what a `RunScope` carries.
    vault: Option<Arc<dyn VaultPort>>,

    /// The default Vault grant applied when a run's own [`RunScope`]
    /// carries none (D-21). `None` by default. See
    /// [`PaladinExecutionService::confined_vault`] for the full resolution
    /// order.
    default_vault_namespace: Option<Namespace>,

    /// Whether the built-in `vault_get`/`vault_put` Armaments are opted
    /// into every run of this service (Doc 05 RT-04, D-22). `false` by
    /// default -- the PRD requires this to be opt-in, never on by default.
    /// Installed via [`PaladinExecutionService::enable_vault_tools`]. Has
    /// no effect on a run that resolves to no Vault grant (see
    /// [`PaladinExecutionService::confined_vault`]): a run with no grant
    /// never sees the vault tools listed, regardless of this flag.
    vault_tools_enabled: bool,

    /// Governs whether a failed tool (Armament or handoff) call is fed
    /// back to the model or fails the run (D-33, D-34). Defaults to
    /// [`ToolErrorConfig::default`] (`mode: FeedToModel`) -- today's v0.9
    /// behavior, not a new default. Set via
    /// [`PaladinExecutionService::with_tool_error_config`].
    tool_error_config: ToolErrorConfig,

    /// An explicit per-run [`TraceEmitter`] handle (28-06, D-03), wired via
    /// [`PaladinExecutionService::with_trace_emitter`]. Copied onto every
    /// [`ModelCallContext`] this service constructs; checked FIRST by
    /// `NodeProgress::StreamChunk`/`ToolCall` emission, falling back to the
    /// ambient `current_trace_emitter()` a real run's worker dispatch sets.
    /// `None` by default -- a service with nothing wired emits nothing,
    /// exactly like every other observability seam in this phase (X-03).
    trace_emitter: Option<Arc<dyn TraceEmitter>>,

    /// The agent-loop settle writer (D-07, D-08, 39-05), installed via
    /// [`PaladinExecutionService::with_treasury_ledger`]. `None` by default
    /// -- a service with no ledger attached performs no ledger call at all,
    /// exactly like every other observability seam in this phase (X-03).
    treasury_ledger: Option<(Arc<dyn TreasuryLedgerPort>, AgentLoopSettlement)>,
}

/// Which calls this service's agent-loop settle writer settles (D-07, D-08),
/// installed via [`PaladinExecutionService::with_treasury_ledger`].
///
/// The ledger is observational in this phase (D-08, LEDGR-03): a settle
/// failure or duplicate-key outcome is logged and never fails, retries or
/// alters an execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentLoopSettlement {
    /// Every priced model call settles, under the run's own
    /// [`RunScope::run_id`] when the caller supplied one, else this
    /// service's own execution id (D-07). The right mode for services
    /// backing HTTP agent routes (`agent_host.rs`), where every call is
    /// either a plain HTTP agent execution (no Platform run) or a Platform
    /// API run the worker dispatched -- either way, this service is the
    /// only writer that will ever settle that call.
    EveryCall,
    /// Only a call whose [`RunScope`] names a run id settles -- a call with
    /// no run id (an engine node's own dispatch) never settles here. The
    /// right mode for the run engine's SHARED execution service
    /// (`facade_provisioner.rs`'s `EngineExecutionPort`): engine nodes are
    /// already settled once per superstep by `WarEngine::with_treasury_ledger`
    /// (39-04), and this mode is what keeps this service from ever settling
    /// the SAME call a second time. Only a Platform API run of an
    /// agent-kind assistant (which carries a real run id in its `RunScope`,
    /// 39-07) settles through this service at all.
    PlatformRunsOnly,
}

/// D-16: the latest-summary-wins effective-history rule.
///
/// `GarrisonPort` has no delete-by-id (`garrison_port.rs:380-491`:
/// `remember`, `recall_recent`, `search`, `forget_all`, `stats`), so an old
/// summary a `SummarizationMiddleware` (plan 26-15) has already compounded
/// past is never removed from the store -- it just sits there, older than
/// the newest summary. This function is how every reader tolerates that:
/// given a recalled window in chronological order (oldest first, per
/// [`paladin_ports::output::garrison_port::GarrisonPort::recall_recent`]'s
/// own contract), it finds the NEWEST entry with `is_summary == true` and
/// returns that entry plus every RAW entry logically newer than it. With no
/// summary in the window, the whole window is the effective history,
/// unchanged.
///
/// # Cutoff is by `summarized_through`, not by the summary's own physical
/// position (a correctness fix over a naive position-based reading)
///
/// `GarrisonPort::remember` always APPENDS at the physical end of the store
/// -- a summary is therefore always physically the newest thing in the
/// store the moment it is written, even though the raw entries
/// `SummarizationMiddleware` chose to keep un-folded (`keep_recent`) were
/// all inserted BEFORE it. A naive rule of "keep everything at a position
/// after the summary's own index" would incorrectly drop those kept-raw
/// entries the very next time this function runs, because they sit BEFORE
/// the summary in insertion order, not after it.
///
/// The fix: the summary's own `metadata["summarized_through"]` names the
/// newest RAW entry it folds. This function finds THAT entry's position
/// among the window's raw (non-summary) entries and keeps every raw entry
/// after it -- regardless of where the summary itself physically sits in
/// the window. Falls back to the summary's own physical position only when
/// `summarized_through` is absent or unparseable, or names an entry that
/// aged out of the recalled window (e.g. a hand-built summary in a test, or
/// one written by a future producer that does not set the key).
///
/// Applied by [`PaladinExecutionService::execute_internal`] at the one place
/// a recalled window becomes a run's history -- so the trimmer, the
/// summarizer and the renderer all agree on what "the history" is. Exposed
/// at `pub(crate)` (rather than a private associated function) so
/// `middleware::summarization`'s tests can build the exact fixture a real
/// second run would see, without re-deriving this rule.
///
/// # Examples
///
/// `pub(crate)`, so this illustrative snippet cannot run as a doctest (a
/// doctest compiles against the crate's PUBLIC API only) -- see
/// `effective_history_is_the_newest_summary_plus_newer_raw` in this file's
/// own `#[cfg(test)]` module for the equivalent, actually-run assertion.
///
/// ```ignore
/// use paladin::application::services::paladin::paladin_execution_service::effective_history;
/// use paladin_core::platform::container::garrison::{ConversationRole, GarrisonEntry};
///
/// let history = vec![
///     GarrisonEntry::new(ConversationRole::User, "old raw, superseded".to_string()),
///     GarrisonEntry::summary("condensed older turns".to_string()),
///     GarrisonEntry::new(ConversationRole::User, "newer raw".to_string()),
/// ];
/// let effective = effective_history(history);
/// assert_eq!(effective.len(), 2);
/// assert!(effective[0].is_summary);
/// assert_eq!(effective[1].content, "newer raw");
/// ```
pub(crate) fn effective_history(history: Vec<GarrisonEntry>) -> Vec<GarrisonEntry> {
    let Some(summary_index) = history.iter().rposition(|entry| entry.is_summary) else {
        return history;
    };
    let summary = history[summary_index].clone();

    let summarized_through_id = summary
        .metadata
        .get("summarized_through")
        .and_then(|value| value.as_str())
        .and_then(|id_str| uuid::Uuid::parse_str(id_str).ok());

    let cutoff_index_among_raw = summarized_through_id.and_then(|id| {
        history
            .iter()
            .position(|entry| !entry.is_summary && entry.id == id)
    });

    let kept_raw: Vec<GarrisonEntry> = match cutoff_index_among_raw {
        Some(cutoff) => history
            .iter()
            .enumerate()
            .filter(|(index, entry)| *index > cutoff && !entry.is_summary)
            .map(|(_, entry)| entry.clone())
            .collect(),
        None => history
            .iter()
            .enumerate()
            .filter(|(index, entry)| *index > summary_index && !entry.is_summary)
            .map(|(_, entry)| entry.clone())
            .collect(),
    };

    let mut effective = Vec::with_capacity(1 + kept_raw.len());
    effective.push(summary);
    effective.extend(kept_raw);
    effective
}

/// The ledger identity one agent-loop execution settles its priced calls
/// under (D-07, Phase 40 D-16): the run id every `(run_id, ordinal, 1)`
/// key names and the resolved [`LedgerScope`] every row is stamped with.
/// Resolved once per `execute_scoped` call, from that call's own
/// [`RunScope`] (`ledger_run_id` for the id; `scope.ledger_scope` or the
/// [`LedgerScope::unattributed`] sentinel for the scope), and carried
/// unchanged through `execute_bounded` into `execute_internal`'s loop.
/// `None` at the call site means no call this execution makes settles.
#[derive(Debug, Clone)]
struct AgentLoopLedgerTarget {
    /// The run every settlement key names.
    run_id: RunId,
    /// The tenant and API key id every settlement row is stamped with.
    scope: LedgerScope,
}

/// A failed model call as the agent loop's retry helper reports it
/// (G-50-5a, plan 50-28): the error the caller sees, unchanged
/// (`to_paladin_error`'s output), plus the bills the call incurred.
///
/// The retry and circuit-breaker machinery only see [`PaladinError`], so a
/// billed `EmptyCompletion` or `Refusal` would otherwise lose its
/// [`BilledUsage`] at the conversion. The helper records the bill beside the
/// conversion and returns it here, so the buffered loop can fold it into the
/// run's tallies and settle it before the error leaves the loop. Private: no
/// public type changes. `bills` lists the bills of every hop a fallback chain
/// moved past during the call (plan 50-30, [`HOPPED_BILLS`]) are kept apart in
/// `hop_bills` (plan 50-32, A5-50-32), because the collector already counted
/// them into the attempt scope at their hop and this loop only folds and
/// settles them; `bills` is the failing call's own bill, which this loop
/// records into the attempt scope itself. Both are empty for an unbilled
/// error with no billed hop.
#[derive(Debug)]
struct CallFailure {
    /// The error the caller sees.
    error: PaladinError,
    /// What the vendor billed for the failed call itself, priced when a
    /// `PricingLlmAdapter` priced it.
    bills: Vec<BilledUsage>,
    /// The bills of every hop the chain moved past on the way, in hop order,
    /// priced when a `PricingLlmAdapter` priced them. Already counted into the
    /// attempt scope by [`HoppedBills::count_and_take`] (WR-03, plan 50-32):
    /// the loop folds them into the run's tallies and settles them, and never
    /// records them into the scope again.
    hop_bills: Vec<BilledUsage>,
}

/// A served model call as the agent loop's retry helper reports it
/// (G-50-5a remainder (a), plan 50-30): the response, plus the bills of every
/// hop a `FallbackLlmAdapter` moved past before a later hop served it (a
/// refusal the vendor billed under `hop_on_refusal`). The helper installs a
/// fresh [`HOPPED_BILLS`] collector around the whole call -- all of its
/// retries, each retry's hops being separate billed requests (A3-50-30) --
/// and returns what it collected here, so the loop folds every part into the
/// run's tallies and settles them in the call's one row. Private: no public
/// type changes (`LlmResponse` keeps its fields). `bills` is empty for every
/// call that hopped past no billed error. The collector counted each of them
/// into the attempt scope at its hop (WR-03, plan 50-32); the loop folds and
/// settles them and does not count them again.
#[derive(Debug)]
struct CallOutcome {
    /// The response that served the call.
    response: paladin_ports::output::llm_port::LlmResponse,
    /// The bills of the hops moved past, in hop order, priced when a
    /// `PricingLlmAdapter` outside the chain priced them.
    bills: Vec<BilledUsage>,
}

/// The priced parts of `bills` as `(model, cost)` settle parts: an unpriced
/// bill contributes nothing (D-00c), and a bill naming no model falls back
/// to `fallback_model` (the Paladin's configured model), the rule a served
/// response's empty `model` already follows.
fn priced_bill_parts<'a>(
    bills: &'a [BilledUsage],
    fallback_model: &'a str,
) -> impl Iterator<Item = (&'a str, &'a Cost)> + 'a {
    bills
        .iter()
        .filter_map(move |bill| priced_bill_part(bill, fallback_model))
}

/// One bill's priced `(model, cost)` settle part: `None` for an unpriced bill
/// (D-00c), and `fallback_model` when the bill names no model. The single
/// keying rule for a bill, shared by the buffered loop's failure settle, the
/// hop bills and a streamed call's own billed terminal error (WR-02), so the
/// same event never lands under two different `model_breakdown` keys.
fn priced_bill_part<'a>(
    bill: &'a BilledUsage,
    fallback_model: &'a str,
) -> Option<(&'a str, &'a Cost)> {
    let model = if bill.model.is_empty() {
        fallback_model
    } else {
        bill.model.as_str()
    };
    bill.cost.as_ref().map(|cost| (model, cost))
}

/// Where a streamed call settles (D-07/D-08, 39-05; Phase 40 D-16): the
/// ledger, the caller's resolved scope and the execution's own run id,
/// resolved once before the stream opens. `None` outside `EveryCall` mode.
type StreamSettlement = (Arc<dyn TreasuryLedgerPort>, LedgerScope, RunId);

/// Settle a streamed call's priced parts once under `(execution id, 1, 1)`:
/// the hop bills against their own models, then `own`: the terminal chunk's cost under
/// `model_used` (the only model identity a terminal chunk carries), or a
/// billed terminal error's cost under that bill's own model (WR-02, see
/// [`priced_bill_part`]). Called at every exit of the streamed call -- terminal
/// chunk, terminal error, an early `generate_stream` error, a stream that
/// ended without a final marker, and a dropped receiver -- so no billed hop
/// is lost however the stream ends. Neither `hop_bills` nor `own` is recorded
/// into the attempt scope here: the hop bills were counted by their collector
/// at the hop and taken with [`HoppedBills::count_and_take`] (WR-03, plan
/// 50-32), and `own`'s caller already recorded it beside its own fold.
async fn settle_streamed_call(
    settlement: Option<&StreamSettlement>,
    model_used: &str,
    hop_bills: &[BilledUsage],
    own: Option<(&str, &Cost)>,
) {
    let Some((ledger, scope, run_id)) = settlement else {
        return;
    };
    let parts: Vec<(&str, &Cost)> = priced_bill_parts(hop_bills, model_used)
        .chain(own)
        .collect();
    settle_agent_loop_call(ledger, scope, run_id, 1, &parts).await;
}

/// Settle one priced agent-loop model call (D-07, D-08, 39-05): an
/// unreserved settlement under `(run_id, ordinal, 1)` with the caller's
/// resolved `scope` (Phase 40 D-16: the submitting principal's tenant and
/// API key id, or the [`LedgerScope::unattributed`] sentinel when the
/// caller resolved none).
///
/// `parts` are the call's priced `(model, cost)` parts: the served
/// response's (or the failing call's own bill) and, since plan 50-30, the
/// bill of every fallback hop the call moved past. They settle in ONE row
/// (ADR-0053 section 4: a model-fallback hop folds into its attempt's row;
/// a second settle under the same key would be dropped as `AlreadySettled`,
/// A1-50-30): `amount` is their [`Cost::checked_add`] sum and
/// `model_breakdown` names each model with its own nanos (summed when a
/// model appears twice, e.g. the same hop refused on two retries). No parts
/// settles nothing. A currency mismatch between parts -- impossible while
/// every part comes from the one `PriceTable` behind the decorator
/// (A2-50-30) -- is logged at `error!` and settles nothing, never a partial
/// or fabricated amount.
///
/// A free function (not a `PaladinExecutionService` method) so it can be
/// called from `execute_stream_inner`'s spawned task, which owns no `&self`
/// -- [`PaladinExecutionService::settle_model_call`] delegates to this same
/// function for the buffered reasoning loop, so there is exactly one settle
/// implementation for both call sites.
///
/// Never propagates: a ledger `Err` is logged at `error!` and a
/// duplicate-key [`SettleOutcome::AlreadySettled`] at `warn!` -- neither
/// changes a run's output, retries a call, or fails an execution (D-08).
/// Log lines carry the run id, ordinal, nanos and currency -- never the
/// prompt, the response content, the scope's key id, or any API key value.
async fn settle_agent_loop_call(
    ledger: &Arc<dyn TreasuryLedgerPort>,
    scope: &LedgerScope,
    run_id: &RunId,
    ordinal: u64,
    parts: &[(&str, &Cost)],
) {
    let Some(((_, first), rest)) = parts.split_first() else {
        return;
    };
    let mut cost: Cost = (*first).clone();
    for (_, part) in rest {
        let Some(sum) = cost.checked_add(part) else {
            error!(
                "agent-loop model call parts disagree on currency: run {run_id} ordinal {ordinal} \
                 currencies {} and {} -- nothing settled",
                cost.currency(),
                part.currency()
            );
            return;
        };
        cost = sum;
    }
    let mut model_breakdown: BTreeMap<String, i64> = BTreeMap::new();
    for (model, part) in parts {
        let nanos = model_breakdown.entry((*model).to_string()).or_insert(0);
        *nanos = nanos.saturating_add(part.nanos());
    }
    let key = SettlementKey::new(run_id.clone(), ordinal, 1);
    let request = SettleRequest::unreserved(scope.clone(), key, cost.clone(), model_breakdown);
    match ledger.settle(request).await {
        Ok(SettleOutcome::Settled) => {
            debug!(
                "settled agent-loop model call: run {run_id} ordinal {ordinal} amount_nanos {} currency {} parts {}",
                cost.nanos(),
                cost.currency(),
                parts.len()
            );
        }
        Ok(SettleOutcome::AlreadySettled) => {
            warn!(
                "agent-loop model call already settled: run {run_id} ordinal {ordinal} -- duplicate not charged again"
            );
        }
        Err(e) => {
            error!(
                "failed to settle agent-loop model call: run {run_id} ordinal {ordinal} amount_nanos {} currency {}: {e}",
                cost.nanos(),
                cost.currency()
            );
        }
    }
}

impl PaladinExecutionService {
    /// Creates a new Paladin execution service
    ///
    /// # Arguments
    ///
    /// * `llm_port` - The LLM port implementation to use for model calls
    /// * `circuit_breaker` - Circuit breaker for fault tolerance
    /// * `garrison` - Optional Garrison for conversation memory (None for stateless operations)
    /// * `arsenal` - Optional Arsenal for tool execution (None to disable tool support)
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    /// use paladin::infrastructure::resilience::circuit_breaker::CircuitBreaker;
    /// use paladin_ports::output::llm_port::LlmPort;
    /// use std::sync::Arc;
    /// use std::time::Duration;
    ///
    /// # fn example(llm_port: Arc<dyn LlmPort>) {
    /// let circuit_breaker = Arc::new(CircuitBreaker::new(3, 2, Duration::from_secs(30)));
    /// let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);
    /// # }
    /// ```
    pub fn new(
        llm_port: Arc<dyn LlmPort>,
        circuit_breaker: Arc<CircuitBreaker>,
        garrison: Option<Arc<dyn GarrisonPort>>,
        arsenal: Option<Arc<dyn ArsenalPort>>,
    ) -> Self {
        info!(
            "Creating PaladinExecutionService with garrison: {}, arsenal: {}",
            garrison.is_some(),
            arsenal.is_some()
        );
        Self {
            llm_port,
            circuit_breaker,
            garrison,
            arsenal,
            herald: None,
            formatter: ToolResultFormatter::new(),
            rag_retrieval_service: None,
            memory_extraction_service: None,
            #[cfg(feature = "vision")]
            vision_adapters: HashMap::new(),
            planning_service: None,
            prompt_generation_service: None,
            handoff_service: None,
            orchestrator_port: None,
            middleware: Vec::new(),
            token_counter: Arc::new(paladin_memory::token_counter::HeuristicTokenCounter),
            recall_limit: None,
            vault: None,
            default_vault_namespace: None,
            vault_tools_enabled: false,
            tool_error_config: ToolErrorConfig::default(),
            trace_emitter: None,
            treasury_ledger: None,
        }
    }

    /// Sets the Agent → Orchestrator bridge port
    ///
    /// Attaches an [`OrchestratorPort`] so that Paladins can schedule jobs,
    /// queue items, fire events, and send notifications during execution. When
    /// not set, the service behaves exactly as before (no orchestration bridge).
    ///
    /// # Arguments
    ///
    /// * `orchestrator_port` - The orchestrator bridge port implementation
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_orchestrator_port(mut self, orchestrator_port: Arc<dyn OrchestratorPort>) -> Self {
        info!("Attaching orchestrator bridge port to PaladinExecutionService");
        self.orchestrator_port = Some(orchestrator_port);
        self
    }

    /// Returns a reference to the attached orchestrator bridge port, if any.
    pub fn orchestrator_port(&self) -> Option<&Arc<dyn OrchestratorPort>> {
        self.orchestrator_port.as_ref()
    }

    /// Sets the RAG retrieval service for context augmentation
    ///
    /// # Arguments
    ///
    /// * `service` - The RAG retrieval service to use for context retrieval
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_rag_retrieval(mut self, service: Arc<RagRetrievalService>) -> Self {
        info!("Attaching RAG retrieval service to PaladinExecutionService");
        self.rag_retrieval_service = Some(service);
        self
    }

    /// Sets the tool-error policy (D-33, D-34): whether a failed tool
    /// (Armament or handoff) call is fed back into the model's context
    /// (`ToolErrorMode::FeedToModel`, the default -- today's v0.9 behavior,
    /// unchanged) or fails the run with a structured
    /// [`PaladinError::ArmamentFailed`] (`ToolErrorMode::FailRun`, the new
    /// opt-in), with an optional per-tool-name override
    /// (`ToolErrorConfig::per_tool`) taking precedence over the global
    /// mode. Does NOT touch `PaladinConfig` -- this is service-level
    /// configuration only (D-10).
    ///
    /// [`PaladinError::ArmamentFailed`]: paladin_core::platform::container::paladin_error::PaladinError::ArmamentFailed
    ///
    /// # Arguments
    ///
    /// * `config` - The tool-error policy this service applies to every
    ///   run's Arsenal and handoff tool-call failures.
    ///
    /// # Returns
    ///
    /// Returns self for method chaining.
    pub fn with_tool_error_config(mut self, config: ToolErrorConfig) -> Self {
        info!(
            "Setting tool-error policy on PaladinExecutionService: mode={:?}, per_tool_overrides={}",
            config.mode,
            config.per_tool.len()
        );
        self.tool_error_config = config;
        self
    }

    /// Resolves the effective [`ToolErrorMode`] for `tool_name`: a
    /// `per_tool` override if one is configured for that name, else the
    /// global `mode` (D-34).
    fn effective_tool_error_mode(&self, tool_name: &str) -> ToolErrorMode {
        self.tool_error_config
            .per_tool
            .get(tool_name)
            .copied()
            .unwrap_or(self.tool_error_config.mode)
    }

    /// Installs `vault` as this service's Vault store, with `default_namespace`
    /// as the grant applied when a run's own [`RunScope`] carries none (Doc
    /// 05 RT-04, D-21).
    ///
    /// # Arguments
    ///
    /// * `vault` - The Vault backend every confined run's calls ultimately
    ///   reach, once a grant admits them.
    /// * `default_namespace` - The namespace granted to a run whose
    ///   `RunScope::vault_namespace` is `None`. `None` here means this
    ///   service has no default grant of its own -- a run with neither a
    ///   scope namespace nor a service default gets **no grant at all**
    ///   (see [`PaladinExecutionService::confined_vault`]).
    ///
    /// # Returns
    ///
    /// Returns self for method chaining.
    pub fn with_vault(
        mut self,
        vault: Arc<dyn VaultPort>,
        default_namespace: Option<Namespace>,
    ) -> Self {
        info!(
            "Attaching Vault store to PaladinExecutionService (default namespace: {})",
            default_namespace
                .as_ref()
                .map(|ns| ns.to_string())
                .unwrap_or_else(|| "none".to_string())
        );
        self.vault = Some(vault);
        self.default_vault_namespace = default_namespace;
        self
    }

    /// Resolves the [`ConfinedVault`] a run under `scope` should observe
    /// (Doc 05 RT-04, D-21), in a fixed order:
    ///
    /// 1. `scope.vault_namespace`, if set.
    /// 2. Else this service's own [`PaladinExecutionService::with_vault`]
    ///    default namespace, if set.
    /// 3. Else **no grant at all** -- returns `None`.
    ///
    /// # No grant means denied, never root
    ///
    /// When neither the scope nor the service default names a namespace,
    /// this method returns `None` rather than falling back to some
    /// "root"-like namespace. A `None` here means the run has no Vault
    /// handle whatsoever: no `ConfinedVault` is ever constructed, so no
    /// call can reach the store, and (once a later plan wires vault tools)
    /// no vault tool is even listed for the run. A bug that instead
    /// defaulted to a root namespace here would silently hand every agent
    /// the whole store -- this method's contract exists specifically to
    /// rule that out.
    ///
    /// This method also returns `None` when no Vault store was ever
    /// installed via `with_vault`, regardless of what `scope` carries --
    /// there is nothing to confine access to.
    pub fn confined_vault(&self, scope: &RunScope) -> Option<ConfinedVault> {
        let vault = self.vault.clone()?;
        let namespace = scope
            .vault_namespace
            .clone()
            .or_else(|| self.default_vault_namespace.clone())?;
        Some(ConfinedVault::new(vault, namespace))
    }

    /// Opts every run of this service into the built-in `vault_get`/
    /// `vault_put` Armaments (Doc 05 RT-04, D-22) -- **off by default**,
    /// matching the PRD's opt-in requirement (`VaultToolsConfig.enabled` is
    /// `false` out of the box too; a config-driven caller should call this
    /// method when that flag is `true`).
    ///
    /// When a run resolves to a Vault grant (see
    /// [`PaladinExecutionService::confined_vault`]), the effective arsenal
    /// for that run becomes a [`CompositeArsenalPort`] of this service's
    /// configured arsenal (if any, via [`PaladinExecutionService::new`])
    /// and a fresh [`VaultTools`] built from that run's own
    /// [`ConfinedVault`] -- so the tools reach only that run's own granted
    /// subtree, never another run's. When a run resolves to **no** grant,
    /// this flag has no effect at all: the vault tools are not listed and
    /// not reachable for that run, exactly as if this method were never
    /// called (D-21's "no grant means denied, never root", extended to
    /// tool visibility itself).
    ///
    /// # HTTP-served agents never reach this (ADR-0039)
    ///
    /// Agents served through the HTTP service-host topology
    /// (`crates/paladin-web/src/agent_registry.rs`,
    /// `src/bin/paladin-server.rs`) carry no Arsenal at all -- ADR-0039
    /// records this as a permanent property of that topology, not a gap to
    /// close. Enabling vault tools on a service has no observable effect
    /// over `/v1/agents/*`: there is no Arsenal for a composite to be
    /// installed into. This is stated here, not worked around -- no
    /// HTTP-specific code path is added to give an HTTP-served agent an
    /// Arsenal it otherwise would not have.
    ///
    /// # Returns
    ///
    /// Returns self for method chaining.
    pub fn enable_vault_tools(mut self) -> Self {
        info!("Enabling built-in vault_get/vault_put Armaments (opt-in, D-22)");
        self.vault_tools_enabled = true;
        self
    }

    /// Resolves the [`ArsenalPort`] a run should actually dispatch tool
    /// calls through, applying [`PaladinExecutionService::enable_vault_tools`]'s
    /// opt-in composition on top of this service's configured arsenal.
    ///
    /// - Vault tools disabled, or the run has no grant: returns this
    ///   service's configured arsenal unchanged (`None` if none was
    ///   configured). A run with no grant sees no vault tools even when
    ///   [`Self::enable_vault_tools`] was called (D-21).
    /// - Vault tools enabled AND the run has a grant: returns a
    ///   [`CompositeArsenalPort`] of the configured arsenal (if any) plus a
    ///   fresh [`VaultTools`] scoped to that run's own [`ConfinedVault`].
    fn effective_arsenal(
        &self,
        confined_vault: Option<&ConfinedVault>,
    ) -> Option<Arc<dyn ArsenalPort>> {
        if !self.vault_tools_enabled {
            return self.arsenal.clone();
        }

        let Some(confined) = confined_vault else {
            // No grant -- the flag has no effect for this run (D-21).
            return self.arsenal.clone();
        };

        let vault_tools: Arc<dyn ArsenalPort> = Arc::new(VaultTools::new(confined.clone()));
        match &self.arsenal {
            Some(existing) => Some(Arc::new(CompositeArsenalPort::new(vec![
                existing.clone(),
                vault_tools,
            ]))),
            None => Some(vault_tools),
        }
    }

    /// Sets the memory extraction service for storing important information
    ///
    /// # Arguments
    ///
    /// * `service` - The memory extraction service to use
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_memory_extraction(mut self, service: Arc<MemoryExtractionService>) -> Self {
        info!("Attaching memory extraction service to PaladinExecutionService");
        self.memory_extraction_service = Some(service);
        self
    }

    /// Sets the Herald formatter for this service
    ///
    /// # Arguments
    ///
    /// * `herald` - The Herald implementation to use for formatting execution results
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    /// use paladin::infrastructure::adapters::herald::JsonHerald;
    /// use std::sync::Arc;
    /// # use paladin::infrastructure::resilience::circuit_breaker::CircuitBreaker;
    /// # use paladin_ports::output::llm_port::LlmPort;
    /// # use std::time::Duration;
    ///
    /// # fn example(llm_port: Arc<dyn LlmPort>) {
    /// # let circuit_breaker = Arc::new(CircuitBreaker::new(3, 2, Duration::from_secs(30)));
    /// let herald = Arc::new(JsonHerald::default());
    /// let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None)
    ///     .with_herald(herald);
    /// # }
    /// ```
    pub fn with_herald(mut self, herald: Arc<dyn Herald>) -> Self {
        self.herald = Some(herald);
        self
    }

    /// Registers a vision adapter for a specific provider
    ///
    /// # Arguments
    ///
    /// * `provider` - Provider name (e.g., "openai", "anthropic")
    /// * `adapter` - The vision adapter implementation
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    /// use paladin::infrastructure::adapters::llm::openai_adapter::OpenAIAdapter;
    /// use std::sync::Arc;
    /// # use paladin::infrastructure::resilience::circuit_breaker::CircuitBreaker;
    /// # use paladin_ports::output::llm_port::LlmPort;
    /// # use std::time::Duration;
    ///
    /// # fn example(llm_port: Arc<dyn LlmPort>, openai: Arc<OpenAIAdapter>) {
    /// # let circuit_breaker = Arc::new(CircuitBreaker::new(3, 2, Duration::from_secs(30)));
    /// let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None)
    ///     .with_vision_adapter("openai".to_string(), openai);
    /// # }
    /// ```
    #[cfg(feature = "vision")]
    pub fn with_vision_adapter(mut self, provider: String, adapter: Arc<dyn VisionPort>) -> Self {
        info!("Registering vision adapter for provider: {}", provider);
        self.vision_adapters.insert(provider, adapter);
        self
    }

    /// Sets the planning service for autonomous task decomposition (Layer 1)
    ///
    /// # Arguments
    ///
    /// * `service` - The planning service to use for task decomposition
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    /// use paladin::application::services::paladin::planning_service::PlanningService;
    /// use std::sync::Arc;
    /// # use paladin::infrastructure::resilience::circuit_breaker::CircuitBreaker;
    /// # use paladin_ports::output::llm_port::LlmPort;
    /// # use std::time::Duration;
    ///
    /// # fn example(llm_port: Arc<dyn LlmPort>) {
    /// # let circuit_breaker = Arc::new(CircuitBreaker::new(3, 2, Duration::from_secs(30)));
    /// let planning_service = Arc::new(PlanningService::new(llm_port.clone()));
    /// let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None)
    ///     .with_planning_service(planning_service);
    /// # }
    /// ```
    pub fn with_planning_service(mut self, service: Arc<PlanningService>) -> Self {
        info!("Attaching planning service to PaladinExecutionService");
        self.planning_service = Some(service);
        self
    }

    /// Sets the prompt generation service for dynamic system prompts (Layer 1)
    ///
    /// # Arguments
    ///
    /// * `service` - The prompt generation service to use
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    /// use paladin::application::services::paladin::prompt_generation_service::PromptGenerationService;
    /// use std::sync::Arc;
    /// # use paladin::infrastructure::resilience::circuit_breaker::CircuitBreaker;
    /// # use paladin_ports::output::llm_port::LlmPort;
    /// # use std::time::Duration;
    ///
    /// # fn example(llm_port: Arc<dyn LlmPort>) {
    /// # let circuit_breaker = Arc::new(CircuitBreaker::new(3, 2, Duration::from_secs(30)));
    /// let prompt_service = Arc::new(PromptGenerationService::new(llm_port.clone()));
    /// let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None)
    ///     .with_prompt_generation_service(prompt_service);
    /// # }
    /// ```
    pub fn with_prompt_generation_service(mut self, service: Arc<PromptGenerationService>) -> Self {
        info!("Attaching prompt generation service to PaladinExecutionService");
        self.prompt_generation_service = Some(service);
        self
    }

    /// Sets the handoff service for agent delegation (Layer 3)
    ///
    /// When configured, the execution service can delegate tasks to specialist
    /// Paladins when a `handoff_to_specialist` tool call is detected.
    ///
    /// # Arguments
    ///
    /// * `service` - The HandoffService for managing delegations
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_handoff_service(mut self, service: Arc<HandoffService>) -> Self {
        info!("Attaching handoff service to PaladinExecutionService (Layer 3)");
        self.handoff_service = Some(service);
        self
    }

    /// Appends `middleware` to the end of the `ExecutionMiddleware` chain
    /// (Doc 05 RT-01, D-06).
    ///
    /// Middleware run in attachment order for `before_model`/`around_tool`
    /// and in reverse order for `after_model` (the onion shape: the first
    /// middleware to see the request is the last to see the response).
    ///
    /// # Arguments
    ///
    /// * `middleware` - The middleware to append
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_middleware(mut self, middleware: Arc<dyn ExecutionMiddleware>) -> Self {
        info!(
            "Attaching execution middleware to PaladinExecutionService: {}",
            middleware.name()
        );
        self.middleware.push(middleware);
        self
    }

    /// Attach an explicit [`TraceEmitter`] handle (28-06, D-03), copied onto
    /// every [`ModelCallContext`] this service constructs and checked
    /// FIRST -- before the ambient `current_trace_emitter()` a real run's
    /// worker dispatch supplies -- when emitting
    /// `NodeProgress::StreamChunk`/`ToolCall`. Typically used by a caller
    /// with no ambient per-run context (a unit test, or a standalone
    /// construction outside any run), mirroring
    /// `FallbackLlmAdapter::with_trace_emitter`'s own precedence rule.
    pub fn with_trace_emitter(mut self, emitter: Arc<dyn TraceEmitter>) -> Self {
        self.trace_emitter = Some(emitter);
        self
    }

    /// Installs the agent-loop settle writer (D-07, D-08, 39-05): after this
    /// call, every priced model call of the reasoning loop (buffered or
    /// streamed) settles exactly once, under a `SettlementKey` this
    /// service's `settlement` mode resolves (see [`AgentLoopSettlement`]).
    ///
    /// The ledger is observational (LEDGR-03): a settle failure is logged
    /// at `error!` and a duplicate-key `AlreadySettled` outcome at `warn!`
    /// -- neither ever fails, retries or alters a `PaladinResult`. A call
    /// with no cost (`response.cost: None`) writes no row. A service
    /// without this call behaves exactly as before -- no ledger call at
    /// all.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use paladin::application::services::paladin::paladin_execution_service::{
    ///     AgentLoopSettlement, PaladinExecutionService,
    /// };
    /// use paladin::infrastructure::resilience::circuit_breaker::CircuitBreaker;
    /// use paladin_llm::mock::MockLlmAdapter;
    /// use paladin_storage::treasury::in_memory::InMemoryTreasuryLedger;
    /// use std::time::Duration;
    ///
    /// let llm = Arc::new(MockLlmAdapter::new());
    /// let circuit_breaker = Arc::new(CircuitBreaker::new(3, 2, Duration::from_secs(30)));
    /// let ledger = Arc::new(InMemoryTreasuryLedger::new());
    /// let service = PaladinExecutionService::new(llm, circuit_breaker, None, None)
    ///     .with_treasury_ledger(ledger, AgentLoopSettlement::EveryCall);
    /// ```
    #[must_use]
    pub fn with_treasury_ledger(
        mut self,
        ledger: Arc<dyn TreasuryLedgerPort>,
        settlement: AgentLoopSettlement,
    ) -> Self {
        info!(
            "Attaching treasury ledger to PaladinExecutionService: settlement={:?}",
            settlement
        );
        self.treasury_ledger = Some((ledger, settlement));
        self
    }

    /// Resolves the run id this service's agent-loop settle writer should
    /// settle `scope`'s calls under (D-07), or `None` when no call this run
    /// makes should settle at all. The companion scope resolution (Phase 40
    /// D-16: `scope.ledger_scope`, else the sentinel) happens beside this
    /// call in `execute_scoped`; both ride together as one
    /// [`AgentLoopLedgerTarget`].
    ///
    /// - No ledger installed: `None`.
    /// - [`AgentLoopSettlement::PlatformRunsOnly`][] mode: `scope.run_id.clone()`
    ///   -- an engine node's own dispatch (no run id in its scope) never
    ///   settles here (LEDGR-04: engine spend is settled once, by the
    ///   superstep writer, 39-04).
    /// - [`AgentLoopSettlement::EveryCall`][] mode: `scope.run_id.clone()`
    ///   when present, else this execution's own id (`execution_id`) parsed
    ///   as a [`RunId`] -- a UUIDv4 execution id is always a well-formed
    ///   UUID, so this parse never fails in practice.
    fn ledger_run_id(&self, scope: &RunScope, execution_id: uuid::Uuid) -> Option<RunId> {
        let (_, settlement) = self.treasury_ledger.as_ref()?;
        match settlement {
            AgentLoopSettlement::PlatformRunsOnly => scope.run_id.clone(),
            AgentLoopSettlement::EveryCall => scope.run_id.clone().or_else(|| {
                RunId::parse(execution_id.to_string())
                    .inspect_err(|e| {
                        error!("execution id {execution_id} did not parse as a RunId: {e}");
                    })
                    .ok()
            }),
        }
    }

    /// Settle one priced model call (D-07, D-08): an unreserved settlement
    /// under `(target.run_id, ordinal, 1)` with the resolved `target.scope`
    /// (Phase 40 D-16), one row for all of the call's priced `parts` with a
    /// per-model `model_breakdown` (plan 50-30, see [`settle_agent_loop_call`]).
    ///
    /// Delegates to [`settle_agent_loop_call`], the free function the
    /// streamed path (`execute_stream_inner`'s spawned task, which owns no
    /// `&self`) also calls -- one settle implementation, two call sites.
    async fn settle_model_call(
        &self,
        target: &AgentLoopLedgerTarget,
        ordinal: u64,
        parts: &[(&str, &Cost)],
    ) {
        let Some((ledger, _)) = &self.treasury_ledger else {
            return;
        };
        settle_agent_loop_call(ledger, &target.scope, &target.run_id, ordinal, parts).await;
    }

    /// Replaces the whole `ExecutionMiddleware` chain with `chain` (Doc 05
    /// RT-01, D-06).
    ///
    /// # Arguments
    ///
    /// * `chain` - The middleware chain to install, in attachment order
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_middleware_chain(mut self, chain: Vec<Arc<dyn ExecutionMiddleware>>) -> Self {
        info!(
            "Replacing PaladinExecutionService middleware chain: {} middleware",
            chain.len()
        );
        self.middleware = chain;
        self
    }

    /// Sets the token-counting port budget-shaped built-ins consume
    /// (Doc 05 RT-FR-10, D-13). Defaults to `HeuristicTokenCounter` -- a
    /// caller assembling a `HistoryTrimmer` (or a future
    /// `SummarizationMiddleware`) reads this service's counter via
    /// [`Self::token_counter`] rather than constructing its own, so every
    /// budget feature this phase adds shares the ONE counting path.
    ///
    /// # Arguments
    ///
    /// * `counter` - The token-counting adapter to use
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_token_counter(mut self, counter: Arc<dyn TokenCounterPort>) -> Self {
        info!(
            "Setting PaladinExecutionService token counter: {}",
            counter.name()
        );
        self.token_counter = counter;
        self
    }

    /// Returns the configured `TokenCounterPort` (defaults to
    /// `HeuristicTokenCounter`).
    pub fn token_counter(&self) -> &Arc<dyn TokenCounterPort> {
        &self.token_counter
    }

    /// Overrides the hard-coded `recall_recent(20)` call with `limit`
    /// (D-14). Install this alongside a `HistoryTrimmer` middleware
    /// carrying the same `HistoryTrimmerConfig.recall_limit` value -- with
    /// no call to this method the service recalls 20 entries exactly as it
    /// does today (X-03).
    ///
    /// # Arguments
    ///
    /// * `limit` - The number of recent Garrison entries to recall
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_recall_limit(mut self, limit: u32) -> Self {
        info!("Setting PaladinExecutionService Garrison recall_limit: {limit}");
        self.recall_limit = Some(limit);
        self
    }

    /// Formats a Paladin execution result using the configured Herald
    ///
    /// If no Herald is configured, returns None. This allows for optional formatting
    /// based on runtime configuration or user preferences.
    ///
    /// # Arguments
    ///
    /// * `result` - The Paladin execution result to format
    /// * `paladin` - The Paladin that produced this result (for name/ID)
    ///
    /// # Returns
    ///
    /// Returns `Some(formatted_output)` if a Herald is configured and formatting succeeds,
    /// `None` if no Herald is configured.
    ///
    /// # Errors
    ///
    /// Returns `PaladinError::ExecutionError` if formatting fails.
    pub fn format_result(
        &self,
        result: &PaladinResult,
        _paladin: &Paladin,
    ) -> Result<Option<String>, PaladinError> {
        if let Some(ref herald) = self.herald {
            // Herald now uses actual PaladinResult directly - no conversion needed!
            let formatted = herald.format_paladin_result(result).map_err(|e| {
                PaladinError::ExecutionError(format!("Herald formatting failed: {}", e))
            })?;
            Ok(Some(formatted))
        } else {
            Ok(None)
        }
    }

    /// Folds one model call's `paladin.*` visibility keys into the run's
    /// [`PaladinResult::run_metadata`] (ADR-0061 (h), owner reading R-1).
    ///
    /// Only keys that start with `paladin.` are read, and `paladin.served_by` is skipped (it
    /// has its own `PaladinResult` field), so no foreign key -- and nothing credential-shaped --
    /// is ever copied (T-50-18-01). `paladin.params_omitted` and `paladin.unprofiled_model`
    /// hold the de-duplicated union of their comma-separated items in first-seen order, so a
    /// parameter omitted on every loop is reported once; every other `paladin.*` key
    /// (`paladin.served_model`, `paladin.response_format_adjusted`) holds the latest call's
    /// value. The streaming path calls this same helper with the terminal chunk's metadata.
    fn merge_run_metadata(
        run_metadata: &mut BTreeMap<String, String>,
        call_metadata: &HashMap<String, String>,
    ) {
        for (key, value) in call_metadata {
            if !key.starts_with("paladin.") || key == SERVED_BY_METADATA_KEY {
                continue;
            }
            if key == PARAMS_OMITTED_METADATA_KEY || key == UNPROFILED_MODEL_METADATA_KEY {
                let mut merged = run_metadata.get(key).cloned().unwrap_or_default();
                for item in value.split(',').map(str::trim).filter(|i| !i.is_empty()) {
                    if !merged.split(',').any(|seen| seen == item) {
                        if !merged.is_empty() {
                            merged.push(',');
                        }
                        merged.push_str(item);
                    }
                }
                if !merged.is_empty() {
                    run_metadata.insert(key.clone(), merged);
                }
            } else {
                run_metadata.insert(key.clone(), value.clone());
            }
        }
    }

    /// Finalizes a streamed execution using the configured Herald (D-12).
    ///
    /// The agent loop's streamed-completion producer (`execute_stream_inner`) builds
    /// `metadata` -- including any cost the pricing decorator attached (D-09) -- and attaches it
    /// to the final `PaladinStreamChunk` via `ChunkMetadata::with_execution`. This method hands
    /// that same metadata to `Herald::finalize_stream`, mirroring [`Self::format_result`] for
    /// the streaming path.
    ///
    /// # Arguments
    ///
    /// * `metadata` - The `ExecutionMetadata` produced for this streamed run
    ///
    /// # Returns
    ///
    /// Returns `Some(formatted_output)` if a Herald is configured, `None` if not.
    ///
    /// # Errors
    ///
    /// Returns `PaladinError::ExecutionError` if formatting fails.
    pub fn finalize_stream_output(
        &self,
        metadata: &ExecutionMetadata,
    ) -> Result<Option<String>, PaladinError> {
        if let Some(ref herald) = self.herald {
            let formatted = herald.finalize_stream(metadata).map_err(|e| {
                PaladinError::ExecutionError(format!("Herald formatting failed: {}", e))
            })?;
            Ok(Some(formatted))
        } else {
            Ok(None)
        }
    }

    /// Executes a Paladin with the given input
    ///
    /// This is the main entry point for Paladin execution. It orchestrates the entire
    /// execution lifecycle including timeout enforcement, retry logic, and metadata tracking.
    ///
    /// # Arguments
    ///
    /// * `paladin` - The Paladin to execute
    /// * `input` - The input text to process
    ///
    /// # Returns
    ///
    /// - `Ok(PaladinResult)` - Execution succeeded with result metadata
    /// - `Err(PaladinError)` - Execution failed
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    /// # use paladin::application::services::paladin::paladin_builder::PaladinBuilder;
    /// # use paladin::infrastructure::resilience::circuit_breaker::CircuitBreaker;
    /// # use paladin_ports::output::llm_port::LlmPort;
    /// # use std::sync::Arc;
    /// # use std::time::Duration;
    /// # async fn example(llm_port: Arc<dyn LlmPort>, service: PaladinExecutionService) -> Result<(), Box<dyn std::error::Error>> {
    /// # let paladin = PaladinBuilder::new(llm_port).system_prompt("test").build().await?;
    /// let result = service.execute(&paladin, "Explain quantum computing").await?;
    /// println!("Result: {}", result.output);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn execute(
        &self,
        paladin: &Paladin,
        input: &str,
    ) -> Result<PaladinResult, PaladinError> {
        self.execute_scoped(paladin, input, None, &RunScope::default())
            .await
    }

    /// Execute a Paladin while reporting progress on `heartbeat` (Doc 04
    /// FT-FR-09, D-19; plan 25-09).
    ///
    /// Runs EXACTLY the path [`PaladinExecutionService::execute`] runs --
    /// same reasoning loop, same timeout wrapper, identical result for
    /// identical inputs -- and additionally beats `heartbeat` at each
    /// progress event: after every completed LLM call and after every
    /// Armament invocation (a streamed chunk is the third event, reported
    /// by [`PaladinExecutionService::execute_stream_observed`]). Each beat
    /// resets the superstep engine's per-attempt `idle_timeout` timer,
    /// which is how a node that is merely slow is told apart from one that
    /// has stalled.
    ///
    /// This is the service's implementation of the defaulted
    /// `PaladinPort::execute_observed` contract: the service itself
    /// implements `PaladinExecutorPort` (not `PaladinPort`), so the
    /// progress-reporting entry point is exposed as an inherent method the
    /// `PaladinPort` adapter over this service delegates to.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    /// # use paladin::application::services::paladin::paladin_builder::PaladinBuilder;
    /// # use paladin_core::platform::container::heartbeat::HeartbeatHandle;
    /// # use paladin_ports::output::llm_port::LlmPort;
    /// # use std::sync::Arc;
    /// # async fn example(llm_port: Arc<dyn LlmPort>, service: PaladinExecutionService) -> Result<(), Box<dyn std::error::Error>> {
    /// # let paladin = PaladinBuilder::new(llm_port).system_prompt("test").build().await?;
    /// let heartbeat = HeartbeatHandle::new();
    /// let result = service.execute_observed(&paladin, "Summarise", &heartbeat).await?;
    /// assert!(heartbeat.beats() >= 1, "at least one LLM call completed");
    /// println!("{}", result.output);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn execute_observed(
        &self,
        paladin: &Paladin,
        input: &str,
        heartbeat: &HeartbeatHandle,
    ) -> Result<PaladinResult, PaladinError> {
        self.execute_scoped(paladin, input, Some(heartbeat), &RunScope::default())
            .await
    }

    /// Execute a Paladin under a host-issued [`RunScope`] (Doc 05 RT-04,
    /// D-21) -- the real entry point `execute` and `execute_observed` both
    /// are, each with `RunScope::default()` (one implementation, three
    /// doors).
    ///
    /// Runs EXACTLY the path [`PaladinExecutionService::execute`] runs --
    /// same reasoning loop, same timeout wrapper -- resolving `scope`'s
    /// Vault grant via [`PaladinExecutionService::confined_vault`] before
    /// dispatching. `heartbeat` is `Some` only on the observed path,
    /// exactly like `execute_bounded`'s own contract.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    /// # use paladin::application::services::paladin::paladin_builder::PaladinBuilder;
    /// # use paladin_core::platform::container::run_scope::RunScope;
    /// # use paladin_ports::output::llm_port::LlmPort;
    /// # use std::sync::Arc;
    /// # async fn example(llm_port: Arc<dyn LlmPort>, service: PaladinExecutionService) -> Result<(), Box<dyn std::error::Error>> {
    /// # let paladin = PaladinBuilder::new(llm_port).system_prompt("test").build().await?;
    /// let result = service
    ///     .execute_scoped(&paladin, "Summarise", None, &RunScope::default())
    ///     .await?;
    /// println!("{}", result.output);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn execute_scoped(
        &self,
        paladin: &Paladin,
        input: &str,
        heartbeat: Option<&HeartbeatHandle>,
        scope: &RunScope,
    ) -> Result<PaladinResult, PaladinError> {
        let execution_id = uuid::Uuid::new_v4();
        // --- D-21/D-25: resolved here (before dispatch) so the run's
        // `ModelCallContext` (built inside `execute_internal`) carries the
        // SAME `ConfinedVault` handle `VaultRecallMiddleware` reads --
        // exactly one resolution point, per `confined_vault`'s own contract.
        let confined_vault = self.confined_vault(scope);
        // D-07: resolved here, once, from this call's own `scope` -- never
        // recomputed inside `execute_internal`'s per-loop-iteration body.
        // Phase 40 D-16: the ledger scope rides beside the run id -- the
        // scope's own `ledger_scope` (the submitting principal's tenant and
        // API key id, set by the run worker or the HTTP agent handler), or
        // the unattributed sentinel when this scope carries none (D-10).
        let ledger_target =
            self.ledger_run_id(scope, execution_id)
                .map(|run_id| AgentLoopLedgerTarget {
                    run_id,
                    scope: scope
                        .ledger_scope
                        .clone()
                        .unwrap_or_else(LedgerScope::unattributed),
                });
        info!(
            "Starting scoped Paladin execution: id={}, name={}, input_len={}, vault_namespace={}",
            execution_id,
            paladin.data.name,
            input.len(),
            confined_vault
                .as_ref()
                .map(|v| v.granted().to_string())
                .unwrap_or_else(|| "none".to_string())
        );
        // ALLOW-05 (Phase 42 D-11): the Treasurer-derived budget this call's scope carries rides
        // down to the run's `ModelCallContext`, where the one `TokenBudget` reads it.
        self.execute_bounded(
            paladin,
            input,
            execution_id,
            heartbeat,
            confined_vault,
            ledger_target,
            scope.derived_token_budget.clone(),
        )
        .await
    }

    /// The shared body of `execute`, `execute_observed` and `execute_scoped`:
    /// the same per-execution timeout wrapper around
    /// [`Self::execute_internal`], differing only in whether a heartbeat is
    /// threaded through.
    #[allow(clippy::too_many_arguments)]
    async fn execute_bounded(
        &self,
        paladin: &Paladin,
        input: &str,
        execution_id: uuid::Uuid,
        heartbeat: Option<&HeartbeatHandle>,
        confined_vault: Option<ConfinedVault>,
        ledger_target: Option<AgentLoopLedgerTarget>,
        derived_token_budget: Option<DerivedTokenBudget>,
    ) -> Result<PaladinResult, PaladinError> {
        let start_time = Instant::now();
        let timeout_duration = Duration::from_secs(paladin.data.max_loops.as_u32() as u64 * 60);

        // The call's own send record (Phase 66 D-21): a child of any enclosing scope, sharing its
        // spend accumulator and owning fresh send counters, or a fresh scope when none is
        // visible. A peer execution polled in the same task under the same enclosing scope
        // never touches these counters, so a peer's settled send cannot hide this call's cut.
        let call_scope = ATTEMPT_SPEND
            .try_with(SpendScope::child_with_own_sends)
            .unwrap_or_default();

        // Wrap execution with timeout
        let execution_future = ATTEMPT_SPEND.scope(
            call_scope.clone(),
            self.execute_internal(
                paladin,
                input,
                execution_id,
                heartbeat,
                confined_vault,
                ledger_target,
                derived_token_budget,
            ),
        );

        match timeout(timeout_duration, execution_future).await {
            Ok(result) => {
                let elapsed = start_time.elapsed();
                info!(
                    "Paladin execution completed: id={}, duration_ms={}, success={}",
                    execution_id,
                    elapsed.as_millis(),
                    result.is_ok()
                );
                result
            }
            Err(_) => {
                let elapsed = start_time.elapsed();
                if call_scope.sends_cut_in_flight() > 0 {
                    // A request that may have been billed was cut in flight: report it as the
                    // `Permanent` failure no retry layer re-sends (Phase 66 D-21), not as the
                    // `Transient` timeout an Aegis or Conclave retry would re-send.
                    error!(
                        "Paladin execution timed out with a model request in flight: id={}, \
                         duration_ms={}",
                        execution_id,
                        elapsed.as_millis()
                    );
                    return Err(cut_in_flight_failure(timeout_duration));
                }
                error!(
                    "Paladin execution timed out: id={}, duration_ms={}",
                    execution_id,
                    elapsed.as_millis()
                );
                Err(PaladinError::Timeout(elapsed.as_secs()))
            }
        }
    }

    /// Execute a Paladin with vision capabilities
    ///
    /// Validates that the Paladin has vision enabled and the LLM provider supports vision.
    /// Executes vision analysis using the registered vision adapters.
    #[cfg(feature = "vision")]
    pub async fn execute_with_vision(
        &self,
        paladin: &Paladin,
        task: &str,
        images: Vec<VisionContent>,
    ) -> Result<PaladinResult, PaladinError> {
        // Step 1: Validate vision is enabled on the Paladin
        if !paladin.data.vision_enabled {
            return Err(PaladinError::ConfigurationError(
                "Vision execution requires vision_enabled=true. Use PaladinBuilder::enable_vision(true)".to_string(),
            ));
        }

        // Step 2: Check if LLM provider supports vision
        let capabilities = self.llm_port.get_capabilities();
        if !capabilities.supports_vision {
            return Err(PaladinError::ConfigurationError(format!(
                "LLM provider '{}' does not support vision capabilities. Use a vision-capable model like gpt-4o-mini or claude-3-opus",
                self.llm_port.get_provider_name()
            )));
        }

        // Step 3: Extract provider from model name
        let model = paladin.data.model.as_str();
        let provider = self.extract_provider_from_model(model)?;

        // Step 4: Get vision adapter for provider
        let vision_adapter = self.vision_adapters.get(&provider).ok_or_else(|| {
            PaladinError::ExecutionError(format!(
                "No vision adapter registered for provider: {}. Available: {:?}",
                provider,
                self.vision_adapters.keys().collect::<Vec<_>>()
            ))
        })?;

        // Step 5: Determine timeout from paladin config
        let timeout_secs = paladin.data.max_loops.as_u32() as u64 * 60;
        let timeout_duration = Duration::from_secs(timeout_secs);

        // Step 6: Execute vision analysis with timeout. The call's own send record (D-21) is
        // read when the bound fires, exactly as in `execute_bounded`.
        let call_scope = ATTEMPT_SPEND
            .try_with(SpendScope::child_with_own_sends)
            .unwrap_or_default();
        let vision_future = ATTEMPT_SPEND.scope(call_scope.clone(), async {
            vision_adapter
                .analyze_image(
                    task,
                    images.clone(),
                    model,
                    Some(4000), // Default max tokens for vision
                )
                .await
                .map_err(|e| match e {
                    crate::core::platform::container::vision::VisionError::InvalidRequest(msg) => {
                        PaladinError::ExecutionError(msg)
                    }
                    crate::core::platform::container::vision::VisionError::Timeout(secs) => {
                        PaladinError::ExecutionError(format!(
                            "Vision request timed out after {} seconds",
                            secs
                        ))
                    }
                    crate::core::platform::container::vision::VisionError::MaxRetriesExceeded(
                        attempts,
                    ) => PaladinError::ExecutionError(format!(
                        "Max retries exceeded: {} attempts",
                        attempts
                    )),
                    // The request may have been billed and was not re-sent: `Permanent`, so no
                    // Aegis or Conclave retry sends it again (WR-06, D-23).
                    crate::core::platform::container::vision::VisionError::PostSendFailure(
                        message,
                    ) => PaladinError::LlmFailure {
                        transience: Transience::Permanent,
                        status: None,
                        provider: Some(provider.clone()),
                        message,
                    },
                    _ => PaladinError::ExecutionError(e.to_string()),
                })
        });
        let vision_result = timeout(timeout_duration, vision_future)
            .await
            .map_err(|_| {
                if call_scope.sends_cut_in_flight() > 0 {
                    // The bound cut a send that may have been billed: `Permanent`, so a
                    // `TransientAndUnknown` retry policy does not send it again (D-21).
                    error!(
                        "Vision execution timed out with a model request in flight after {} seconds",
                        timeout_secs
                    );
                    cut_in_flight_failure(timeout_duration)
                } else {
                    PaladinError::ExecutionError(format!(
                        "Vision execution timed out after {} seconds",
                        timeout_secs
                    ))
                }
            })??;

        // Step 7: Check for stop words
        for stop_word in &paladin.data.stop_words {
            if vision_result.content.contains(stop_word) {
                return Err(PaladinError::ExecutionError(format!(
                    "Stop word detected: {}",
                    stop_word
                )));
            }
        }

        // Step 8: Store in garrison if configured
        if let Some(ref garrison) = self.garrison {
            // Store user message with task
            let user_entry = GarrisonEntry::new(ConversationRole::User, task.to_string());
            garrison.remember(user_entry).await.map_err(|e| {
                warn!("Failed to store user vision message in garrison: {}", e);
                PaladinError::ExecutionError(format!("Garrison storage failed: {}", e))
            })?;

            // Store assistant response
            let assistant_entry =
                GarrisonEntry::new(ConversationRole::Assistant, vision_result.content.clone());
            garrison.remember(assistant_entry).await.map_err(|e| {
                warn!(
                    "Failed to store assistant vision response in garrison: {}",
                    e
                );
                PaladinError::ExecutionError(format!("Garrison storage failed: {}", e))
            })?;
        }

        // Step 9: Build and return PaladinResult
        Ok(PaladinResult {
            output: vision_result.content,
            loop_count: 1, // Vision is single-shot
            usage: paladin_core::platform::container::token_usage::TokenUsage::new(
                vision_result.token_usage.prompt_tokens,
                vision_result.token_usage.completion_tokens,
            ),
            stop_reason: StopReason::Completed,
            execution_time_ms: 0, // Will be set by caller if needed
            ..Default::default()
        })
    }

    /// Extract provider name from model string
    ///
    /// Examples:
    /// - "gpt-4o-mini" → "openai"
    /// - "claude-3-opus" → "anthropic"
    #[cfg(feature = "vision")]
    fn extract_provider_from_model(&self, model: &str) -> Result<String, PaladinError> {
        if model.starts_with("gpt-") || model.starts_with("o1-") {
            Ok("openai".to_string())
        } else if model.starts_with("claude-") {
            Ok("anthropic".to_string())
        } else {
            Err(PaladinError::ConfigurationError(format!(
                "Cannot determine provider from model: {}. Use gpt-* or claude-* models",
                model
            )))
        }
    }

    /// Internal execution logic without timeout wrapper.
    ///
    /// `heartbeat` is `Some` only on the `execute_observed` path (D-19):
    /// it is beaten after every completed LLM call and after every
    /// Armament invocation, and never consulted otherwise, so the
    /// unobserved `execute` path is byte-identical to before plan 25-09.
    #[allow(clippy::too_many_arguments)]
    async fn execute_internal(
        &self,
        paladin: &Paladin,
        input: &str,
        execution_id: uuid::Uuid,
        heartbeat: Option<&HeartbeatHandle>,
        confined_vault: Option<ConfinedVault>,
        ledger_target: Option<AgentLoopLedgerTarget>,
        derived_token_budget: Option<DerivedTokenBudget>,
    ) -> Result<PaladinResult, PaladinError> {
        let start_time = Instant::now();
        let mut usage = paladin_core::platform::container::token_usage::TokenUsage::default();
        // D-10: cost rides beside usage everywhere usage travels -- one
        // `CostTally` per run, folded from every model call's `LlmResponse.cost`
        // at the exact point `usage` accumulates that call's `TokenUsage`
        // (below). `None` propagates: if any call in this run was unpriced,
        // the run's cost is `None`, never a partial sum (D-00c).
        let mut cost_tally = paladin_core::platform::container::cost::CostTally::new();
        let mut accumulated_output = String::new();
        let mut _retrieval_latency_ms = 0u64;
        let mut _memories_retrieved_count = 0usize;
        let mut _extraction_triggered = false;
        let mut handoff_history = Vec::new();
        // FT-FR-17 (D-26): the provider that served the latest loop, copied
        // from the `paladin.served_by` metadata key a `FallbackLlmAdapter`
        // stamps on its response. A plain adapter stamps nothing, so this
        // stays `None` and the serialised result is byte-identical to before.
        let mut served_by: Option<String> = None;
        // Phase 50 (ADR-0061 (h), owner reading R-1): the `paladin.*` visibility keys every
        // model call of this run stamped, merged by `merge_run_metadata`. A run whose calls
        // stamped nothing leaves it empty, so the serialised result is unchanged.
        let mut collected_metadata: BTreeMap<String, String> = BTreeMap::new();

        // =======================================================================
        // LAYER 1: Autonomous Planning & Prompt Generation (Optional, Pre-Exec)
        // =======================================================================

        // Apply Layer 1a: Planning (if enabled)
        let task_plan = self
            .apply_layer1_planning(paladin, input, execution_id)
            .await;

        // Apply Layer 1b: Prompt Generation (if enabled)
        let generated_prompt = self
            .apply_layer1_prompt_generation(paladin, execution_id)
            .await;

        // Use generated prompt if available, otherwise use configured prompt
        let effective_system_prompt = generated_prompt
            .as_ref()
            .unwrap_or(&paladin.data.system_prompt);

        // =======================================================================
        // CORE LAYER 0: Standard Execution (Always Runs)
        // =======================================================================

        // Step 1: Retrieve relevant context from Sanctum if RAG is configured
        let retrieved_context = if self.check_sanctum_configured() {
            debug!(
                "Sanctum configured, retrieving context: execution_id={}",
                execution_id
            );
            let retrieval_start = Instant::now();

            match self
                .retrieve_context_with_timeout(paladin, input, execution_id)
                .await
            {
                Ok(results) => {
                    _retrieval_latency_ms = retrieval_start.elapsed().as_millis() as u64;
                    _memories_retrieved_count = results.len();

                    // Format results into context string
                    let context = if results.is_empty() {
                        String::new()
                    } else {
                        self.format_retrieved_context(&results)
                    };

                    info!(
                        "RAG retrieval succeeded: execution_id={}, memories={}, shed={}, latency_ms={}",
                        execution_id,
                        _memories_retrieved_count,
                        results.shed.len(),
                        _retrieval_latency_ms
                    );
                    Some(context)
                }
                Err(e) => {
                    _retrieval_latency_ms = retrieval_start.elapsed().as_millis() as u64;
                    warn!(
                        "RAG retrieval failed: execution_id={}, error={}, latency_ms={}",
                        execution_id, e, _retrieval_latency_ms
                    );
                    None
                }
            }
        } else {
            None
        };

        // Store user input in garrison if available
        if let Some(garrison) = &self.garrison {
            let user_entry = GarrisonEntry::new(ConversationRole::User, input.to_string());
            garrison.remember(user_entry).await?;
            debug!(
                "Stored user input in garrison: execution_id={}",
                execution_id
            );
        }

        // Retrieve conversation history if garrison is available. D-14:
        // `recall_limit` replaces the hard-coded 20 only once a caller has
        // installed it (alongside a `HistoryTrimmer`); with no override this
        // is byte-for-byte today's behavior (X-03).
        let conversation_history = if let Some(garrison) = &self.garrison {
            let recall_limit = self.recall_limit.unwrap_or(20) as usize;
            let history = garrison.recall_recent(recall_limit).await?;
            let recalled_count = history.len();
            // D-16: latest-summary-wins is applied HERE, at the one place a
            // recalled Garrison window becomes a run's history, so the
            // trimmer, the summarizer and the renderer all read the same
            // "effective history" -- see `effective_history`'s own doc for
            // why old summaries are skipped rather than deleted.
            let history = effective_history(history);
            debug!(
                "Retrieved {} messages from garrison (effective history: {} after D-16's \
                 latest-summary-wins rule): execution_id={}",
                recalled_count,
                history.len(),
                execution_id
            );
            history
        } else {
            vec![]
        };

        // The ExecutionMiddleware chain's per-run context (Doc 05 D-03):
        // constructed once for the whole run so `scratch` and the typed
        // state bag live across every loop iteration. The assembly is
        // replaced every iteration below.
        let mut middleware_cx = ModelCallContext::new(
            execution_id,
            paladin,
            PromptAssembly::new(effective_system_prompt.clone(), input, "", vec![], None),
        );
        // 28-06, D-03: this service's own explicit handle (if wired via
        // `with_trace_emitter`) takes precedence over the ambient
        // `current_trace_emitter()` a real run's worker dispatch sets --
        // see `ModelCallContext::trace_emitter`'s own doc comment.
        middleware_cx.trace_emitter = self.trace_emitter.clone();
        // D-22: resolved BEFORE `confined_vault` is moved into
        // `middleware_cx.vault` below, from a clone of the same handle --
        // so the tool-call branch and `VaultRecallMiddleware` observe the
        // exact same grant for this run.
        let effective_arsenal = self.effective_arsenal(confined_vault.as_ref());

        // D-21/D-25: the run's Vault grant, resolved once by
        // `execute_scoped` before dispatch, is set once here and read (never
        // mutated) by `VaultRecallMiddleware` on loop 0.
        middleware_cx.vault = confined_vault;
        // ALLOW-05 (Phase 42 D-11): the Treasurer-derived budget for THIS run, set once from the
        // call's `RunScope` and read (never mutated) by `TokenBudget::after_model`. Per-run
        // scratch on the context, so concurrent runs through this shared service never see each
        // other's figure.
        middleware_cx.set_derived_token_budget(derived_token_budget);

        // Execute reasoning loop
        for loop_num in 1..=paladin.data.max_loops.as_u32() {
            debug!(
                "Paladin loop iteration: id={}, loop={}/{}",
                execution_id, loop_num, paladin.data.max_loops
            );

            // =======================================================================
            // LAYER 2: Dynamic Temperature (Optional, Per-Loop)
            // =======================================================================
            let effective_temperature = self.apply_layer2_dynamic_temperature(paladin, loop_num);

            // Build the prompt assembly for this iteration with conversation
            // history and RAG context (D-02). Use effective_system_prompt
            // from Layer 1 (generated or original).
            middleware_cx.assembly = PromptAssembly::new(
                effective_system_prompt.clone(),
                input,
                accumulated_output.as_str(),
                conversation_history.clone(),
                retrieved_context.clone(),
            );
            middleware_cx.loop_index = loop_num - 1;

            // --- D-04: before_model fires once per iteration, after the
            // assembly is built and before the model call.
            let before_outcome = run_before(&self.middleware, &mut middleware_cx).await?;
            let reached = match before_outcome {
                BeforeOutcome::Continue { reached } => reached,
                BeforeOutcome::Finish { result, reached } => {
                    // A middleware finished the run before any model call
                    // this iteration -- still run `after_model` over the
                    // reached prefix (D-06), on a synthetic response view
                    // built from the FinalResult, then return without
                    // calling the LLM.
                    let mut synthetic_view = LlmResponseView {
                        content: result.output.clone(),
                        usage: paladin_core::platform::container::token_usage::TokenUsage::default(
                        ),
                        finish_reason: paladin_ports::output::llm_port::FinishReason::Stop,
                        function_call: None,
                    };
                    // CR-02 (26-REVIEW.md): if a middleware in the reached
                    // prefix itself requests a `Finish` from `after_model`,
                    // that hook's own `FinalResult` (output AND
                    // stop_reason) wins over the original `before_model`
                    // `Finish`'s result -- mirroring the sibling
                    // post-model-call path below, which threads
                    // `final_result.stop_reason` through unconditionally.
                    let effective_result = run_after(
                        &self.middleware,
                        &mut middleware_cx,
                        &mut synthetic_view,
                        reached,
                    )
                    .await?
                    .unwrap_or(result);
                    accumulated_output = synthetic_view.content;

                    if let Some(garrison) = &self.garrison {
                        let assistant_entry = GarrisonEntry::new(
                            ConversationRole::Assistant,
                            accumulated_output.clone(),
                        );
                        garrison.remember(assistant_entry).await?;
                    }
                    if self.should_extract_memories(MemoryExtractionStrategy::OnCompletion) {
                        _extraction_triggered = true;
                        self.extract_memories_async(paladin, &conversation_history, execution_id);
                    }

                    return Ok(PaladinResult {
                        output: accumulated_output,
                        usage: usage.clone(),
                        // Same tally every other return path reports: a `before_model`
                        // stop on loop N must not discard the cost of loops 1..N-1
                        // (Phase 38 code review CR-01).
                        cost: cost_tally.total(),
                        execution_time_ms: start_time.elapsed().as_millis() as u64,
                        loop_count: loop_num,
                        stop_reason: effective_result.stop_reason,
                        plan: task_plan,
                        handoff_history,
                        served_by,
                        run_metadata: collected_metadata,
                    });
                }
            };

            let prompt = middleware_cx.assembly.render();

            // Execute with retry and circuit breaker (using effective temperature)
            let CallOutcome {
                response,
                bills: hop_bills,
            } = match self
                .execute_with_retry_and_temperature(
                    paladin,
                    &prompt,
                    effective_temperature,
                    execution_id,
                    loop_num,
                    &middleware_cx,
                )
                .await
            {
                Ok(outcome) => outcome,
                Err(failure) => {
                    // G-50-5a (plan 50-28): a call the vendor billed but that
                    // failed (a billed `EmptyCompletion` or `Refusal`) is
                    // folded into the run's tallies and settled exactly like a
                    // priced success -- same ordinal -- before the unchanged
                    // error leaves the loop. A billed failure is `Permanent`,
                    // so it is never retried and never settled twice; an
                    // unpriced bill (`cost: None`) folds its usage and settles
                    // nothing (D-00c). Plan 50-30: `hop_bills` holds the bill
                    // of every fallback hop moved past (a chain that ended in
                    // `AllProvidersFailed` after billed refusals), so all of
                    // the call's priced parts settle in ONE row.
                    //
                    // WR-03 (plan 50-32): the hop bills were counted into the
                    // attempt scope by their collector at the hop; only the
                    // failing call's own bills are recorded here.
                    for bill in failure.hop_bills.iter().chain(&failure.bills) {
                        usage += bill.usage.clone();
                        cost_tally.record_call(bill.cost.as_ref());
                    }
                    for bill in &failure.bills {
                        // G-50-5a (plan 50-29): a billed failure is a call the
                        // attempt was charged for -- reported to the attempt
                        // scope at the same fold as a success's call.
                        record_incurred_spend(&bill.usage, bill.cost.as_ref());
                    }
                    if let Some(target) = ledger_target.as_ref() {
                        let fallback_model = paladin.data.model.as_str();
                        let parts: Vec<(&str, &Cost)> =
                            priced_bill_parts(&failure.hop_bills, fallback_model)
                                .chain(priced_bill_parts(&failure.bills, fallback_model))
                                .collect();
                        self.settle_model_call(target, u64::from(loop_num), &parts)
                            .await;
                    }
                    if !failure.hop_bills.is_empty() || !failure.bills.is_empty() {
                        debug!(
                            "billed model call failed: id={}, loop={}, run_total_tokens={}",
                            execution_id, loop_num, usage.total_tokens
                        );
                    }
                    return Err(failure.error);
                }
            };

            // --- FT-FR-09, D-19: an LLM call completed -- progress.
            if let Some(heartbeat) = heartbeat {
                heartbeat.beat();
            }

            // Update accumulated token count -- BEFORE after_model, so a
            // built-in like TokenBudget reads the run's true running sum
            // (D-08). Accumulates through TokenUsage::AddAssign (D-06,
            // D-12) rather than a hand-rolled sum, so the three optional
            // cache/reasoning sub-counts merge under the same saturating
            // rule every other accumulator in the tree uses.
            //
            // G-50-5a remainder (a), plan 50-30: the bill of every fallback hop
            // this call moved past (a refusal the vendor billed) is folded the
            // same way first -- each one was a billed request, so it counts in
            // the run's usage and price. WR-03 (plan 50-32): the attempt's spend
            // already counted each one at its hop, so they are not recorded
            // into the scope again.
            for bill in &hop_bills {
                usage += bill.usage.clone();
                cost_tally.record_call(bill.cost.as_ref());
            }
            usage += response.usage.clone();
            cost_tally.record_call(response.cost.as_ref());
            // G-50-5a (plan 50-29): report this call to the Battalion attempt
            // that made it, at the exact point it is folded into the run's
            // own tallies, so the attempt can charge it however the run
            // ends. A no-op outside an engine attempt (no active scope).
            record_incurred_spend(&response.usage, response.cost.as_ref());
            // D-07/D-08 (39-05): settle this priced call at the exact point
            // its cost is folded into the run's own tally -- the same
            // response, the same model, so the ledger's breakdown key
            // matches the price that was actually computed from it (38-04).
            // Plan 50-30: the hopped-past bills settle in the SAME row (one
            // row per call ordinal, a per-model breakdown, A1-50-30); a call
            // with no hop bill settles exactly the one-part row it did before.
            if let Some(target) = ledger_target.as_ref() {
                let served_model = if response.model.is_empty() {
                    paladin.data.model.as_str()
                } else {
                    response.model.as_str()
                };
                let parts: Vec<(&str, &Cost)> =
                    priced_bill_parts(&hop_bills, paladin.data.model.as_str())
                        .chain(response.cost.as_ref().map(|cost| (served_model, cost)))
                        .collect();
                self.settle_model_call(target, u64::from(loop_num), &parts)
                    .await;
            }
            middleware_cx.cumulative_tokens = usage.total_tokens;
            if let Some(provider) = response.metadata.get(SERVED_BY_METADATA_KEY) {
                served_by = Some(provider.clone());
            }
            Self::merge_run_metadata(&mut collected_metadata, &response.metadata);

            // --- D-04: after_model fires on the FINAL response for this
            // iteration -- after the service's own buffered retry and
            // circuit breaker, never per attempt.
            let mut response_view = LlmResponseView::from_response(&response);
            if let Some(final_result) = run_after(
                &self.middleware,
                &mut middleware_cx,
                &mut response_view,
                reached,
            )
            .await?
            {
                accumulated_output = response_view.content;

                if let Some(garrison) = &self.garrison {
                    let assistant_entry =
                        GarrisonEntry::new(ConversationRole::Assistant, accumulated_output.clone());
                    garrison.remember(assistant_entry).await?;
                }
                if self.should_extract_memories(MemoryExtractionStrategy::OnCompletion) {
                    _extraction_triggered = true;
                    self.extract_memories_async(paladin, &conversation_history, execution_id);
                }

                return Ok(PaladinResult {
                    output: accumulated_output,
                    usage: usage.clone(),
                    cost: cost_tally.total(),
                    execution_time_ms: start_time.elapsed().as_millis() as u64,
                    loop_count: loop_num,
                    stop_reason: final_result.stop_reason,
                    plan: task_plan,
                    handoff_history,
                    served_by,
                    run_metadata: collected_metadata,
                });
            }

            accumulated_output = response_view.content;

            // =======================================================================
            // LAYER 3: Handoff Detection & Execution (Optional, Post-LLM)
            // =======================================================================

            // Check for tool calls and execute them if arsenal is available
            if let Some(function_call) = response_view.function_call.clone() {
                // Check if this is a handoff tool call (Layer 3)
                if self.is_handoff_tool_call(&function_call) {
                    info!(
                        "Handoff tool call detected: id={}, tool={}, loop={}",
                        execution_id, function_call.name, loop_num
                    );

                    // --- D-04: around_tool wraps the handoff branch too --
                    // a handoff is a tool call the model made.
                    let call = Self::function_call_to_armament_call(&function_call);
                    let mut tool_cx = ToolCallContext {
                        call: call.clone(),
                        kind: ToolCallKind::Handoff,
                        loop_index: middleware_cx.loop_index,
                        run_id: execution_id,
                        scratch: middleware_cx.scratch.clone(),
                        trace_emitter: middleware_cx.trace_emitter.clone(),
                    };
                    let flow = run_around_tool(&self.middleware, &mut tool_cx).await?;
                    // D-08: a stateful around_tool hook (e.g. ToolCallLimit)
                    // may have written to its working copy -- persist it
                    // back onto the run's own scratch so the next dispatch
                    // sees it.
                    middleware_cx.scratch = tool_cx.scratch;

                    match flow {
                        ToolFlow::Deny { reason } => {
                            let error_message = format!(
                                "\n\n🤝 Handoff Execution: {}\nResult: FAILED\nError: {}\n",
                                function_call.name, reason
                            );
                            accumulated_output.push_str(&error_message);
                        }
                        _ => {
                            let effective_call = match flow {
                                ToolFlow::Rewrite(rewritten) => rewritten,
                                _ => call,
                            };
                            let effective_function_call =
                                Self::armament_call_to_function_call(&effective_call);

                            // 28-06, D-04: the handoff is about to dispatch.
                            self.emit_tool_call_progress(&middleware_cx, &effective_call.tool_name);

                            // Execute handoff via HandoffService with retry logic
                            match self
                                .execute_handoff(
                                    &effective_function_call,
                                    paladin,
                                    execution_id,
                                    &mut handoff_history,
                                )
                                .await
                            {
                                Ok(handoff_result) => {
                                    accumulated_output.push_str("\n\n");
                                    accumulated_output.push_str(&handoff_result);

                                    // Store handoff result in garrison if available
                                    if let Some(garrison) = &self.garrison {
                                        let tool_entry = GarrisonEntry::new(
                                            ConversationRole::Tool,
                                            handoff_result,
                                        );
                                        garrison.remember(tool_entry).await?;
                                    }
                                }
                                Err(e) => {
                                    warn!(
                                        "Handoff execution failed: id={}, error={}",
                                        execution_id, e
                                    );
                                    // D-33/D-34: route through the shared
                                    // formatter, branching on the effective
                                    // tool-error policy for this tool name.
                                    match self
                                        .effective_tool_error_mode(&effective_function_call.name)
                                    {
                                        ToolErrorMode::FeedToModel => {
                                            let error_message = self
                                                .formatter
                                                .format_error(&effective_call, &e.to_string());
                                            accumulated_output.push_str("\n\n");
                                            accumulated_output.push_str(&error_message);
                                        }
                                        ToolErrorMode::FailRun => {
                                            return Err(PaladinError::ArmamentFailed {
                                                tool: effective_function_call.name.clone(),
                                                reason: ToolResultFormatter::sanitize_tool_text(
                                                    &e.to_string(),
                                                ),
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else if let Some(ref arsenal) = effective_arsenal {
                    // Regular tool execution (not a handoff)
                    debug!(
                        "Tool call detected: id={}, tool={}, loop={}",
                        execution_id, function_call.name, loop_num
                    );

                    match Self::parse_armament_call(&function_call) {
                        Err(e) => {
                            warn!(
                                "Tool execution failed: id={}, tool={}, error={}",
                                execution_id, function_call.name, e
                            );
                            let error_message = format!(
                                "\n\n🔧 Tool Execution: {}\nResult: FAILED\nError: {}\n",
                                function_call.name, e
                            );
                            accumulated_output.push_str(&error_message);
                        }
                        Ok(call) => {
                            // --- D-04: around_tool wraps the Arsenal branch.
                            let mut tool_cx = ToolCallContext {
                                call: call.clone(),
                                kind: ToolCallKind::Armament,
                                loop_index: middleware_cx.loop_index,
                                run_id: execution_id,
                                scratch: middleware_cx.scratch.clone(),
                                trace_emitter: middleware_cx.trace_emitter.clone(),
                            };
                            let flow = run_around_tool(&self.middleware, &mut tool_cx).await?;
                            // D-08: persist a stateful around_tool hook's
                            // working-copy mutations back onto the run's
                            // scratch (see the handoff branch above).
                            middleware_cx.scratch = tool_cx.scratch;

                            match flow {
                                ToolFlow::Deny { reason } => {
                                    let error_message = format!(
                                        "\n\n🔧 Tool Execution: {}\nResult: FAILED\nError: {}\n",
                                        function_call.name, reason
                                    );
                                    accumulated_output.push_str(&error_message);
                                }
                                _ => {
                                    let effective_call = match flow {
                                        ToolFlow::Rewrite(rewritten) => rewritten,
                                        _ => call,
                                    };

                                    // 28-06, D-04: the Armament call is
                                    // about to dispatch.
                                    self.emit_tool_call_progress(
                                        &middleware_cx,
                                        &effective_call.tool_name,
                                    );

                                    let tool_outcome = self
                                        .handle_tool_call(
                                            effective_call.clone(),
                                            arsenal.as_ref(),
                                            execution_id,
                                        )
                                        .await;
                                    // --- FT-FR-09, D-19: an Armament invocation resolved
                                    // (succeeded OR failed -- either way the node made
                                    // observable progress, not a stall).
                                    if let Some(heartbeat) = heartbeat {
                                        heartbeat.beat();
                                    }

                                    match tool_outcome {
                                        Ok(formatted_result) => {
                                            debug!(
                                                "Tool execution succeeded: id={}, tool={}",
                                                execution_id, effective_call.tool_name
                                            );
                                            // Inject tool result into accumulated output for next iteration
                                            accumulated_output.push_str("\n\n");
                                            accumulated_output.push_str(&formatted_result);

                                            // Store tool result in garrison if available
                                            if let Some(garrison) = &self.garrison {
                                                let tool_entry = GarrisonEntry::new(
                                                    ConversationRole::Tool,
                                                    formatted_result,
                                                );
                                                garrison.remember(tool_entry).await?;
                                            }
                                        }
                                        Err(e) => {
                                            warn!(
                                                "Tool execution failed: id={}, tool={}, error={}",
                                                execution_id, effective_call.tool_name, e
                                            );
                                            // D-33/D-34: route through the
                                            // shared formatter, branching on
                                            // the effective tool-error
                                            // policy for this tool name.
                                            match self.effective_tool_error_mode(
                                                &effective_call.tool_name,
                                            ) {
                                                ToolErrorMode::FeedToModel => {
                                                    let error_message =
                                                        self.formatter.format_error(
                                                            &effective_call,
                                                            &e.to_string(),
                                                        );
                                                    accumulated_output.push_str("\n\n");
                                                    accumulated_output.push_str(&error_message);
                                                }
                                                ToolErrorMode::FailRun => {
                                                    return Err(PaladinError::ArmamentFailed {
                                                        tool: effective_call.tool_name.clone(),
                                                        reason:
                                                            ToolResultFormatter::sanitize_tool_text(
                                                                &e.to_string(),
                                                            ),
                                                    });
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    warn!(
                        "Tool call requested but no arsenal available: id={}, tool={}",
                        execution_id, function_call.name
                    );
                }
            }

            // Check for stop words
            if let Some(stop_word) = self.check_stop_words(paladin, &accumulated_output) {
                warn!(
                    "Stop word detected: id={}, word={}, loop={}",
                    execution_id, stop_word, loop_num
                );
                return Err(PaladinError::StopWordDetected(stop_word));
            }

            // Check if we've reached max loops
            if loop_num == paladin.data.max_loops.as_u32() {
                debug!(
                    "Reached max loops: id={}, loops={}",
                    execution_id, paladin.data.max_loops
                );

                // Store assistant response in garrison if available
                if let Some(garrison) = &self.garrison {
                    let assistant_entry =
                        GarrisonEntry::new(ConversationRole::Assistant, accumulated_output.clone());
                    garrison.remember(assistant_entry).await?;
                    debug!(
                        "Stored assistant response in garrison: execution_id={}",
                        execution_id
                    );
                }

                // Trigger memory extraction on completion if configured
                if self.should_extract_memories(MemoryExtractionStrategy::OnCompletion) {
                    _extraction_triggered = true;
                    self.extract_memories_async(paladin, &conversation_history, execution_id);
                }

                // Return result with autonomous metadata (Phase 2 enhancement)
                return Ok(PaladinResult {
                    output: accumulated_output,
                    usage: usage.clone(),
                    cost: cost_tally.total(),
                    execution_time_ms: start_time.elapsed().as_millis() as u64,
                    loop_count: loop_num,
                    stop_reason: StopReason::MaxLoops,
                    plan: task_plan, // Layer 1 metadata
                    handoff_history, // Layer 3 metadata
                    served_by,       // FT-FR-17: serving provider (fallback chains only)
                    run_metadata: collected_metadata,
                });
            }
        }

        // This should not be reached due to the loop logic, but provide a fallback
        // Store response in garrison before returning
        if let Some(garrison) = &self.garrison {
            let assistant_entry =
                GarrisonEntry::new(ConversationRole::Assistant, accumulated_output.clone());
            garrison.remember(assistant_entry).await?;
        }

        // Trigger memory extraction on completion if configured
        if self.should_extract_memories(MemoryExtractionStrategy::OnCompletion) {
            _extraction_triggered = true;
            self.extract_memories_async(paladin, &conversation_history, execution_id);
        }

        Ok(PaladinResult {
            output: accumulated_output,
            usage: usage.clone(),
            cost: cost_tally.total(),
            execution_time_ms: start_time.elapsed().as_millis() as u64,
            loop_count: paladin.data.max_loops.as_u32(),
            stop_reason: StopReason::Completed,
            plan: task_plan, // Layer 1 metadata
            handoff_history, // Layer 3 metadata
            served_by,       // FT-FR-17: serving provider (fallback chains only)
            run_metadata: collected_metadata,
        })
    }

    /// Builds the prompt for an LLM call
    ///
    /// Combines the system prompt, RAG context, conversation history from Garrison,
    /// user input, and accumulated output from previous loops.
    // Exercised by unit tests; not on the default execution path.
    #[allow(dead_code)]
    fn build_prompt_with_history_and_rag(
        &self,
        paladin: &Paladin,
        input: &str,
        accumulated_output: &str,
        conversation_history: &[GarrisonEntry],
        rag_context: Option<&str>,
    ) -> String {
        let mut prompt = format!("{}\n\n", paladin.data.system_prompt);

        // Inject RAG context if available
        if let Some(context) = rag_context
            && !context.is_empty()
        {
            prompt.push_str("## Relevant Context from Memory\n");
            prompt.push_str(context);
            prompt.push_str("\n\n");
        }

        // Add conversation history if available
        if !conversation_history.is_empty() {
            prompt.push_str("Previous conversation:\n");
            for entry in conversation_history.iter().rev().take(10).rev() {
                // Most recent 10 entries
                let role_str = match entry.role {
                    ConversationRole::System => "System",
                    ConversationRole::User => "User",
                    ConversationRole::Assistant => "Assistant",
                    ConversationRole::Tool => "Tool",
                };
                prompt.push_str(&format!("{}: {}\n", role_str, entry.content));
            }
            prompt.push('\n');
        }

        prompt.push_str(&format!("User: {}\n", input));

        if !accumulated_output.is_empty() {
            prompt.push_str(&format!("Previous output: {}\n", accumulated_output));
        }

        prompt
    }

    // `build_prompt_with_custom_system` (the Layer-1-aware prompt builder
    // the reasoning loop used to call directly) is replaced by
    // `middleware::PromptAssembly::new` + `PromptAssembly::render` (D-02):
    // the loop now builds a `PromptAssembly` from exactly the same inputs,
    // runs the `before_model` chain over it, and renders it through the
    // same code path this method used to contain directly. `render()`'s
    // own doc test pins the byte-identical output.

    /// Checks if Sanctum (RAG) is configured and ready
    fn check_sanctum_configured(&self) -> bool {
        self.rag_retrieval_service.is_some()
    }

    /// Retrieves context from Sanctum with timeout
    ///
    /// Wraps RAG retrieval in a 5-second timeout to prevent blocking execution.
    async fn retrieve_context_with_timeout(
        &self,
        paladin: &Paladin,
        query: &str,
        execution_id: uuid::Uuid,
    ) -> Result<RagRetrievalResult, PaladinError> {
        if let Some(ref rag_service) = self.rag_retrieval_service {
            let paladin_id = paladin.uuid.to_string();

            match timeout(
                Duration::from_secs(5),
                rag_service.retrieve_context(&paladin_id, query),
            )
            .await
            {
                Ok(Ok(results)) => {
                    debug!(
                        "RAG retrieval completed: execution_id={}, results={}",
                        execution_id,
                        results.len()
                    );
                    Ok(results)
                }
                Ok(Err(e)) => {
                    warn!(
                        "RAG retrieval failed: execution_id={}, error={}",
                        execution_id, e
                    );
                    Err(PaladinError::ExecutionError(format!(
                        "RAG retrieval failed: {}",
                        e
                    )))
                }
                Err(_) => {
                    warn!("RAG retrieval timed out: execution_id={}", execution_id);
                    Err(PaladinError::Timeout(5))
                }
            }
        } else {
            Err(PaladinError::ConfigurationError(
                "RAG retrieval service not configured".to_string(),
            ))
        }
    }

    /// Formats retrieved search results into a context string for injection
    ///
    /// When `results.shed` is non-empty, appends the shared RAG omission marker
    /// (`rag_omission_marker`, D-15) so this renderer and
    /// `RagRetrievalService::format_for_prompt` can never emit a byte-different line
    /// for the same result.
    fn format_retrieved_context(&self, results: &RagRetrievalResult) -> String {
        if results.is_empty() {
            return String::new();
        }

        let mut context = String::new();
        for (i, m) in results.memories.iter().enumerate() {
            context.push_str(&format!(
                "{}. [Score: {:.2}] {}\n",
                i + 1,
                m.result.score,
                m.body
            ));
        }

        if !results.shed.is_empty() {
            context.push_str(&rag_omission_marker(
                results.shed.len(),
                results.allotted_tokens,
            ));
        }

        context
    }

    /// Checks if memories should be extracted based on the strategy
    fn should_extract_memories(&self, strategy: MemoryExtractionStrategy) -> bool {
        self.memory_extraction_service.is_some()
            && matches!(strategy, MemoryExtractionStrategy::OnCompletion)
    }

    /// Spawns an async task to extract memories in the background
    ///
    /// This runs asynchronously so it doesn't block Paladin execution completion.
    fn extract_memories_async(
        &self,
        paladin: &Paladin,
        conversation_history: &[GarrisonEntry],
        execution_id: uuid::Uuid,
    ) {
        if let Some(ref extraction_service) = self.memory_extraction_service {
            let paladin_id = paladin.uuid.to_string();
            let conversation = conversation_history.to_vec();
            let service = Arc::clone(extraction_service);

            // Spawn background task
            tokio::spawn(async move {
                let start = Instant::now();
                debug!(
                    "Starting background memory extraction: execution_id={}, conversations={}",
                    execution_id,
                    conversation.len()
                );

                match service.extract_memories(&paladin_id, &conversation).await {
                    Ok(extracted_entries) => {
                        let elapsed = start.elapsed();
                        info!(
                            "Memory extraction completed: execution_id={}, memories_extracted={}, duration_ms={}",
                            execution_id,
                            extracted_entries.len(),
                            elapsed.as_millis()
                        );
                    }
                    Err(e) => {
                        let elapsed = start.elapsed();
                        warn!(
                            "Memory extraction failed: execution_id={}, error={}, duration_ms={}",
                            execution_id,
                            e,
                            elapsed.as_millis()
                        );
                    }
                }
            });
        }
    }

    /// Checks if any stop words are present in the output
    ///
    /// Performs case-insensitive exact word matching.
    ///
    /// # Returns
    ///
    /// - `Some(stop_word)` if a stop word is found
    /// - `None` if no stop words are found
    fn check_stop_words(&self, paladin: &Paladin, output: &str) -> Option<String> {
        let output_lower = output.to_lowercase();

        for stop_word in paladin.data.stop_words.iter() {
            let stop_word_lower = stop_word.to_lowercase();

            // Check for exact word match (case-insensitive)
            if output_lower.contains(&stop_word_lower) {
                return Some(stop_word.clone());
            }
        }

        None
    }

    //
    // ==================== AUTONOMOUS ORCHESTRATION LAYERS ====================
    // Phase 4 (Epic 21): Layered autonomous feature execution
    // Layer 0: Core execution (always runs)
    // Layer 1: Planning & Prompts (optional, pre-execution)
    // Layer 2: Dynamic Temperature (optional, per-loop)
    // Layer 3: Handoff Detection (optional, post-LLM)
    // =========================================================================
    //

    /// Layer 1: Apply planning if autonomous_planning is enabled
    ///
    /// Generates a task plan before execution begins. If planning fails,
    /// logs a warning and continues with core execution (graceful degradation).
    ///
    /// # Arguments
    ///
    /// * `paladin` - The Paladin configuration
    /// * `input` - User input/task description
    /// * `execution_id` - Unique execution ID for logging
    ///
    /// # Returns
    ///
    /// `Some(TaskPlan)` if planning succeeds, `None` if disabled or failed
    async fn apply_layer1_planning(
        &self,
        paladin: &Paladin,
        input: &str,
        execution_id: uuid::Uuid,
    ) -> Option<crate::core::platform::container::planning::TaskPlan> {
        // Check if planning is enabled
        if !paladin.data.autonomous_planning {
            debug!(
                "Planning disabled: execution_id={}, autonomous_planning=false",
                execution_id
            );
            return None;
        }

        // Check if planning service is available
        let planning_service = match &self.planning_service {
            Some(service) => service,
            None => {
                warn!(
                    "Planning enabled but no planning service configured: execution_id={}",
                    execution_id
                );
                return None;
            }
        };

        info!(
            "Generating task plan: execution_id={}, input_len={}",
            execution_id,
            input.len()
        );

        // Use model from paladin config (Phase 1 enhancement)
        let model = paladin.data.model.as_str();

        // Attempt to generate plan with graceful degradation
        match planning_service.create_plan(input, 10, model).await {
            Ok(plan) => {
                info!(
                    "Planning succeeded: execution_id={}, subtasks={}",
                    execution_id,
                    plan.subtasks.len()
                );
                Some(plan)
            }
            Err(e) => {
                warn!(
                    "Planning failed, continuing with core execution: execution_id={}, error={}",
                    execution_id, e
                );
                None
            }
        }
    }

    /// Layer 1: Apply prompt generation if autonomous_prompts is enabled
    ///
    /// Generates a dynamic system prompt based on agent description. If generation
    /// fails, logs a warning and uses the existing system prompt (graceful degradation).
    ///
    /// # Arguments
    ///
    /// * `paladin` - The Paladin configuration (may be mutated if prompt generation succeeds)
    /// * `execution_id` - Unique execution ID for logging
    ///
    /// # Returns
    ///
    /// `Some(String)` with the generated prompt if successful, `None` if disabled or failed
    async fn apply_layer1_prompt_generation(
        &self,
        paladin: &Paladin,
        execution_id: uuid::Uuid,
    ) -> Option<String> {
        // Check if prompt generation is enabled
        if !paladin.data.autonomous_prompts {
            debug!(
                "Prompt generation disabled: execution_id={}, autonomous_prompts=false",
                execution_id
            );
            return None;
        }

        // Check if prompt generation service is available
        let prompt_service = match &self.prompt_generation_service {
            Some(service) => service,
            None => {
                warn!(
                    "Prompt generation enabled but no prompt service configured: execution_id={}",
                    execution_id
                );
                return None;
            }
        };

        // Check if agent has a description (required for prompt generation)
        if paladin.data.agent_description.is_empty() {
            warn!(
                "Prompt generation enabled but agent_description is empty: execution_id={}",
                execution_id
            );
            return None;
        }

        info!(
            "Generating system prompt: execution_id={}, agent={}",
            execution_id, paladin.data.name
        );

        // Use model from paladin config (Phase 1 enhancement)
        let model = paladin.data.model.as_str();

        // Attempt to generate prompt with graceful degradation
        match prompt_service
            .generate_prompt(&paladin.data.name, &paladin.data.agent_description, model)
            .await
        {
            Ok(generated_prompt) => {
                info!(
                    "Prompt generation succeeded: execution_id={}, prompt_len={}",
                    execution_id,
                    generated_prompt.len()
                );
                Some(generated_prompt)
            }
            Err(e) => {
                warn!(
                    "Prompt generation failed, using original prompt: execution_id={}, error={}",
                    execution_id, e
                );
                None
            }
        }
    }

    /// Layer 2: Calculate dynamic temperature for current loop iteration
    ///
    /// Applies temperature adjustment based on loop progress if dynamic_temperature is enabled.
    /// Temperature increases linearly from configured base to 1.0 over max_loops.
    ///
    /// # Arguments
    ///
    /// * `paladin` - The Paladin configuration
    /// * `loop_num` - Current loop iteration (1-indexed)
    ///
    /// # Returns
    ///
    /// Adjusted temperature value (base_temp + progress * (1.0 - base_temp))
    fn apply_layer2_dynamic_temperature(&self, paladin: &Paladin, loop_num: u32) -> f32 {
        // If dynamic temperature is disabled, return configured temperature
        if !paladin.data.dynamic_temperature {
            return paladin.data.temperature;
        }

        let base_temp = paladin.data.temperature;
        let max_loops = paladin.data.max_loops.as_u32() as f32;
        let current_loop = loop_num as f32;

        // Linear interpolation: temp = base + progress * (1.0 - base)
        // Loop 1: base_temp, Loop max: 1.0
        let progress = (current_loop - 1.0) / (max_loops - 1.0).max(1.0);
        let adjusted_temp = base_temp + progress * (1.0 - base_temp);

        debug!(
            "Dynamic temperature: loop={}/{}, base={}, adjusted={}",
            loop_num, paladin.data.max_loops, base_temp, adjusted_temp
        );

        adjusted_temp.clamp(0.0, 1.0)
    }

    /// Layer 3: Check if response contains handoff tool call
    ///
    /// Examines the LLM function call to determine if it's a handoff request.
    /// Handoff execution will be implemented in Phase 5.
    ///
    /// # Arguments
    ///
    /// * `function_call` - The function call from LLM response
    ///
    /// # Returns
    ///
    /// `true` if this is a handoff tool call, `false` otherwise
    fn is_handoff_tool_call(&self, function_call: &FunctionCall) -> bool {
        function_call.name == "handoff_to_specialist"
    }

    /// Layer 3: Execute a handoff to a specialist Paladin
    ///
    /// Parses the handoff tool call arguments, validates the specialist,
    /// and delegates execution via `HandoffService`. If no `HandoffService`
    /// is configured, returns a placeholder message.
    ///
    /// # Arguments
    ///
    /// * `function_call` - The handoff tool call from LLM
    /// * `paladin` - The current Paladin (coordinator)
    /// * `execution_id` - Unique execution ID for logging
    /// * `handoff_history` - Mutable reference to accumulate handoff records
    ///
    /// # Returns
    ///
    /// Formatted handoff result to inject into conversation
    async fn execute_handoff(
        &self,
        function_call: &FunctionCall,
        paladin: &Paladin,
        execution_id: uuid::Uuid,
        handoff_history: &mut Vec<crate::core::platform::container::handoff::HandoffRecord>,
    ) -> Result<String, PaladinError> {
        // Parse specialist name and task from function call arguments
        let args: Value = serde_json::from_str(&function_call.arguments).unwrap_or_default();
        let specialist_name = args["specialist_name"]
            .as_str()
            .unwrap_or("unknown")
            .to_string();
        let task_description = args["task_description"].as_str().unwrap_or("").to_string();

        info!(
            "Handoff execution: id={}, specialist={}, task_len={}",
            execution_id,
            specialist_name,
            task_description.len()
        );

        // Check if HandoffService is configured
        let handoff_service = match &self.handoff_service {
            Some(service) => service,
            None => {
                warn!(
                    "Handoff detected but no HandoffService configured: id={}",
                    execution_id
                );
                return Ok(format!(
                    "\n\n\u{1f91d} Handoff to '{}': No HandoffService configured. \
                     Configure with_handoff_service() on PaladinExecutionService.\n",
                    specialist_name
                ));
            }
        };

        // Create handoff context from the coordinator
        let context = crate::core::platform::container::handoff::HandoffContext::new(
            task_description.clone(),
            paladin.data.name.clone(),
        );

        // Execute the handoff via HandoffService with retry logic
        // Note: In a full implementation, specialist Paladins would be looked up
        // from a registry. For Phase 5, we use the coordinator as a stand-in.
        match handoff_service
            .execute_handoff(&specialist_name, &task_description, &context, paladin, self)
            .await
        {
            Ok((result, record)) => {
                info!(
                    "Handoff completed: id={}, specialist={}, result_len={}",
                    execution_id,
                    specialist_name,
                    result.len()
                );
                handoff_history.push(record);
                Ok(format!(
                    "\n\n\u{1f91d} Handoff to '{}':\n{}\n",
                    specialist_name, result
                ))
            }
            Err(handoff_err) => {
                warn!(
                    "Handoff failed: id={}, specialist={}, error={}",
                    execution_id, specialist_name, handoff_err
                );
                Err(PaladinError::ExecutionError(format!(
                    "Handoff to '{}' failed: {}",
                    specialist_name, handoff_err
                )))
            }
        }
    }

    //
    // ==================== END AUTONOMOUS LAYERS ====================
    //

    /// Executes an LLM call with retry logic, circuit breaker, and custom temperature
    ///
    /// This variant supports Layer 2 (dynamic temperature) by accepting a temperature
    /// parameter instead of using paladin.data.temperature.
    ///
    /// With no retry policy set on `cx`, implements today's exponential
    /// backoff unchanged: 100ms, 200ms, 400ms, etc. (D-11, X-03).
    ///
    /// # The single port/policy resolution point (D-11, assumption-delta)
    ///
    /// This is the ONE site in the service that resolves which
    /// [`paladin_ports::output::llm_port::LlmPort`] a model call reaches
    /// and which retry policy governs it: `cx.effective_llm(&self.llm_port)`
    /// (the override, if `ModelFallbackMiddleware` set one, else the
    /// service's own port, seeded as the default) and `cx.retry_policy`
    /// (set by `ModelRetryMiddleware`, else `None` -- today's shape). No
    /// other call site in this service chooses a port or a retry policy.
    ///
    /// # Arguments
    ///
    /// * `paladin` - The Paladin configuration
    /// * `prompt` - The prompt to send to the LLM
    /// * `temperature` - The temperature value to use for this call
    /// * `execution_id` - Unique ID for this execution (for logging)
    /// * `loop_num` - Current loop iteration number
    /// * `cx` - The run's `ModelCallContext`, read (never mutated) for its
    ///   `llm_override` and `retry_policy` (D-11)
    ///
    /// # Returns
    ///
    /// A [`CallOutcome`]: the served response plus the bills of every billed
    /// fallback hop moved past on the way (plan 50-30)
    ///
    /// # Errors
    ///
    /// Returns a [`CallFailure`] whose `error` is the `PaladinError` the
    /// caller sees, and whose `bills` carry the [`BilledUsage`] of every
    /// billed hop moved past (plan 50-30) and then of any attempt the vendor
    /// billed but that failed (G-50-5a, plan 50-28), recorded beside the
    /// `to_paladin_error` conversion. The `error` is returned if:
    /// - Circuit breaker is open
    /// - The failure is [`Transience::Permanent`](paladin_core::platform::container::transience::Transience::Permanent)
    ///   (e.g. a rejected credential or a malformed prompt) -- returned
    ///   immediately on the attempt that first observes it, never retried
    ///   (WR-02, `25-REVIEW.md`), whether or not a retry policy is active
    /// - An active retry policy's `RetryPredicate::admits` declines this
    ///   failure's transience (D-11) -- returned immediately, unretried
    /// - All retry attempts are exhausted
    /// - LLM call fails with a non-retryable error
    async fn execute_with_retry_and_temperature(
        &self,
        paladin: &Paladin,
        prompt: &str,
        temperature: f32,
        execution_id: uuid::Uuid,
        loop_num: u32,
        cx: &ModelCallContext<'_>,
    ) -> Result<CallOutcome, CallFailure> {
        // G-50-5a remainder (a), plan 50-30: one fresh collector around the
        // whole call -- every retry and every hop of each retry -- so a
        // `FallbackLlmAdapter` that hops past a billed refusal can hand its
        // bill to THIS call (A3-50-30); `PricingLlmAdapter` prices the
        // entries in place. Taken once the call ends: a success carries them
        // in `CallOutcome.bills`, a failure puts them before its own bill.
        let hopped = HoppedBills::new();
        let outcome = HOPPED_BILLS
            .scope(
                hopped.clone(),
                self.execute_with_retry_inner(
                    paladin,
                    prompt,
                    temperature,
                    execution_id,
                    loop_num,
                    cx,
                ),
            )
            .await;
        // WR-03 (plan 50-32): `count_and_take` counts into the attempt scope
        // any hop bill the chain recorded where no scope was visible, and
        // returns every hop bill; the ones recorded at their hop inside the
        // scope were counted then and are not counted again.
        let bills = hopped.count_and_take();
        match outcome {
            Ok(response) => Ok(CallOutcome { response, bills }),
            Err(mut failure) => {
                failure.hop_bills = bills;
                Err(failure)
            }
        }
    }

    /// The body of [`Self::execute_with_retry_and_temperature`]: every
    /// attempt of one model call under the retry policy and the circuit
    /// breaker, run inside that method's [`HOPPED_BILLS`] collector. Returns
    /// the served response, or a [`CallFailure`] carrying the failing
    /// attempts' own bills (the caller adds the hopped-past ones).
    async fn execute_with_retry_inner(
        &self,
        paladin: &Paladin,
        prompt: &str,
        temperature: f32,
        execution_id: uuid::Uuid,
        loop_num: u32,
        cx: &ModelCallContext<'_>,
    ) -> Result<paladin_ports::output::llm_port::LlmResponse, CallFailure> {
        // D-11 / the assumption-delta promote (see `ModelCallContext::effective_llm`'s
        // rustdoc): the effective port for THIS call is resolved here,
        // exactly once. The service's own `llm_port` is the seeded default;
        // `cx.llm_override` (set by `ModelFallbackMiddleware::before_model`)
        // is the override.
        let llm_port = cx.effective_llm(&self.llm_port);
        // D-11: a `ModelRetryMiddleware`-supplied policy drives attempts,
        // delays and the retry predicate below; with `None` the loop keeps
        // today's shape byte-for-byte (X-03).
        let retry_policy = cx.retry_policy.clone();
        let mut attempt = 0;
        let max_attempts = retry_policy
            .as_ref()
            .map(|policy| policy.max_attempts)
            .unwrap_or_else(|| paladin.data.max_loops.as_u32().min(10)); // Cap retries at 10 with no policy
        // G-50-5a: every bill an attempt of this call incurred. A billed error
        // is `Permanent` and returns on its own attempt, so this holds at most
        // one bill today; it is returned with whatever error ends the call.
        let mut bills: Vec<BilledUsage> = Vec::new();

        loop {
            attempt += 1;

            debug!(
                "LLM call attempt: id={}, loop={}, attempt={}/{}, temperature={}",
                execution_id, loop_num, attempt, max_attempts, temperature
            );

            // Create prompt item with custom temperature
            let prompt_data = PromptData {
                prompt_type: PromptType::User(UserPrompt {
                    query: prompt.to_string(),
                    context: None,
                }),
                content_attachments: vec![],
                parameters: PromptParameters {
                    max_tokens: None,
                    temperature: Some(temperature), // Use provided temperature
                    top_p: None,
                    frequency_penalty: None,
                    presence_penalty: None,
                    stop_sequences: if paladin.data.stop_words.is_empty() {
                        None
                    } else {
                        Some(paladin.data.stop_words.clone())
                    },
                },
                context: None,
                expected_output: None,
                tags: None,
                category: None,
                author: None,
                metadata: BTreeMap::new(),
            };

            let prompt_item = PromptItem {
                entity: Entity::new(prompt_data, Some(format!("execution-{}", execution_id))),
            };

            // Create LLM request. `cx.response_format` (RT-05, D-27, D-28) is
            // set exactly once, by a structured run's `execute_json_schema` --
            // an ordinary run's context never sets it, so this call is a
            // no-op for every existing caller (X-03).
            let mut request = LlmRequest::new(paladin.data.model.clone(), prompt_item);
            if let Some(response_format) = cx.response_format.clone() {
                request = request.with_response_format(response_format);
            }
            // D-00e: the agent is the second level of the reasoning-effort
            // precedence (request, agent, provider default, vendor default).
            // Set only when the agent set it, so an agent that sets neither
            // builds exactly the request it built before the knob existed;
            // the adapter then applies the provider default to a request that
            // carries none (plan 51-06).
            if let Some(effort) = paladin.data.reasoning_effort {
                request = request.with_reasoning(effort);
            }
            if let Some(fallback) = paladin.data.reasoning_fallback {
                request = request.with_reasoning_fallback(fallback);
            }

            // Wrap LLM call with circuit breaker (async version). Uses the
            // resolved `llm_port` (D-11's single resolution point), not
            // `self.llm_port` directly.
            let port = Arc::clone(&llm_port);
            // G-50-5a: the bill is kept from the `LlmError` before it is
            // converted -- the circuit breaker and the retry arms below only
            // ever see `PaladinError`.
            let mut attempt_bill: Option<BilledUsage> = None;
            let bill_slot = &mut attempt_bill;
            let result = self
                .circuit_breaker
                .call_async(async move {
                    match port.generate(request).await {
                        Ok(response) => Ok(response),
                        Err(e) => {
                            *bill_slot = e.billed_usage().cloned();
                            Err(to_paladin_error(&e))
                        }
                    }
                })
                .await;
            bills.extend(attempt_bill);

            match result {
                Ok(response) => {
                    debug!(
                        "LLM call succeeded: id={}, loop={}, attempt={}",
                        execution_id, loop_num, attempt
                    );
                    return Ok(response);
                }
                Err(PaladinError::CircuitBreakerOpen) => {
                    // Circuit breaker is open, fail fast
                    error!(
                        "Circuit breaker open: id={}, loop={}",
                        execution_id, loop_num
                    );
                    return Err(CallFailure {
                        error: PaladinError::CircuitBreakerOpen,
                        bills,
                        hop_bills: Vec::new(),
                    });
                }
                // WR-02 (`25-REVIEW.md`), D-11: a `Permanent` failure (e.g. a
                // rejected credential or a malformed prompt) needs operator
                // intervention, not a retry -- the identical request would
                // fail identically on every subsequent attempt, whether or
                // not a retry policy is active. Checked BEFORE any
                // policy/attempt-budget arm so it fails fast on the FIRST
                // attempt rather than burning the full retry budget first.
                // Returns the underlying typed error (usually
                // `PaladinError::LlmFailure`) rather than
                // `MaxRetriesExceeded`, so the operator sees the real
                // cause -- every adapter's own retry loop in this crate
                // (`anthropic::execute_with_retry`,
                // `deepseek::call_api_with_retry`,
                // `compat::CompatEngine::call_api_with_retry`) already
                // excludes its permanent-failure set for the same reason.
                Err(e) if e.transience() == Transience::Permanent => {
                    error!(
                        "LLM call failed permanently, not retrying: id={}, loop={}, attempt={}, error={}",
                        execution_id, loop_num, attempt, e
                    );
                    return Err(CallFailure {
                        error: e,
                        bills,
                        hop_bills: Vec::new(),
                    });
                }
                // D-11: with an active retry policy, `RetryPredicate::admits`
                // -- the SAME pure function
                // `paladin_battalion::engine::retry::should_retry` calls --
                // decides whether this transience is retried at all. With no
                // policy this arm never matches (`unwrap_or(false)`), so
                // every non-Permanent failure remains retryable, exactly as
                // today.
                Err(e)
                    if retry_policy
                        .as_ref()
                        .map(|policy| !policy.retry_on.admits(e.transience()))
                        .unwrap_or(false) =>
                {
                    warn!(
                        "LLM call failed with a policy-declined transience, not retrying: id={}, loop={}, attempt={}, error={}",
                        execution_id, loop_num, attempt, e
                    );
                    return Err(CallFailure {
                        error: e,
                        bills,
                        hop_bills: Vec::new(),
                    });
                }
                Err(_e) if attempt >= max_attempts => {
                    // Exhausted retries
                    error!(
                        "Max retries exhausted: id={}, loop={}, attempts={}",
                        execution_id, loop_num, attempt
                    );
                    return Err(CallFailure {
                        error: PaladinError::MaxRetriesExceeded(attempt),
                        bills,
                        hop_bills: Vec::new(),
                    });
                }
                Err(e) => {
                    // D-11: the delay before the NEXT attempt comes from
                    // `paladin_battalion::engine::retry::backoff_delay` when
                    // a policy is active; with none, today's
                    // `100ms * 2^(attempt-1)` shape is unchanged (X-03).
                    let backoff = match &retry_policy {
                        Some(policy) => {
                            paladin_battalion::engine::retry::backoff_delay(policy, attempt + 1)
                        }
                        None => Duration::from_millis(100 * 2u64.pow(attempt - 1)), // 100ms, 200ms, 400ms, ...
                    };
                    // WR-01 (28-REVIEW): emit `MiddlewareAction::Retry`
                    // exactly HERE -- the moment a retry is actually about
                    // to happen -- rather than unconditionally from
                    // `ModelRetryMiddleware::before_model` (which fired on
                    // every call, retried or not). Gated on `retry_policy`
                    // being `Some` so this never misattributes an event to
                    // `model_retry` when no such middleware is installed
                    // (the plain `100ms * 2^(attempt-1)` fallback path).
                    if retry_policy.is_some() {
                        cx.emit_middleware_event("model_retry", MiddlewareAction::Retry);
                    }
                    warn!(
                        "LLM call failed, retrying: id={}, loop={}, attempt={}, backoff_ms={}, error={}",
                        execution_id,
                        loop_num,
                        attempt,
                        backoff.as_millis(),
                        e
                    );
                    sleep(backoff).await;
                }
            }
        }
    }

    /// Executes an LLM call with retry logic and circuit breaker
    ///
    /// Implements exponential backoff: 100ms, 200ms, 400ms, etc.
    ///
    /// # Arguments
    ///
    /// * `paladin` - The Paladin configuration
    /// * `prompt` - The prompt to send to the LLM
    /// * `execution_id` - Unique ID for this execution (for logging)
    /// * `loop_num` - Current loop iteration number
    ///
    /// # Returns
    ///
    /// The LLM response or an error after exhausting retries
    // Retry + circuit-breaker call path; retained pending integration into the execution loop.
    #[allow(dead_code)]
    async fn execute_with_retry(
        &self,
        paladin: &Paladin,
        prompt: &str,
        execution_id: uuid::Uuid,
        loop_num: u32,
    ) -> Result<paladin_ports::output::llm_port::LlmResponse, PaladinError> {
        let mut attempt = 0;
        let max_attempts = paladin.data.max_loops.as_u32().min(10); // Cap retries at 10

        loop {
            attempt += 1;

            debug!(
                "LLM call attempt: id={}, loop={}, attempt={}/{}",
                execution_id, loop_num, attempt, max_attempts
            );

            // Create prompt item
            let prompt_data = PromptData {
                prompt_type: PromptType::User(UserPrompt {
                    query: prompt.to_string(),
                    context: None,
                }),
                content_attachments: vec![],
                parameters: PromptParameters {
                    max_tokens: None,
                    temperature: Some(paladin.data.temperature),
                    top_p: None,
                    frequency_penalty: None,
                    presence_penalty: None,
                    stop_sequences: if paladin.data.stop_words.is_empty() {
                        None
                    } else {
                        Some(paladin.data.stop_words.clone())
                    },
                },
                context: None,
                expected_output: None,
                tags: None,
                category: None,
                author: None,
                metadata: BTreeMap::new(),
            };

            let prompt_item = PromptItem {
                entity: Entity::new(prompt_data, Some(format!("execution-{}", execution_id))),
            };

            // Create LLM request
            let mut request = LlmRequest::new(paladin.data.model.clone(), prompt_item);
            if let Some(effort) = paladin.data.reasoning_effort {
                request = request.with_reasoning(effort);
            }
            if let Some(fallback) = paladin.data.reasoning_fallback {
                request = request.with_reasoning_fallback(fallback);
            }

            // Wrap LLM call with circuit breaker (async version)
            let llm_port = Arc::clone(&self.llm_port);
            let result = self
                .circuit_breaker
                .call_async(async move {
                    match llm_port.generate(request).await {
                        Ok(response) => Ok(response),
                        Err(e) => Err(to_paladin_error(&e)),
                    }
                })
                .await;

            match result {
                Ok(response) => {
                    debug!(
                        "LLM call succeeded: id={}, loop={}, attempt={}",
                        execution_id, loop_num, attempt
                    );
                    return Ok(response);
                }
                Err(PaladinError::CircuitBreakerOpen) => {
                    // Circuit breaker is open, fail fast
                    error!(
                        "Circuit breaker open: id={}, loop={}",
                        execution_id, loop_num
                    );
                    return Err(PaladinError::CircuitBreakerOpen);
                }
                // WR-02 (`25-REVIEW.md`): see the identical arm in
                // `execute_with_retry_and_temperature` for the full
                // rationale -- a `Permanent` failure needs operator
                // intervention, not a retry, and is checked before the
                // `attempt >= max_attempts` arm so it fails fast on the
                // FIRST attempt.
                Err(e) if e.transience() == Transience::Permanent => {
                    error!(
                        "LLM call failed permanently, not retrying: id={}, loop={}, attempt={}, error={}",
                        execution_id, loop_num, attempt, e
                    );
                    return Err(e);
                }
                Err(_e) if attempt >= max_attempts => {
                    // Exhausted retries
                    error!(
                        "Max retries exhausted: id={}, loop={}, attempts={}",
                        execution_id, loop_num, attempt
                    );
                    return Err(PaladinError::MaxRetriesExceeded(attempt));
                }
                Err(e) => {
                    // Retry with exponential backoff
                    let backoff_ms = 100 * 2u64.pow(attempt - 1);
                    warn!(
                        "LLM call failed, retrying: id={}, loop={}, attempt={}, backoff_ms={}, error={}",
                        execution_id, loop_num, attempt, backoff_ms, e
                    );
                    sleep(Duration::from_millis(backoff_ms)).await;
                }
            }
        }
    }

    /// Handles tool call execution and formatting
    ///
    /// Parses the function call, invokes the tool via Arsenal, and formats
    /// the result for injection into the conversation context.
    ///
    /// # Arguments
    ///
    /// * `function_call` - The function call details from the LLM
    /// * `arsenal` - The Arsenal port for tool execution
    /// * `execution_id` - Unique ID for this execution (for logging)
    ///
    /// # Returns
    ///
    /// Formatted tool result as a string, or error if tool execution fails
    async fn handle_tool_call(
        &self,
        call: ArmamentCall,
        arsenal: &dyn ArsenalPort,
        execution_id: uuid::Uuid,
    ) -> Result<String, ArsenalError> {
        debug!(
            "Invoking tool: id={}, tool={}, call_id={}",
            execution_id, call.tool_name, call.call_id
        );

        // Invoke the tool (clone because invoke takes ownership)
        let result = arsenal.invoke(call.clone()).await?;

        debug!(
            "Tool invocation completed: id={}, tool={}, success={}, time_ms={}",
            execution_id, call.tool_name, result.success, result.execution_time_ms
        );

        // Format result for LLM context
        let formatted = self.formatter.format_result(&call, &result);

        Ok(formatted)
    }

    /// Parse a [`FunctionCall`]'s JSON arguments into an [`ArmamentCall`]
    /// for Arsenal dispatch (Doc 05 D-04: the `around_tool` hook needs a
    /// concrete `ArmamentCall` before dispatch, so this parse -- previously
    /// inline in `handle_tool_call` -- now happens before the hook fires).
    ///
    /// # Errors
    ///
    /// Returns `ArsenalError::InvalidArguments` if `function_call.arguments`
    /// is not valid JSON -- exactly the error `handle_tool_call` used to
    /// surface, at exactly the same point (before any Arsenal dispatch).
    fn parse_armament_call(function_call: &FunctionCall) -> Result<ArmamentCall, ArsenalError> {
        let arguments: HashMap<String, Value> = serde_json::from_str(&function_call.arguments)
            .map_err(|e| {
                ArsenalError::InvalidArguments(format!("Failed to parse arguments JSON: {}", e))
            })?;
        Ok(ArmamentCall::new(&function_call.name, arguments))
    }

    /// Build an [`ArmamentCall`] representing a handoff tool call, for the
    /// `around_tool` hook (Doc 05 D-04: a handoff is a tool call the model
    /// made). Malformed JSON silently defaults to an empty argument map --
    /// the same fallback `execute_handoff`'s own parsing already applies,
    /// so this introduces no new failure mode on the handoff path.
    fn function_call_to_armament_call(function_call: &FunctionCall) -> ArmamentCall {
        let arguments: HashMap<String, Value> =
            serde_json::from_str(&function_call.arguments).unwrap_or_default();
        ArmamentCall::new(&function_call.name, arguments)
    }

    /// The inverse of [`Self::function_call_to_armament_call`]: rebuild a
    /// [`FunctionCall`] from a (possibly `ToolFlow::Rewrite`-replaced)
    /// [`ArmamentCall`] so `execute_handoff` (which takes a `FunctionCall`)
    /// can dispatch it.
    fn armament_call_to_function_call(call: &ArmamentCall) -> FunctionCall {
        FunctionCall {
            name: call.tool_name.clone(),
            arguments: serde_json::to_string(&call.arguments).unwrap_or_default(),
        }
    }

    /// The placeholder `NodeId` stamped on every `NodeProgress` record this
    /// service emits (28-06). `PaladinExecutionService` sits below the
    /// superstep engine and has no real node context of its own -- the
    /// same limitation `FallbackLlmAdapter::record_hop` documents for
    /// `FallbackHop`'s `node_id: None` -- except `NodeProgress::node_id`
    /// is NOT `Option<NodeId>` (D-04's shape), so a fixed, documented
    /// placeholder is used instead of a value this service cannot know.
    ///
    /// # False-precision risk (WR-03, 28-REVIEW) -- read before adding a
    /// `NodeProgress` consumer
    ///
    /// This is not merely "there is no node" (a harmless absence): **every**
    /// `NodeProgress` record this service EVER emits, for EVERY Paladin node
    /// in EVERY run, carries this SAME literal `NodeId`. One
    /// `PaladinExecutionService` singleton is shared by every concurrent
    /// Paladin node in a Phalanx/parallel dispatch across the whole process
    /// (`PaladinPort` is a single `Arc<dyn PaladinPort>` per `WarEngine` --
    /// see this trait's own module docs), so two DIFFERENT nodes streaming
    /// or calling tools concurrently in the SAME run produce `NodeProgress`
    /// records that are byte-identical on `node_id`. A future consumer
    /// naively grouping or attributing `NodeProgress` records BY `node_id`
    /// will silently merge unrelated nodes' activity rather than erroring or
    /// warning -- there is no signal anywhere that this field is a
    /// placeholder rather than a real identity. As of this writing, no
    /// consumer reads it (`OtelTraceSink::on_event` explicitly no-ops
    /// `NodeProgress`; the SSE bus drops it via `map_trace_event`), so this
    /// is latent, not yet user-visible.
    ///
    /// The real fix -- threading the dispatching node's actual `NodeId`
    /// through `PaladinPort::execute_observed`/`execute_scoped` down to this
    /// service (e.g. via `ModelCallContext`, alongside `trace_emitter`) --
    /// was evaluated and deferred: it requires either a breaking change to
    /// the public `PaladinPort` trait signature (every implementor across
    /// `paladin-ports`, `paladin-battalion` and this crate) or a new
    /// cross-crate task-local mirroring `RUN_TRACE_EMITTER`, whose
    /// correctness would need separate verification against the engine's
    /// own per-node `tokio::spawn` concurrency (`crate::engine::superstep`'s
    /// per-vanguard-node dispatch), since a plain task-local does not
    /// propagate across a `tokio::spawn` boundary the way it does across a
    /// same-task `.await`. Neither is a same-plan-scope change; both are
    /// tracked as follow-up work, not silently absorbed here.
    fn placeholder_node_id() -> NodeId {
        NodeId::new("paladin-execution-service")
    }

    /// Emit `TraceEvent::NodeProgress { progress: NodeProgressKind::ToolCall
    /// { tool } }` (28-06, D-04) through whichever `TraceEmitter` is
    /// available: `cx.trace_emitter` first, then the ambient
    /// `current_trace_emitter()` a real run's worker dispatch supplies. A
    /// no-op with neither source available (X-03).
    fn emit_tool_call_progress(&self, cx: &ModelCallContext<'_>, tool: &str) {
        let Some(emitter) = cx.trace_emitter.clone().or_else(current_trace_emitter) else {
            return;
        };
        emitter.emit(TraceEvent::NodeProgress {
            node_id: Self::placeholder_node_id(),
            progress: NodeProgressKind::ToolCall {
                tool: tool.to_string(),
            },
        });
    }

    /// Emit `TraceEvent::NodeProgress { progress: NodeProgressKind::StreamChunk
    /// { bytes } }` (28-06, D-04, D-05) through `emitter` -- called from the
    /// streaming path's own forwarding loop with the chunk's serialized
    /// byte count, NEVER the text itself (D-05: no values on the trace by
    /// default).
    fn emit_stream_chunk_progress(emitter: &Arc<dyn TraceEmitter>, bytes: u64) {
        emitter.emit(TraceEvent::NodeProgress {
            node_id: Self::placeholder_node_id(),
            progress: NodeProgressKind::StreamChunk { bytes },
        });
    }
}

/// Implementation of `PaladinExecutorPort` for `PaladinExecutionService`
///
/// This enables `HandoffService` to delegate specialist execution back to
/// `PaladinExecutionService` without a circular compile-time dependency.
/// The `HandoffService` depends on `Arc<dyn PaladinExecutorPort>`, while
/// `PaladinExecutionService` provides the concrete implementation.
#[async_trait::async_trait]
impl PaladinExecutorPort for PaladinExecutionService {
    async fn execute(&self, paladin: &Paladin, input: &str) -> Result<PaladinResult, PaladinError> {
        // Delegate to the existing public execute method
        self.execute(paladin, input).await
    }

    /// Phase 40 D-16: the HTTP agent handlers hand their calling principal's
    /// ledger scope through this override, so agent-execute spend settles
    /// under the caller's tenant and API key id. Fully qualified so the
    /// inherent `execute_scoped` (heartbeat-taking) is what resolves here,
    /// never this trait method recursing into itself.
    async fn execute_scoped(
        &self,
        paladin: &Paladin,
        input: &str,
        scope: &RunScope,
    ) -> Result<PaladinResult, PaladinError> {
        // D-18: the allowance warnings an HTTP agent-route admission won, emitted once
        // before the loop starts (a no-op with no emitter and no warning).
        self.emit_scope_allowance_warnings(scope);
        PaladinExecutionService::execute_scoped(self, paladin, input, None, scope).await
    }
}

/// Streaming execution over [`LlmPort::generate_stream`].
///
/// This is a single-pass streaming path (LLM + prompt only — no tool loop, garrison, or
/// RAG): it composes the prompt the same way the buffered path does for the no-history
/// case, opens the provider stream, and forwards each delta as a [`PaladinStreamChunk`]
/// over an `mpsc` channel. A provider that does not support streaming surfaces an error
/// up front (before any chunk). Dropping the returned receiver (client disconnect or a
/// timeout) cancels the producer task on its next send.
///
/// # `ExecutionMiddleware` coverage (Doc 05 D-04)
///
/// This path runs `before_model` exactly once (there is one model call and
/// no tool loop) so a middleware can still observe/mutate the prompt
/// assembly before it renders. **`after_model` and `around_tool` are never
/// invoked here** — there is no discrete final response to hand
/// `after_model` (the provider streams deltas, not one `LlmResponse`) and
/// no tool-call loop for `around_tool` to wrap. Response-screening
/// middleware over a stream is a deferred idea.
#[async_trait::async_trait]
impl StreamingExecutorPort for PaladinExecutionService {
    async fn execute_stream(
        &self,
        paladin: &Paladin,
        input: &str,
    ) -> Result<PaladinStream, PaladinError> {
        self.execute_stream_inner(paladin, input, None, None, Vec::new())
            .await
    }

    /// Phase 40 D-16: the streamed counterpart of
    /// `PaladinExecutorPort::execute_scoped` -- the scope's `ledger_scope`
    /// is the only part of `scope` this single-pass path consumes (there is
    /// no Vault recall and no Platform run id on a stream).
    async fn execute_stream_scoped(
        &self,
        paladin: &Paladin,
        input: &str,
        scope: &RunScope,
    ) -> Result<PaladinStream, PaladinError> {
        // D-18: emitted once before the provider stream opens; the same warnings also ride
        // the final chunk's `ExecutionMetadata` (see `execute_stream_inner`).
        self.emit_scope_allowance_warnings(scope);
        self.execute_stream_inner(
            paladin,
            input,
            None,
            scope.ledger_scope.clone(),
            scope.allowance_warnings.clone(),
        )
        .await
    }
}

/// `execute_structured<T>` becomes real (Doc 05 RT-05, RT-FR-17…19, D-26,
/// D-27): `PaladinExecutionService` implements the object-safe,
/// JSON-schema-level half of structured output natively.
///
/// For **every** model call this drives -- the first attempt and every
/// repair re-prompt alike -- `execute_structured_call` sets both
/// mechanisms, belt and braces (D-27, D-28):
///
/// 1. `LlmRequest.response_format` is set to
///    [`ResponseFormat::JsonSchema`], so the four wired adapter paths
///    (plan 26-06: OpenAI, the compat engine, Gemini, DeepSeek) use the
///    provider's own native constrained-JSON mode; and
/// 2. [`render_instruction_block`] is appended to the prompt, so a
///    provider with no native mode at all (Anthropic) -- or one that
///    deliberately degrades the schema to a plain JSON-object request
///    (the compat engine, DeepSeek) -- is still constrained by the prompt
///    itself.
///
/// Correctness never depends on the provider's native mode: the prompt-level
/// instruction is the floor, the native `response_format` hint is the
/// (optional) improvement.
///
/// The bounded repair loop itself is **not** re-implemented here --
/// [`execute_json_schema`](StructuredExecutorPort::execute_json_schema)
/// supplies only the `execute_fn` closure
/// [`run_structured`]
/// (plan 26-12) drives; `execute_json_schema_observed` is left to the
/// trait's own defaulted body (the same D-19 pattern `PaladinPort::
/// execute_observed`/`execute_scoped` already use elsewhere in this
/// crate), since this service has no heartbeat plumbing to add for the
/// structured path.
///
/// `PaladinPort` gains nothing here (PRD 05 §2.4's explicit instruction,
/// X-10.4's stated reason `StructuredExecutorPort` exists at all) -- this
/// impl block is entirely additive to `PaladinExecutionService`'s own
/// inherent surface.
///
/// # This impl does not run `self.middleware` (WR-02, `26-REVIEW.md`)
///
/// `execute_structured_call` builds its own scratch
/// `ModelCallContext` and dispatches straight through
/// `execute_with_retry_and_temperature` -- never through
/// `run_before`/`run_after`/`run_around_tool` (`middleware::chain`). Any
/// `ExecutionMiddleware` installed via [`Self::with_middleware`]/
/// [`Self::with_middleware_chain`] (`Guardrail`, `VaultRecallMiddleware`,
/// `ToolCallLimit`, `TokenBudget`/`ModelCallLimit`, or a custom
/// implementor) is silently inert on this entire trait impl. This is
/// deliberate -- the bounded repair loop is not the multi-loop reasoning
/// loop the chain hooks into -- but a deployment relying on `Guardrail`/
/// `TokenBudget` for its safety policy gets NO protection on
/// `execute_json_schema()`/`execute_structured()`, with no error or
/// warning raised. See [`StructuredExecutorPort`]'s own rustdoc for the
/// full explanation.
#[async_trait::async_trait]
impl StructuredExecutorPort for PaladinExecutionService {
    async fn execute_json_schema(
        &self,
        paladin: &Paladin,
        input: &str,
        schema: &Value,
        opts: &StructuredOptions,
    ) -> Result<Structured<Value>, PaladinError> {
        let execution_id = uuid::Uuid::new_v4();
        let schema_owned = schema.clone();
        let response_format = ResponseFormat::JsonSchema {
            name: "structured_output".to_string(),
            schema: schema.clone(),
            strict: true,
        };
        let call_count = Arc::new(std::sync::atomic::AtomicU32::new(0));

        let execute_fn = move |current_input: String| {
            let schema = schema_owned.clone();
            let response_format = response_format.clone();
            let call_count = Arc::clone(&call_count);
            async move {
                let call_num = call_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                // D-27: belt and braces, on EVERY call -- regardless of
                // whether `current_input` (as built by `run_structured`,
                // either the first attempt's own instruction-block-appended
                // input or a later repair re-prompt) already carries schema
                // text in some form, this call's prompt is guaranteed to
                // contain `render_instruction_block`'s literal output too.
                let prompt = format!("{current_input}{}", render_instruction_block(&schema));
                self.execute_structured_call(
                    paladin,
                    &prompt,
                    execution_id,
                    call_num,
                    response_format,
                )
                .await
            }
        };

        run_structured(execute_fn, input, schema, opts).await
    }
}

impl PaladinExecutionService {
    /// One structured-output model call (RT-05, D-27): builds a scratch
    /// [`ModelCallContext`] carrying `response_format`, then dispatches
    /// through the SAME retry/circuit-breaker call site
    /// (`execute_with_retry_and_temperature`) every ordinary
    /// reasoning-loop iteration uses -- not a second call path.
    ///
    /// Deliberately does **not** run the full multi-loop `execute_internal`
    /// reasoning loop: a structured request is one deterministic model call
    /// per [`run_structured`](paladin_ports::output::structured_executor_port::run_structured)
    /// attempt, so `loop_count` on the returned [`PaladinResult`] is
    /// `call_num` -- the count of model calls made so far in this
    /// structured run, across every repair attempt -- not the Paladin's own
    /// `max_loops`.
    async fn execute_structured_call(
        &self,
        paladin: &Paladin,
        prompt: &str,
        execution_id: uuid::Uuid,
        call_num: u32,
        response_format: ResponseFormat,
    ) -> Result<PaladinResult, PaladinError> {
        let assembly = PromptAssembly::new(String::new(), "", "", Vec::new(), None);
        let mut cx = ModelCallContext::new(execution_id, paladin, assembly);
        cx.response_format = Some(response_format);
        cx.trace_emitter = self.trace_emitter.clone();

        let outcome = self
            .execute_with_retry_and_temperature(
                paladin,
                prompt,
                paladin.data.temperature,
                execution_id,
                call_num,
                &cx,
            )
            .await
            // G-50-5a (plan 50-29, closing A3-50-28): every structured call
            // -- the first and each repair, success or billed failure -- is
            // reported to the attempt scope here, because `run_structured`
            // returns only the LAST call's `PaladinResult` and the engine's
            // structured arm reads the scope for the whole attempt's spend.
            // The caller still sees the unchanged error.
            .map_err(|failure| {
                for bill in &failure.bills {
                    record_incurred_spend(&bill.usage, bill.cost.as_ref());
                }
                failure.error
            })?;
        // G-50-5a remainder (a), plan 50-30: a structured call whose chain
        // hopped past a billed refusal was billed for that hop too. WR-03
        // (plan 50-32): the collector already counted it into the attempt
        // scope at its hop (the engine's structured arm reads the scope for
        // the whole spend), so it is not recorded again here.
        let response = outcome.response;
        record_incurred_spend(&response.usage, response.cost.as_ref());

        Ok(PaladinResult {
            output: response.content,
            usage: response.usage.clone(),
            cost: response.cost.clone(),
            loop_count: call_num,
            stop_reason: StopReason::Completed,
            ..Default::default()
        })
    }
}

impl PaladinExecutionService {
    /// Streaming execution that beats `heartbeat` once per forwarded chunk
    /// (Doc 04 FT-FR-09, D-19; plan 25-09).
    ///
    /// Identical to [`StreamingExecutorPort::execute_stream`] -- same prompt
    /// composition, same provider stream, same chunk forwarding -- with one
    /// addition: every chunk sent to the returned receiver first beats
    /// `heartbeat`, so a stream that emits a chunk every 100 ms keeps its
    /// node's `idle_timeout` timer reset while one that stalls past the idle
    /// window does not. The beat happens BEFORE the send, so a slow
    /// consumer never delays the progress report.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use paladin::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    /// # use paladin::application::services::paladin::paladin_builder::PaladinBuilder;
    /// # use paladin_core::platform::container::heartbeat::HeartbeatHandle;
    /// # use paladin_ports::output::llm_port::LlmPort;
    /// # use std::sync::Arc;
    /// # async fn example(llm_port: Arc<dyn LlmPort>, service: PaladinExecutionService) -> Result<(), Box<dyn std::error::Error>> {
    /// # let paladin = PaladinBuilder::new(llm_port).system_prompt("test").build().await?;
    /// let heartbeat = HeartbeatHandle::new();
    /// let mut stream = service.execute_stream_observed(&paladin, "Report", &heartbeat).await?;
    /// while let Some(chunk) = stream.recv().await {
    ///     let chunk = chunk?;
    ///     if chunk.is_final {
    ///         break;
    ///     }
    /// }
    /// assert!(heartbeat.beats() >= 1);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn execute_stream_observed(
        &self,
        paladin: &Paladin,
        input: &str,
        heartbeat: &HeartbeatHandle,
    ) -> Result<PaladinStream, PaladinError> {
        self.execute_stream_inner(paladin, input, Some(heartbeat.clone()), None, Vec::new())
            .await
    }

    /// The shared body of `execute_stream`, `execute_stream_observed` and
    /// `execute_stream_scoped`: `heartbeat` is `Some` only on the observed
    /// path and is beaten once per forwarded chunk; `ledger_scope` is `Some`
    /// only on the scoped path (Phase 40 D-16) and names the tenant and API
    /// key id the priced terminal chunk settles under -- `None` settles
    /// under the unattributed sentinel (D-10). `allowance_warnings` (Phase 41
    /// D-18) are the warnings an HTTP agent-route admission won: every final
    /// chunk's `ExecutionMetadata` carries them, so the herald renders one
    /// allowance line; empty on every other path, which stays byte-identical
    /// to before plan 25-09.
    ///
    /// A billed terminal error (G-50-5a, plan 50-28: the provider stream
    /// ended in an `EmptyCompletion` or `Refusal` its vendor billed, priced
    /// by `PricingLlmAdapter`) is settled like a priced terminal chunk --
    /// once, under `(execution id, 1, 1)`, naming `model_used` -- before the
    /// converted error is sent; chunks already forwarded are unchanged.
    ///
    /// The attempt spend scope (G-50-5a, plan 50-29) active on the calling
    /// task is captured before the spawn and re-installed inside the
    /// forwarding task, exactly like the trace emitter, so the terminal
    /// chunk's usage and cost and a billed terminal error's bill are both
    /// reported to the attempt that opened the stream.
    ///
    /// A fallback chain that hopped past billed refusals before its first
    /// chunk (G-50-5a remainder (a), plan 50-30) records those bills into a
    /// [`HOPPED_BILLS`] collector installed around the `generate_stream` call
    /// and re-installed in the forwarding task. The chain counts each bill
    /// into the attempt scope at its hop (WR-03, plan 50-32), so an attempt
    /// cut off while the stream is still opening has already been charged for
    /// it. Every exit -- the terminal chunk, a terminal error, an early
    /// `generate_stream` error, a stream that ends without a final marker, a
    /// dropped receiver -- takes them with [`HoppedBills::count_and_take`]
    /// (which counts only a bill not yet counted) and settles them in the
    /// call's one row with a per-model breakdown; the terminal chunk's usage
    /// and cost fold them in.
    async fn execute_stream_inner(
        &self,
        paladin: &Paladin,
        input: &str,
        heartbeat: Option<HeartbeatHandle>,
        ledger_scope: Option<LedgerScope>,
        allowance_warnings: Vec<AllowanceWarning>,
    ) -> Result<PaladinStream, PaladinError> {
        // --- D-04: before_model fires exactly once on this path (no loop,
        // no tool dispatch); after_model/around_tool are never invoked
        // here (see the `execute_stream` rustdoc). An assembly built from
        // exactly the no-history inputs renders byte-identically to the
        // old hardcoded `format!("{}\n\nUser: {}\n", ..)` (D-02).
        let run_id = uuid::Uuid::new_v4();
        // D-12: captured before the provider stream opens (and, for the
        // no-model-call `Finish` branch below, before any model call is even
        // attempted) so the streamed-completion producer has a real start
        // time and model name on every exit path.
        let started_at = chrono::Utc::now();
        let model_used = paladin.data.model.clone();
        let assembly =
            PromptAssembly::new(paladin.data.system_prompt.clone(), input, "", vec![], None);
        let mut middleware_cx = ModelCallContext::new(run_id, paladin, assembly);
        middleware_cx.trace_emitter = self.trace_emitter.clone();
        let before_outcome = run_before(&self.middleware, &mut middleware_cx).await?;

        let prompt = match before_outcome {
            BeforeOutcome::Continue { .. } => middleware_cx.assembly.render(),
            BeforeOutcome::Finish { result, .. } => {
                // No model call at all: emit the finished output as the sole,
                // final chunk, still carrying a produced ExecutionMetadata
                // (D-12) -- no usage, no cost, but a real execution record.
                let execution = Self::stream_execution_metadata(
                    run_id,
                    started_at,
                    &model_used,
                    None,
                    None,
                    &allowance_warnings,
                );
                let metadata = execution.map(|exec| ChunkMetadata::new().with_execution(exec));
                let (tx, rx) = mpsc::channel::<Result<PaladinStreamChunk, PaladinError>>(1);
                let _ = tx
                    .send(Ok(PaladinStreamChunk {
                        text: result.output,
                        is_final: true,
                        metadata,
                    }))
                    .await;
                return Ok(rx);
            }
        };

        let prompt_data = PromptData {
            prompt_type: PromptType::User(UserPrompt {
                query: prompt,
                context: None,
            }),
            content_attachments: vec![],
            parameters: PromptParameters {
                max_tokens: None,
                temperature: Some(paladin.data.temperature),
                top_p: None,
                frequency_penalty: None,
                presence_penalty: None,
                stop_sequences: if paladin.data.stop_words.is_empty() {
                    None
                } else {
                    Some(paladin.data.stop_words.clone())
                },
            },
            context: None,
            expected_output: None,
            tags: None,
            category: None,
            author: None,
            metadata: BTreeMap::new(),
        };

        let mut request = LlmRequest::new(
            model_used.clone(),
            PromptItem {
                entity: Entity::new(prompt_data, Some("stream".to_string())),
            },
        )
        .with_stream(true);
        // D-00e: the agent's effort and fallback ride on the streamed request too, only when set.
        if let Some(effort) = paladin.data.reasoning_effort {
            request = request.with_reasoning(effort);
        }
        if let Some(fallback) = paladin.data.reasoning_fallback {
            request = request.with_reasoning_fallback(fallback);
        }

        // D-12: `Uuid` is `Copy`; cloned into the spawned task explicitly
        // (rather than relying on the implicit `Copy` move) so the intent
        // reads at the call site -- every final chunk's `ExecutionMetadata`
        // is stamped with the SAME execution id as this call's `run_id`.
        let execution_id = run_id;

        // D-07/D-08 (39-05): the streamed path carries no Platform run id
        // (a stream is never worker-dispatched), so only `EveryCall` mode
        // ever settles a stream, always under this execution's own id --
        // resolved ONCE, before the stream opens (an early `generate_stream`
        // error settles too, plan 50-30) and before the spawn, since the
        // spawned task owns no `&self`. Phase 40 D-16: the scope it settles
        // under is the caller's `ledger_scope` (`execute_stream_scoped`, from
        // the HTTP agent handler's principal), or the unattributed sentinel
        // when the caller passed none (D-10).
        let stream_settlement: Option<StreamSettlement> = self
            .treasury_ledger
            .as_ref()
            .filter(|(_, mode)| *mode == AgentLoopSettlement::EveryCall)
            .and_then(|(ledger, _)| {
                RunId::parse(execution_id.to_string())
                    .inspect_err(|e| {
                        error!("execution id {execution_id} did not parse as a RunId: {e}");
                    })
                    .ok()
                    .map(|run_id| {
                        (
                            ledger.clone(),
                            ledger_scope.unwrap_or_else(LedgerScope::unattributed),
                            run_id,
                        )
                    })
            });

        // G-50-5a remainder (a), plan 50-30: one fresh collector around the
        // streamed call, so a `FallbackLlmAdapter` that hops past a billed
        // refusal before its first chunk hands that bill to THIS call
        // (`PricingLlmAdapter` prices it in place). The handle is moved into
        // the chunk task below and re-installed there. WR-03 (plan 50-32): a
        // hop bill is counted into the attempt scope at its hop, while the
        // stream is still opening; every exit of the call takes the entries
        // with `count_and_take` (counting only any not yet counted) and
        // settles them with the call's own part.
        let stream_hopped = HoppedBills::new();

        // Open the provider stream eagerly so an unsupported provider errors here
        // (before the caller starts an SSE response).
        let opened = HOPPED_BILLS
            .scope(
                stream_hopped.clone(),
                self.llm_port.generate_stream(request),
            )
            .await;
        let provider_stream = match opened {
            Ok(provider_stream) => provider_stream,
            Err(e) => {
                // Plan 50-30: a chain that hopped past billed refusals and then
                // ran out (`AllProvidersFailed`, carrying the last hop's own
                // bill) fails here, before any chunk. Every bill is still
                // recorded to the attempt scope and settled once.
                let own = e.billed_usage();
                if let Some(bill) = own {
                    record_incurred_spend(&bill.usage, bill.cost.as_ref());
                }
                settle_streamed_call(
                    stream_settlement.as_ref(),
                    &model_used,
                    &stream_hopped.count_and_take(),
                    own.and_then(|bill| priced_bill_part(bill, &model_used)),
                )
                .await;
                return Err(to_paladin_error(&e));
            }
        };

        let (tx, rx) = mpsc::channel::<Result<PaladinStreamChunk, PaladinError>>(64);

        // 28-06, D-04, D-05: resolved ONCE, before the chunk-forwarding
        // task is spawned -- `tokio::spawn` starts a genuinely new task
        // that does NOT inherit the current task's `RUN_TRACE_EMITTER`
        // scope (task-locals are per-task, never propagated across a
        // spawn boundary), so the ambient handle must be captured HERE,
        // on the calling task, and moved in explicitly.
        let stream_trace_emitter = middleware_cx
            .trace_emitter
            .clone()
            .or_else(current_trace_emitter);
        // G-50-5a (plan 50-29): the attempt spend scope is a task-local too,
        // so it is captured HERE on the calling task, by the same rule, and
        // re-installed inside the spawned task below. A missing scope (no
        // engine attempt around this call) stays missing: nothing is recorded.
        let stream_spend_scope = ATTEMPT_SPEND.try_with(Clone::clone).ok();

        // D-17: captured before the spawn (the spawned task never touches
        // `self`) purely to name the provider in the no-usage warning below
        // -- never any request/response content.
        let provider_name = self.llm_port.get_provider_name();

        // Plan 50-30: the collector handle the chunk task takes the entries
        // from at every exit; a second clone is re-installed as the task's
        // `HOPPED_BILLS` (a task-local never crosses a `tokio::spawn`).
        let hopped = stream_hopped.clone();
        let forward_chunks = async move {
            use futures::StreamExt;
            let mut stream = Box::into_pin(provider_stream);
            while let Some(item) = stream.next().await {
                match item {
                    Ok(resp) => {
                        let is_final = resp.finish_reason.is_some();
                        // D-05: byte count only, never the delta text
                        // itself, on the trace.
                        if let Some(emitter) = &stream_trace_emitter {
                            Self::emit_stream_chunk_progress(emitter, resp.delta.len() as u64);
                        }
                        // D-18: the terminal chunk's usage rides on
                        // `ChunkMetadata.usage`; every non-final chunk
                        // leaves it `None`. D-17: when the terminal chunk
                        // reports no usage, this never calls
                        // `self.token_counter()` (or any other estimator)
                        // to fill the gap -- an estimate must never be
                        // reported in the same field as a provider-billed
                        // figure. Deferring an opt-in estimate is the
                        // recorded decision (Milestone 14); do not "fix"
                        // this by wiring the counter in.
                        let metadata = if is_final {
                            let usage = resp.usage.clone();
                            if usage.is_none() {
                                warn!(
                                    "streamed call to provider \"{provider_name}\" ended \
                                     without a reported usage; recording a default usage \
                                     rather than a TokenCounterPort estimate (D-17)"
                                );
                            }
                            // D-09/D-10: the pricing decorator (if any)
                            // stamped `cost` on this SAME terminal
                            // `StreamingResponse` -- never fabricated here.
                            let cost = resp.cost.clone();
                            // G-50-5a (plan 50-29): the terminal chunk is the
                            // stream's one billed call -- reported to the
                            // re-installed attempt scope when the provider
                            // reported a usage (a usage-less chunk is nothing
                            // billable to record, D-17).
                            if let Some(usage) = usage.as_ref() {
                                record_incurred_spend(usage, cost.as_ref());
                            }
                            // D-07/D-08 (39-05): settle this streamed call's
                            // priced terminal chunk under (execution id, 1,
                            // 1), naming `model_used` -- the only model
                            // identity a stream carries -- before the chunk
                            // is sent. Plan 50-30: the bills of the hops the
                            // chain moved past settle in the same row.
                            let hop_bills = hopped.count_and_take();
                            settle_streamed_call(
                                stream_settlement.as_ref(),
                                &model_used,
                                &hop_bills,
                                cost.as_ref().map(|cost| (model_used.as_str(), cost)),
                            )
                            .await;
                            // Plan 50-30: the run's reported figures fold the
                            // hop bills in, as the buffered loop's do -- the
                            // cost by the `CostTally` rule (any unpriced part
                            // makes it unknown), the usage only when the
                            // provider reported one for the served call (a
                            // usage-less terminal chunk stays usage-less,
                            // D-17; its hop bills still settled above).
                            let (usage, cost) = if hop_bills.is_empty() {
                                (usage, cost)
                            } else {
                                let mut tally = CostTally::new();
                                tally.record_call(cost.as_ref());
                                let usage = usage.map(|mut served| {
                                    for bill in &hop_bills {
                                        served += bill.usage.clone();
                                    }
                                    served
                                });
                                for bill in &hop_bills {
                                    tally.record_call(bill.cost.as_ref());
                                }
                                (usage, tally.total())
                            };
                            let mut chunk_metadata = ChunkMetadata::new();
                            if let Some(usage) = usage.clone() {
                                chunk_metadata = chunk_metadata.with_usage(usage);
                            }
                            if let Some(cost) = cost.clone() {
                                chunk_metadata = chunk_metadata.with_cost(cost);
                            }
                            // ADR-0061 (h), owner reading R-1 (option-b): the terminal
                            // chunk's `paladin.*` visibility keys, merged by the same rule
                            // as a buffered run. A stream chunk has no dedicated
                            // `served_by` field, so that key is carried here too -- no
                            // `paladin.*` key is dropped between the provider's terminal
                            // chunk and the caller.
                            let mut run_metadata: BTreeMap<String, String> = BTreeMap::new();
                            Self::merge_run_metadata(&mut run_metadata, &resp.metadata);
                            if let Some(provider) = resp.metadata.get(SERVED_BY_METADATA_KEY) {
                                run_metadata
                                    .insert(SERVED_BY_METADATA_KEY.to_string(), provider.clone());
                            }
                            chunk_metadata = chunk_metadata.with_run_metadata(run_metadata);
                            // D-12: the streamed-completion producer -- built
                            // on every terminal chunk, usage or no usage,
                            // priced or not.
                            let execution = Self::stream_execution_metadata(
                                execution_id,
                                started_at,
                                &model_used,
                                usage.as_ref(),
                                cost.as_ref(),
                                &allowance_warnings,
                            );
                            if let Some(execution) = execution {
                                chunk_metadata = chunk_metadata.with_execution(execution);
                            }
                            Some(chunk_metadata)
                        } else {
                            None
                        };
                        let chunk = PaladinStreamChunk {
                            text: resp.delta,
                            is_final,
                            metadata,
                        };
                        // --- FT-FR-09, D-19: a chunk arrived -- progress.
                        // Beaten BEFORE the send so a slow consumer never
                        // delays the report.
                        if let Some(heartbeat) = &heartbeat {
                            heartbeat.beat();
                        }
                        // A send error means the receiver was dropped — stop producing.
                        // Plan 50-30: a hop bill is never left unsettled (a no-op
                        // after the terminal chunk, which already took them).
                        if tx.send(Ok(chunk)).await.is_err() {
                            settle_streamed_call(
                                stream_settlement.as_ref(),
                                &model_used,
                                &hopped.count_and_take(),
                                None,
                            )
                            .await;
                            return;
                        }
                        if is_final {
                            return;
                        }
                    }
                    Err(e) => {
                        // G-50-5a (plan 50-28): a billed, priced terminal error
                        // (a stream that ended empty or refused) is settled
                        // exactly like a priced terminal chunk -- (execution
                        // id, 1, 1), naming the bill's own model (WR-02) -- once, before the
                        // converted error is sent. An unbilled or unpriced
                        // error settles nothing (D-00c). G-50-5a (plan
                        // 50-29): the bill is reported to the re-installed
                        // attempt scope first.
                        if let Some(bill) = e.billed_usage() {
                            record_incurred_spend(&bill.usage, bill.cost.as_ref());
                        }
                        // Plan 50-30: with the bills of any hops moved past.
                        settle_streamed_call(
                            stream_settlement.as_ref(),
                            &model_used,
                            &hopped.count_and_take(),
                            e.billed_usage()
                                .and_then(|bill| priced_bill_part(bill, &model_used)),
                        )
                        .await;
                        let _ = tx.send(Err(to_paladin_error(&e))).await;
                        return;
                    }
                }
            }
            // Provider stream ended without an explicit final marker — emit
            // one, still carrying a produced ExecutionMetadata (D-12) with
            // no usage and no cost (the stream never reported a terminal
            // chunk to read either from). Plan 50-30: the bills of any hops
            // moved past still settle.
            settle_streamed_call(
                stream_settlement.as_ref(),
                &model_used,
                &hopped.count_and_take(),
                None,
            )
            .await;
            let execution = Self::stream_execution_metadata(
                execution_id,
                started_at,
                &model_used,
                None,
                None,
                &allowance_warnings,
            );
            let metadata = execution.map(|exec| ChunkMetadata::new().with_execution(exec));
            let _ = tx
                .send(Ok(PaladinStreamChunk {
                    text: String::new(),
                    is_final: true,
                    metadata,
                }))
                .await;
        };
        tokio::spawn(async move {
            let forward_chunks = HOPPED_BILLS.scope(stream_hopped, forward_chunks);
            match stream_spend_scope {
                Some(scope) => ATTEMPT_SPEND.scope(scope, forward_chunks).await,
                None => forward_chunks.await,
            }
        });

        Ok(rx)
    }

    /// Emit each of `scope`'s allowance warnings once as a
    /// [`TraceEvent::AllowanceWarning`] through whichever [`TraceEmitter`] is available
    /// (D-18, RESEARCH Pattern 7): this service's own, else the ambient
    /// `current_trace_emitter()` -- the `MiddlewareEvent` precedent. A no-op with no warning or
    /// no emitter; never fails or delays the call.
    fn emit_scope_allowance_warnings(&self, scope: &RunScope) {
        if scope.allowance_warnings.is_empty() {
            return;
        }
        let Some(emitter) = self.trace_emitter.clone().or_else(current_trace_emitter) else {
            return;
        };
        for warning in &scope.allowance_warnings {
            emitter.emit(TraceEvent::from(warning.clone()));
        }
    }

    /// Build the streamed agent loop's `ExecutionMetadata` (D-12) for one final chunk:
    /// `execution_id`/`started_at`/`model_used` identify the run, `usage` becomes
    /// `token_usage` (falling back to `TokenUsage::default()` when the provider reported none),
    /// and `cost` is attached through `ExecutionMetadataBuilder::cost` only when `Some` -- never
    /// a fabricated zero (D-00c). `end_time` is stamped `now` and `calculate_duration()` is
    /// called before returning. A builder error (missing required field) is logged once at
    /// `warn!` and yields `None` rather than panicking.
    fn stream_execution_metadata(
        execution_id: uuid::Uuid,
        started_at: chrono::DateTime<chrono::Utc>,
        model_used: &str,
        usage: Option<&paladin_core::platform::container::token_usage::TokenUsage>,
        cost: Option<&paladin_core::platform::container::cost::Cost>,
        allowance_warnings: &[AllowanceWarning],
    ) -> Option<ExecutionMetadata> {
        let mut builder = ExecutionMetadata::builder()
            .execution_id(execution_id)
            .start_time(started_at)
            .end_time(chrono::Utc::now())
            .model_used(model_used.to_string())
            .token_usage(usage.cloned().unwrap_or_default());
        if let Some(cost) = cost {
            builder = builder.cost(cost);
        }
        match builder.build() {
            Ok(mut metadata) => {
                metadata.calculate_duration();
                // D-18: the won allowance warnings, rendered by every herald through
                // `ExecutionMetadata::allowance_warning_display` (no-op when empty).
                metadata.with_allowance_warnings(allowance_warnings);
                Some(metadata)
            }
            Err(e) => {
                warn!("failed to build streamed ExecutionMetadata: {e}");
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::services::sanctum::MemoryExtractionStrategy;
    use crate::core::base::entity::Entity;
    #[cfg(feature = "vision")]
    use crate::core::platform::container::vision::{ImageDetail, VisionContent};
    use crate::core::platform::container::{
        paladin::PaladinData,
        sanctum::{Memory, MemoryType, SanctumEntry},
    };
    use async_trait::async_trait;
    use paladin_ports::output::llm_port::{
        LlmError, LlmPort, LlmRequest, LlmResponse, ProviderCapabilities, StreamingResponse,
    };
    use paladin_ports::output::sanctum_port::SanctumSearchResult;
    use uuid::Uuid;

    // Mock LlmPort for testing
    struct MockLlmPort;

    #[async_trait]
    impl LlmPort for MockLlmPort {
        async fn generate(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
            unimplemented!()
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            unimplemented!()
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![])
        }

        fn get_provider_name(&self) -> &'static str {
            "Mock"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    fn create_test_paladin() -> Paladin {
        let data = PaladinData {
            system_prompt: "You are a helpful assistant".to_string(),
            ..Default::default()
        };

        Entity::new(data, Some("TestPaladin".to_string()))
    }

    // --- Plan 26-13, D-21: RunScope / execute_scoped / with_vault --------

    fn test_circuit_breaker() -> Arc<CircuitBreaker> {
        Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)))
    }

    /// An `LlmPort` that counts `generate` calls and always answers a
    /// plain, non-tool-calling completion.
    #[derive(Default)]
    struct CountingLlmPort {
        calls: std::sync::atomic::AtomicUsize,
    }

    impl CountingLlmPort {
        fn call_count(&self) -> usize {
            self.calls.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    #[async_trait]
    impl LlmPort for CountingLlmPort {
        async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(LlmResponse {
                id: Uuid::new_v4(),
                request_id: request.id,
                model: request.model,
                content: "the answer".to_string(),
                finish_reason: paladin_ports::output::llm_port::FinishReason::Stop,
                usage: crate::core::platform::container::token_usage::TokenUsage::new(1, 1),
                cost: None,
                created_at: chrono::Utc::now(),
                metadata: HashMap::new(),
                function_call: None,
                reasoning: None,
            })
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            unimplemented!("not exercised")
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![])
        }

        fn get_provider_name(&self) -> &'static str {
            "Counting"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    /// An `LlmPort` that answers a plain completion on every call, stamping the scripted
    /// metadata for that call (the last script entry repeats). Drives the Phase 50 run-metadata
    /// merge (ADR-0061 (h), owner reading R-1).
    struct ScriptedMetadataLlmPort {
        script: Vec<HashMap<String, String>>,
        calls: std::sync::atomic::AtomicUsize,
    }

    impl ScriptedMetadataLlmPort {
        fn new(script: Vec<Vec<(&str, &str)>>) -> Self {
            Self {
                script: script
                    .into_iter()
                    .map(|call| {
                        call.into_iter()
                            .map(|(k, v)| (k.to_string(), v.to_string()))
                            .collect()
                    })
                    .collect(),
                calls: std::sync::atomic::AtomicUsize::new(0),
            }
        }
    }

    #[async_trait]
    impl LlmPort for ScriptedMetadataLlmPort {
        async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
            let n = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let metadata = self
                .script
                .get(n)
                .or_else(|| self.script.last())
                .cloned()
                .unwrap_or_default();
            Ok(LlmResponse {
                id: Uuid::new_v4(),
                request_id: request.id,
                model: request.model,
                content: "the answer".to_string(),
                finish_reason: paladin_ports::output::llm_port::FinishReason::Stop,
                usage: crate::core::platform::container::token_usage::TokenUsage::new(1, 1),
                cost: None,
                created_at: chrono::Utc::now(),
                metadata,
                function_call: None,
                reasoning: None,
            })
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            // One content chunk, then a terminal chunk stamped with the script's last entry.
            let mut terminal =
                StreamingResponse::terminal(paladin_ports::output::llm_port::FinishReason::Stop);
            for (key, value) in self.script.last().cloned().unwrap_or_default() {
                terminal = terminal.with_metadata(key, value);
            }
            let items: Vec<Result<StreamingResponse, LlmError>> =
                vec![Ok(StreamingResponse::delta("streamed")), Ok(terminal)];
            Ok(Box::new(futures::stream::iter(items)))
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![])
        }

        fn get_provider_name(&self) -> &'static str {
            "ScriptedMetadata"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    /// Phase 50, owner reading R-1 (option-b): every model call's `paladin.*` keys reach
    /// `PaladinResult.run_metadata`. Two calls stamp `params_omitted` (`temperature`, then
    /// `temperature,stop`), one stamps `unprofiled_model`, the last stamps `served_model` ->
    /// the union / last-value rule of ADR-0061 (h). `paladin.served_by` keeps its own field and
    /// is not duplicated; a non-`paladin.` key is ignored (T-50-18-01).
    #[tokio::test]
    async fn run_metadata_collects_the_paladin_keys_of_every_call() {
        use crate::core::platform::container::paladin::MaxLoops;
        let llm = Arc::new(ScriptedMetadataLlmPort::new(vec![
            vec![
                ("paladin.params_omitted", "temperature"),
                ("paladin.served_model", "m1"),
            ],
            vec![
                ("paladin.params_omitted", "temperature,stop"),
                ("paladin.unprofiled_model", "m1"),
                ("paladin.served_by", "p1"),
                ("x-request-id", "not-a-paladin-key"),
            ],
            vec![("paladin.served_model", "m2")],
        ]));
        let service = PaladinExecutionService::new(llm, test_circuit_breaker(), None, None);
        let mut paladin = create_test_paladin();
        paladin.data.max_loops = MaxLoops::Fixed(3);

        let result = service.execute(&paladin, "hello").await.expect("run");

        assert_eq!(result.loop_count, 3);
        let expected: std::collections::BTreeMap<String, String> = [
            ("paladin.params_omitted", "temperature,stop"),
            ("paladin.unprofiled_model", "m1"),
            ("paladin.served_model", "m2"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        assert_eq!(result.run_metadata, expected);
        assert!(!result.run_metadata.contains_key("paladin.served_by"));
        assert_eq!(result.served_by.as_deref(), Some("p1"));
    }

    /// Phase 50, owner reading R-1 (option-b), streaming half: the terminal chunk's `paladin.*`
    /// keys reach the final `PaladinStreamChunk`'s `ChunkMetadata.run_metadata` by the same
    /// merge rule (a stream chunk has no `served_by` field, so that key is carried too); a
    /// content chunk carries none and a non-`paladin.` key is never copied.
    #[tokio::test]
    async fn streamed_run_merges_the_terminal_chunk_keys_into_run_metadata() {
        let llm = Arc::new(ScriptedMetadataLlmPort::new(vec![vec![
            ("paladin.params_omitted", "temperature, stop,temperature"),
            ("paladin.served_by", "p1"),
            ("paladin.served_model", "m2"),
            ("x-request-id", "not-a-paladin-key"),
        ]]));
        let service = PaladinExecutionService::new(llm, test_circuit_breaker(), None, None);

        let mut stream = service
            .execute_stream(&create_test_paladin(), "hello")
            .await
            .expect("stream opens");
        let mut chunks = Vec::new();
        while let Some(item) = stream.recv().await {
            chunks.push(item.expect("every scripted chunk is Ok"));
        }

        let last = chunks.last().expect("a final chunk");
        assert!(last.is_final);
        let run_metadata = &last.metadata.as_ref().expect("final metadata").run_metadata;
        let expected: std::collections::BTreeMap<String, String> = [
            ("paladin.params_omitted", "temperature,stop"),
            ("paladin.served_by", "p1"),
            ("paladin.served_model", "m2"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        assert_eq!(run_metadata, &expected);
        for content in chunks.iter().filter(|c| !c.is_final) {
            assert!(content.metadata.is_none(), "content chunk: {content:?}");
        }
    }

    /// A streamed call that adjusted nothing leaves `run_metadata` empty on its final chunk.
    #[tokio::test]
    async fn streamed_run_without_stamped_keys_has_empty_run_metadata() {
        let llm = Arc::new(ScriptedMetadataLlmPort::new(vec![vec![]]));
        let service = PaladinExecutionService::new(llm, test_circuit_breaker(), None, None);

        let mut stream = service
            .execute_stream(&create_test_paladin(), "hello")
            .await
            .expect("stream opens");
        let mut last = None;
        while let Some(item) = stream.recv().await {
            last = Some(item.expect("every scripted chunk is Ok"));
        }

        let last = last.expect("a final chunk");
        assert!(
            last.metadata
                .expect("final metadata")
                .run_metadata
                .is_empty()
        );
    }

    /// A run whose calls stamped nothing has an empty `run_metadata`, and the serialised result
    /// carries no `run_metadata` key (byte-identical to before the field existed).
    #[tokio::test]
    async fn run_metadata_is_empty_when_no_call_stamped_anything() {
        let llm = Arc::new(CountingLlmPort::default());
        let service = PaladinExecutionService::new(llm, test_circuit_breaker(), None, None);

        let result = service
            .execute(&create_test_paladin(), "hello")
            .await
            .expect("run");

        assert!(result.run_metadata.is_empty());
        let json = serde_json::to_string(&result).unwrap();
        assert!(!json.contains("run_metadata"), "{json}");
    }

    /// The merge helper, unit-level: union keeps first-seen order without duplicates, a
    /// blank item is dropped, other `paladin.*` keys take the last value, `served_by` and
    /// foreign keys are ignored.
    #[test]
    fn merge_run_metadata_follows_the_adr_0061_rule() {
        use std::collections::BTreeMap;
        let call = |pairs: &[(&str, &str)]| -> HashMap<String, String> {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        };
        let mut merged = BTreeMap::new();
        PaladinExecutionService::merge_run_metadata(
            &mut merged,
            &call(&[("paladin.params_omitted", "top_p,temperature")]),
        );
        PaladinExecutionService::merge_run_metadata(
            &mut merged,
            &call(&[
                ("paladin.params_omitted", "temperature, stop,,top_p"),
                ("paladin.response_format_adjusted", "json_object"),
                ("paladin.served_by", "p"),
                ("other", "x"),
            ]),
        );
        PaladinExecutionService::merge_run_metadata(
            &mut merged,
            &call(&[("paladin.response_format_adjusted", "omitted")]),
        );
        PaladinExecutionService::merge_run_metadata(
            &mut merged,
            &call(&[("paladin.params_omitted", "")]),
        );

        assert_eq!(
            merged.get("paladin.params_omitted").map(String::as_str),
            Some("top_p,temperature,stop")
        );
        assert_eq!(
            merged
                .get("paladin.response_format_adjusted")
                .map(String::as_str),
            Some("omitted")
        );
        assert_eq!(merged.len(), 2, "{merged:?}");

        // An entry whose only value is blank leaves no key behind.
        let mut blank = BTreeMap::new();
        PaladinExecutionService::merge_run_metadata(
            &mut blank,
            &call(&[("paladin.unprofiled_model", "")]),
        );
        assert!(blank.is_empty(), "{blank:?}");
    }

    /// Test 2: a run through `execute` produces a `PaladinResult` equal to
    /// the same run through `execute_scoped(.., &RunScope::default())`, and
    /// both make the same number of port calls.
    #[tokio::test]
    async fn execute_is_execute_scoped_with_default_scope() {
        let llm = Arc::new(CountingLlmPort::default());
        let service = PaladinExecutionService::new(llm.clone(), test_circuit_breaker(), None, None);
        let paladin = create_test_paladin();

        let direct = service
            .execute(&paladin, "hello")
            .await
            .expect("execute succeeds");
        let calls_after_direct = llm.call_count();

        let scoped = service
            .execute_scoped(&paladin, "hello", None, &RunScope::default())
            .await
            .expect("execute_scoped succeeds");
        let calls_after_scoped = llm.call_count() - calls_after_direct;

        assert_eq!(scoped.output, direct.output);
        assert_eq!(scoped.loop_count, direct.loop_count);
        assert_eq!(scoped.stop_reason, direct.stop_reason);
        assert_eq!(
            calls_after_scoped, calls_after_direct,
            "execute and execute_scoped(default) must make the same number of port calls"
        );
    }

    /// Test 3: with `with_vault(vault, None)` and a scope carrying
    /// `["user","alice"]`, the run's confined vault has that grant.
    #[tokio::test]
    async fn scope_namespace_becomes_the_run_grant() {
        let vault: Arc<dyn VaultPort> = Arc::new(paladin_memory::vault::InMemoryVault::new());
        let service = PaladinExecutionService::new(
            Arc::new(CountingLlmPort::default()),
            test_circuit_breaker(),
            None,
            None,
        )
        .with_vault(vault, None);

        let alice = Namespace::parse("user/alice").unwrap();
        let scope = RunScope::default().with_vault_namespace(alice.clone());

        let confined = service
            .confined_vault(&scope)
            .expect("a scope namespace must produce a grant");
        assert_eq!(confined.granted(), &alice);
    }

    /// Test 4: with `with_vault(vault, Some(["team"]))` and
    /// `RunScope::default()`, the run's grant is `["team"]`.
    #[tokio::test]
    async fn service_default_namespace_applies_when_the_scope_has_none() {
        let vault: Arc<dyn VaultPort> = Arc::new(paladin_memory::vault::InMemoryVault::new());
        let team = Namespace::parse("team").unwrap();
        let service = PaladinExecutionService::new(
            Arc::new(CountingLlmPort::default()),
            test_circuit_breaker(),
            None,
            None,
        )
        .with_vault(vault, Some(team.clone()));

        let confined = service
            .confined_vault(&RunScope::default())
            .expect("the service default namespace must apply when the scope has none");
        assert_eq!(confined.granted(), &team);
    }

    /// A scope namespace takes precedence over the service's own default
    /// (D-21's resolution order: scope first, service default second).
    #[tokio::test]
    async fn scope_namespace_overrides_the_service_default() {
        let vault: Arc<dyn VaultPort> = Arc::new(paladin_memory::vault::InMemoryVault::new());
        let team = Namespace::parse("team").unwrap();
        let alice = Namespace::parse("user/alice").unwrap();
        let service = PaladinExecutionService::new(
            Arc::new(CountingLlmPort::default()),
            test_circuit_breaker(),
            None,
            None,
        )
        .with_vault(vault, Some(team));

        let scope = RunScope::default().with_vault_namespace(alice.clone());
        let confined = service
            .confined_vault(&scope)
            .expect("a scope namespace must produce a grant");
        assert_eq!(confined.granted(), &alice);
    }

    /// Test 5: with `with_vault(vault, None)` and `RunScope::default()`,
    /// the run has NO grant: `confined_vault` returns `None` -- never a
    /// handle silently granted the root namespace. This is the explicit
    /// denial: with no `ConfinedVault` constructed at all, no vault call
    /// can ever reach the store for this run.
    #[tokio::test]
    async fn no_grant_means_denied_not_root() {
        let vault: Arc<dyn VaultPort> = Arc::new(paladin_memory::vault::InMemoryVault::new());
        let service = PaladinExecutionService::new(
            Arc::new(CountingLlmPort::default()),
            test_circuit_breaker(),
            None,
            None,
        )
        .with_vault(vault, None);

        let confined = service.confined_vault(&RunScope::default());
        assert!(
            confined.is_none(),
            "a run with no grant must have NO ConfinedVault at all -- never one \
             silently granted the root namespace"
        );
    }

    /// A service with no Vault store confines nothing, regardless of what
    /// the scope carries.
    #[tokio::test]
    async fn no_vault_store_means_no_confined_vault_regardless_of_scope() {
        let service = PaladinExecutionService::new(
            Arc::new(CountingLlmPort::default()),
            test_circuit_breaker(),
            None,
            None,
        );
        let alice = Namespace::parse("user/alice").unwrap();
        let scope = RunScope::default().with_vault_namespace(alice);
        assert!(service.confined_vault(&scope).is_none());
    }

    // --- Plan 26-16, D-22: enable_vault_tools / effective_arsenal ---------

    /// Test 6 (service level): a run with no grant sees no vault tools at
    /// all, even with `enable_vault_tools()` called -- the flag has no
    /// effect for a run that resolves to no grant (D-21).
    #[tokio::test]
    async fn vault_tools_are_not_listed_without_a_grant() {
        let vault: Arc<dyn VaultPort> = Arc::new(paladin_memory::vault::InMemoryVault::new());
        let service = PaladinExecutionService::new(
            Arc::new(CountingLlmPort::default()),
            test_circuit_breaker(),
            None,
            None,
        )
        .with_vault(vault, None)
        .enable_vault_tools();

        let confined = service.confined_vault(&RunScope::default());
        assert!(
            confined.is_none(),
            "no service default and no scope namespace must resolve to no grant"
        );

        let effective = service.effective_arsenal(confined.as_ref());
        assert!(
            effective.is_none(),
            "with no grant, the vault tools must not be listed even though enable_vault_tools() was called"
        );
    }

    /// Test 7: without `enable_vault_tools()`, the tools are absent even
    /// when a vault and a grant are both configured.
    #[tokio::test]
    async fn vault_tools_are_opt_in() {
        let vault: Arc<dyn VaultPort> = Arc::new(paladin_memory::vault::InMemoryVault::new());
        let alice = Namespace::parse("user/alice").unwrap();
        let service = PaladinExecutionService::new(
            Arc::new(CountingLlmPort::default()),
            test_circuit_breaker(),
            None,
            None,
        )
        .with_vault(vault, Some(alice));
        // Deliberately NOT calling enable_vault_tools().

        let confined = service
            .confined_vault(&RunScope::default())
            .expect("the service default namespace must resolve to a grant");

        let effective = service.effective_arsenal(Some(&confined));
        assert!(
            effective.is_none(),
            "vault tools must be absent without enable_vault_tools(), even with a vault \
             and a grant both configured"
        );
    }

    /// Test 8: with an existing arsenal already configured, enabling vault
    /// tools produces a composite listing both sets, and the pre-existing
    /// tool still invokes correctly through the composite.
    #[tokio::test]
    async fn enable_vault_tools_composes_with_an_existing_arsenal() {
        use crate::application::services::arsenal::in_process_arsenal::InProcessArsenal;
        use crate::core::platform::container::arsenal::Armament;

        let vault: Arc<dyn VaultPort> = Arc::new(paladin_memory::vault::InMemoryVault::new());
        let alice = Namespace::parse("user/alice").unwrap();

        let existing: Arc<dyn ArsenalPort> = Arc::new(InProcessArsenal::new().with_tool(
            Armament {
                name: "web_search".to_string(),
                description: "Searches the web".to_string(),
                parameters: serde_json::json!({"type": "object"}),
                required_params: vec![],
            },
            |_args| async move { Ok(serde_json::json!({"results": []})) },
        ));

        let service = PaladinExecutionService::new(
            Arc::new(CountingLlmPort::default()),
            test_circuit_breaker(),
            None,
            Some(existing),
        )
        .with_vault(vault, Some(alice))
        .enable_vault_tools();

        let confined = service
            .confined_vault(&RunScope::default())
            .expect("the service default namespace must resolve to a grant");
        let effective = service
            .effective_arsenal(Some(&confined))
            .expect("vault tools enabled + a grant must produce a composite arsenal");

        let names: std::collections::HashSet<String> = effective
            .list_armaments()
            .await
            .into_iter()
            .map(|a| a.name)
            .collect();
        assert!(
            names.contains("web_search"),
            "the pre-existing tool must still be listed"
        );
        assert!(
            names.contains("vault_get"),
            "vault_get must be listed once enabled"
        );
        assert!(
            names.contains("vault_put"),
            "vault_put must be listed once enabled"
        );

        let result = effective
            .invoke(ArmamentCall::new("web_search", HashMap::new()))
            .await
            .expect("the pre-existing tool must still invoke correctly through the composite");
        assert_eq!(result.output, Some(serde_json::json!({"results": []})));
    }

    // --- Plan 26-15, D-16: effective_history (latest-summary-wins) -------

    fn history_entry(content: &str) -> GarrisonEntry {
        GarrisonEntry::new(ConversationRole::User, content.to_string())
    }

    /// Test 1: a recalled window containing raw entries, a summary, then
    /// more raw entries yields an effective history of [that summary] +
    /// [the raw entries newer than it]; the older raw entries are skipped,
    /// and nothing is deleted from the source `Vec` (this function is a
    /// pure transform, not a store mutation).
    #[test]
    fn effective_history_is_the_newest_summary_plus_newer_raw() {
        let history = vec![
            history_entry("older raw 1"),
            history_entry("older raw 2"),
            GarrisonEntry::summary("condensed older turns".to_string()),
            history_entry("newer raw 1"),
            history_entry("newer raw 2"),
        ];

        let effective = effective_history(history);

        let contents: Vec<&str> = effective.iter().map(|e| e.content.as_str()).collect();
        assert_eq!(
            contents,
            vec!["condensed older turns", "newer raw 1", "newer raw 2"]
        );
        assert!(effective[0].is_summary);
        assert!(!effective[1].is_summary);
        assert!(!effective[2].is_summary);
    }

    /// With no summary anywhere in the window, the whole window is the
    /// effective history, unchanged.
    #[test]
    fn effective_history_with_no_summary_is_the_whole_window() {
        let history = vec![history_entry("a"), history_entry("b"), history_entry("c")];
        let effective = effective_history(history.clone());
        let original: Vec<&str> = history.iter().map(|e| e.content.as_str()).collect();
        let after: Vec<&str> = effective.iter().map(|e| e.content.as_str()).collect();
        assert_eq!(original, after);
    }

    /// An OLDER stale summary in the window (one `SummarizationMiddleware`
    /// has already compounded past) is skipped entirely -- only the NEWEST
    /// summary, plus raw entries newer than it, survives. `GarrisonPort` has
    /// no delete-by-id, so this stale-summary shape is expected, not a bug.
    #[test]
    fn effective_history_skips_a_stale_older_summary() {
        let history = vec![
            GarrisonEntry::summary("stale, superseded summary".to_string()),
            history_entry("raw between the two summaries"),
            GarrisonEntry::summary("the newest summary".to_string()),
            history_entry("newest raw"),
        ];

        let effective = effective_history(history);

        let contents: Vec<&str> = effective.iter().map(|e| e.content.as_str()).collect();
        assert_eq!(contents, vec!["the newest summary", "newest raw"]);
    }

    /// EDGE(RT-03/empty): an empty history is a no-op.
    #[test]
    fn effective_history_of_an_empty_window_is_empty() {
        assert!(effective_history(Vec::new()).is_empty());
    }

    /// A bare `ModelCallContext` with no `llm_override`/`retry_policy` set
    /// -- the D-11 "no resilience middleware" shape, for tests that call
    /// `execute_with_retry_and_temperature` directly.
    fn bare_cx(paladin: &Paladin) -> ModelCallContext<'_> {
        ModelCallContext::new(
            Uuid::new_v4(),
            paladin,
            PromptAssembly::new("system", "input", "", vec![], None),
        )
    }

    // --- Plan 25-09, D-19: the three beat points ------------------------

    /// An `LlmPort` whose `generate` always requests the `lookup` tool (so
    /// the Arsenal branch of the reasoning loop runs) and whose
    /// `generate_stream` yields `chunks` deltas then a final marker.
    struct ToolCallingLlmPort {
        chunks: usize,
    }

    #[async_trait]
    impl LlmPort for ToolCallingLlmPort {
        async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
            Ok(LlmResponse {
                id: Uuid::new_v4(),
                request_id: request.id,
                model: request.model,
                content: "calling lookup".to_string(),
                finish_reason: paladin_ports::output::llm_port::FinishReason::FunctionCall,
                usage: crate::core::platform::container::token_usage::TokenUsage::new(1, 1),
                cost: None,
                created_at: chrono::Utc::now(),
                metadata: HashMap::new(),
                function_call: Some(FunctionCall {
                    name: "lookup".to_string(),
                    arguments: r#"{"q":"x"}"#.to_string(),
                }),
                reasoning: None,
            })
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            let mut items: Vec<Result<StreamingResponse, LlmError>> = (0..self.chunks)
                .map(|i| Ok(StreamingResponse::delta(format!("c{i}"))))
                .collect();
            items.push(Ok(StreamingResponse::terminal(
                paladin_ports::output::llm_port::FinishReason::Stop,
            )));
            Ok(Box::new(futures::stream::iter(items)))
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![])
        }

        fn get_provider_name(&self) -> &'static str {
            "ToolCalling"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    /// An `ArsenalPort` that counts `invoke` calls and always succeeds.
    #[derive(Default)]
    struct CountingArsenal {
        invocations: std::sync::atomic::AtomicUsize,
    }

    #[async_trait]
    impl ArsenalPort for CountingArsenal {
        async fn list_armaments(&self) -> Vec<crate::core::platform::container::arsenal::Armament> {
            Vec::new()
        }

        async fn invoke(
            &self,
            call: ArmamentCall,
        ) -> Result<crate::core::platform::container::arsenal::ArmamentResult, ArsenalError>
        {
            self.invocations
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(
                crate::core::platform::container::arsenal::ArmamentResult::success(
                    call.call_id,
                    serde_json::json!("found"),
                    0,
                ),
            )
        }

        fn validate_call(&self, _call: &ArmamentCall) -> Result<(), ArsenalError> {
            Ok(())
        }
    }

    /// D-19 / FT-FR-09: `execute_observed` beats on every completed LLM
    /// call and every Armament invocation, and `execute_stream_observed`
    /// beats once per streamed chunk -- a recording `HeartbeatHandle`
    /// observes at least one beat per event, and the buffered result is
    /// identical to `execute`'s for identical inputs.
    #[tokio::test]
    async fn paladin_execution_service_beats_on_llm_completion_stream_chunk_and_armament() {
        use paladin_core::platform::container::heartbeat::HeartbeatHandle;
        use paladin_core::platform::container::paladin::MaxLoops;

        let arsenal = Arc::new(CountingArsenal::default());
        let llm: Arc<dyn LlmPort> = Arc::new(ToolCallingLlmPort { chunks: 3 });
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(
            llm,
            circuit_breaker,
            None,
            Some(arsenal.clone() as Arc<dyn ArsenalPort>),
        );
        let mut paladin = create_test_paladin();
        paladin.data.max_loops = MaxLoops::Fixed(2);

        // --- buffered path: 2 loops x (1 LLM completion + 1 Armament call)
        let heartbeat = HeartbeatHandle::new();
        let observed = service
            .execute_observed(&paladin, "hello", &heartbeat)
            .await
            .expect("observed execution succeeds");
        assert_eq!(
            arsenal
                .invocations
                .load(std::sync::atomic::Ordering::SeqCst),
            2,
            "one Armament invocation per loop"
        );
        assert!(
            heartbeat.beats() >= 4,
            "at least one beat per LLM completion (2) and per Armament invocation (2), got {}",
            heartbeat.beats()
        );

        // --- identical result to the unobserved path
        let direct = service
            .execute(&paladin, "hello")
            .await
            .expect("direct execution succeeds");
        assert_eq!(observed.output, direct.output);
        assert_eq!(observed.loop_count, direct.loop_count);
        assert_eq!(observed.stop_reason, direct.stop_reason);

        // --- streaming path: one beat per chunk (3 content chunks + final)
        let stream_heartbeat = HeartbeatHandle::new();
        let mut stream = service
            .execute_stream_observed(&paladin, "hello", &stream_heartbeat)
            .await
            .expect("stream opens");
        let mut chunks = 0usize;
        while let Some(item) = stream.recv().await {
            let chunk = item.expect("chunk is Ok");
            chunks += 1;
            if chunk.is_final {
                break;
            }
        }
        assert_eq!(chunks, 4, "3 deltas plus the final marker");
        assert!(
            stream_heartbeat.beats() >= 3,
            "at least one beat per streamed content chunk, got {}",
            stream_heartbeat.beats()
        );
    }

    /// D-04, D-05 (28-06): a tool invocation emits
    /// `NodeProgress::ToolCall { tool }` naming the tool, and a streamed
    /// completion emits `NodeProgress::StreamChunk { bytes }` carrying only
    /// the chunk's byte count -- never the text itself.
    #[tokio::test]
    async fn stream_and_tool_progress_are_emitted() {
        use paladin_core::platform::container::paladin::MaxLoops;
        use paladin_core::platform::container::waypoint::ThreadId;
        use paladin_ports::output::trace_sink_port::{
            NodeProgressKind, StandaloneEmitter, TraceEmitter, TraceEvent, TraceRecord, TraceSink,
            TraceSinkError,
        };

        #[derive(Default)]
        struct RecordingSink {
            events: std::sync::Mutex<Vec<TraceRecord>>,
        }
        #[async_trait]
        impl TraceSink for RecordingSink {
            async fn on_event(&self, record: TraceRecord) -> Result<(), TraceSinkError> {
                self.events.lock().unwrap().push(record);
                Ok(())
            }
        }
        async fn events_eventually(sink: &RecordingSink, expected_len: usize) -> Vec<TraceRecord> {
            for _ in 0..300 {
                let events = sink.events.lock().unwrap().clone();
                if events.len() >= expected_len {
                    return events;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            sink.events.lock().unwrap().clone()
        }

        let sink = Arc::new(RecordingSink::default());
        let emitter: Arc<dyn TraceEmitter> = Arc::new(StandaloneEmitter::new(
            ThreadId::new("exec-service-progress-test").unwrap(),
            None,
            Some(sink.clone() as Arc<dyn TraceSink>),
        ));

        // --- ToolCall progress: one Armament dispatch.
        let arsenal = Arc::new(CountingArsenal::default());
        let tool_llm: Arc<dyn LlmPort> = Arc::new(ToolCallingLlmPort { chunks: 0 });
        let tool_service = PaladinExecutionService::new(
            tool_llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            Some(arsenal.clone() as Arc<dyn ArsenalPort>),
        )
        .with_trace_emitter(emitter.clone());
        let mut paladin = create_test_paladin();
        paladin.data.max_loops = MaxLoops::Fixed(1);
        tool_service.execute(&paladin, "hello").await.unwrap();

        // --- StreamChunk progress: 2 content deltas plus the final marker.
        let stream_llm: Arc<dyn LlmPort> = Arc::new(ToolCallingLlmPort { chunks: 2 });
        let stream_service = PaladinExecutionService::new(
            stream_llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        )
        .with_trace_emitter(emitter.clone());
        let mut stream = stream_service.execute_stream(&paladin, "hi").await.unwrap();
        while stream.recv().await.is_some() {}

        // 1 ToolCall + 3 StreamChunk (2 deltas + 1 final empty-delta marker).
        let events = events_eventually(&sink, 4).await;
        assert_eq!(events.len(), 4, "{events:?}");

        let tool_calls: Vec<&TraceRecord> = events
            .iter()
            .filter(|r| {
                matches!(
                    &r.event,
                    TraceEvent::NodeProgress {
                        progress: NodeProgressKind::ToolCall { .. },
                        ..
                    }
                )
            })
            .collect();
        assert_eq!(tool_calls.len(), 1, "{events:?}");
        match &tool_calls[0].event {
            TraceEvent::NodeProgress {
                progress: NodeProgressKind::ToolCall { tool },
                ..
            } => assert_eq!(tool, "lookup"),
            other => panic!("unexpected: {other:?}"),
        }

        let stream_chunks: Vec<&TraceRecord> = events
            .iter()
            .filter(|r| {
                matches!(
                    &r.event,
                    TraceEvent::NodeProgress {
                        progress: NodeProgressKind::StreamChunk { .. },
                        ..
                    }
                )
            })
            .collect();
        assert_eq!(stream_chunks.len(), 3, "{events:?}");
        for record in &stream_chunks {
            match &record.event {
                TraceEvent::NodeProgress {
                    progress: NodeProgressKind::StreamChunk { bytes },
                    ..
                } => {
                    // D-05: only a byte count is ever on the trace -- there
                    // is no field here that could carry the chunk text, so
                    // this assertion is a structural witness of that, not a
                    // runtime search for leaked text.
                    let _ = bytes;
                }
                other => panic!("unexpected: {other:?}"),
            }
        }
    }

    /// Where a [`FailingLlmPort`] surfaces its `LlmError`.
    #[derive(Clone, Copy)]
    enum FailAt {
        /// `generate` and `generate_stream` both return `Err` up front.
        Open,
        /// `generate_stream` opens, then the stream's first item is `Err`.
        MidStream,
    }

    /// An `LlmPort` that fails with a caller-chosen real `LlmError`, so the
    /// sites migrated by plan 25-06 (D-02) can be observed converting it
    /// through `llm_failure::to_paladin_error`.
    struct FailingLlmPort {
        make: fn() -> LlmError,
        fail_at: FailAt,
        calls: std::sync::atomic::AtomicUsize,
    }

    impl FailingLlmPort {
        fn new(make: fn() -> LlmError, fail_at: FailAt) -> Arc<Self> {
            Arc::new(Self {
                make,
                fail_at,
                calls: std::sync::atomic::AtomicUsize::new(0),
            })
        }

        fn calls(&self) -> usize {
            self.calls.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    #[async_trait]
    impl LlmPort for FailingLlmPort {
        async fn generate(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Err((self.make)())
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            match self.fail_at {
                FailAt::Open => Err((self.make)()),
                FailAt::MidStream => Ok(Box::new(futures::stream::iter(vec![Err((self.make)())]))),
            }
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![])
        }

        fn get_provider_name(&self) -> &'static str {
            "failing"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    fn provider_503() -> LlmError {
        LlmError::ProviderError {
            provider: "openai".to_string(),
            status: 503,
            message: "upstream unavailable".to_string(),
        }
    }

    fn auth_failure() -> LlmError {
        LlmError::AuthenticationError("invalid API key".to_string())
    }

    fn failing_service(
        make: fn() -> LlmError,
        fail_at: FailAt,
        circuit_breaker: Arc<CircuitBreaker>,
    ) -> (Arc<FailingLlmPort>, PaladinExecutionService) {
        let port = FailingLlmPort::new(make, fail_at);
        let llm: Arc<dyn LlmPort> = port.clone();
        (
            port,
            PaladinExecutionService::new(llm, circuit_breaker, None, None),
        )
    }

    fn default_breaker() -> Arc<CircuitBreaker> {
        Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)))
    }

    /// Plan 25-06 Test 1 (D-02): a provider 503 reaching `execute_stream`'s
    /// open-stream site surfaces as the structured `LlmFailure`, carrying the
    /// typed transience/status/provider.
    #[tokio::test]
    async fn paladin_execution_service_surfaces_structured_llm_failure() {
        use paladin_core::platform::container::transience::Transience;

        let (_, service) = failing_service(provider_503, FailAt::Open, default_breaker());
        let paladin = create_test_paladin();

        let err = match service.execute_stream(&paladin, "hello").await {
            Err(err) => err,
            Ok(_) => panic!("a provider 503 must fail the stream open"),
        };

        match err {
            PaladinError::LlmFailure {
                transience,
                status,
                provider,
                ..
            } => {
                assert_eq!(transience, Transience::Transient);
                assert_eq!(status, Some(503));
                assert_eq!(provider.as_deref(), Some("openai"));
            }
            other => panic!("expected PaladinError::LlmFailure, got {other:?}"),
        }
    }

    /// Plan 25-06 Test 2 (D-02): a permanent provider failure surfaces as
    /// `Permanent`, both at stream open and from inside a live stream (the
    /// channel-send site).
    #[tokio::test]
    async fn permanent_provider_failure_surfaces_as_permanent() {
        use paladin_core::platform::container::transience::Transience;

        let paladin = create_test_paladin();

        // Stream-open site.
        let (_, service) = failing_service(auth_failure, FailAt::Open, default_breaker());
        match service.execute_stream(&paladin, "hello").await {
            Err(PaladinError::LlmFailure {
                transience,
                status,
                provider,
                ..
            }) => {
                assert_eq!(transience, Transience::Permanent);
                assert_eq!(status, None);
                assert_eq!(provider, None);
            }
            other => panic!("expected Err(LlmFailure), got {other:?}"),
        }

        // Mid-stream site: the error rides the mpsc channel.
        let (_, service) = failing_service(auth_failure, FailAt::MidStream, default_breaker());
        let mut stream = service
            .execute_stream(&paladin, "hello")
            .await
            .expect("stream opens before the first item fails");
        match stream.recv().await {
            Some(Err(PaladinError::LlmFailure { transience, .. })) => {
                assert_eq!(transience, Transience::Permanent);
            }
            other => panic!("expected Some(Err(LlmFailure)), got {other:?}"),
        }
        assert!(
            stream.recv().await.is_none(),
            "the producer stops after forwarding the failure"
        );
    }

    /// Plan 25-06 (T-25-25, D-14): the two buffered retry-loop sites feed the
    /// converted failure to the circuit breaker, which counts a failure only
    /// when its `transience()` is `Transient` -- the 503 used here is. With a
    /// threshold of one failure, the first attempt trips the breaker and the
    /// second attempt fails fast with `CircuitBreakerOpen` (one provider call,
    /// not two).
    #[tokio::test]
    async fn buffered_retry_sites_trip_the_circuit_breaker_on_a_transient_failure() {
        use crate::core::platform::container::paladin::MaxLoops;

        let mut paladin = create_test_paladin();
        paladin.data.max_loops = MaxLoops::Fixed(2);

        // Site: execute_with_retry_and_temperature.
        let trips_after_one = Arc::new(CircuitBreaker::new(1, 1, Duration::from_secs(60)));
        let (port, service) = failing_service(provider_503, FailAt::Open, trips_after_one);
        let result = service
            .execute_with_retry_and_temperature(
                &paladin,
                "hello",
                0.5,
                Uuid::new_v4(),
                1,
                &bare_cx(&paladin),
            )
            .await
            .map_err(|failure| failure.error);
        assert!(
            matches!(result, Err(PaladinError::CircuitBreakerOpen)),
            "expected CircuitBreakerOpen on the second attempt, got {result:?}"
        );
        assert_eq!(
            port.calls(),
            1,
            "the breaker must reject the second attempt"
        );

        // Site: execute_with_retry.
        let trips_after_one = Arc::new(CircuitBreaker::new(1, 1, Duration::from_secs(60)));
        let (port, service) = failing_service(provider_503, FailAt::Open, trips_after_one);
        let result = service
            .execute_with_retry(&paladin, "hello", Uuid::new_v4(), 1)
            .await;
        assert!(
            matches!(result, Err(PaladinError::CircuitBreakerOpen)),
            "expected CircuitBreakerOpen on the second attempt, got {result:?}"
        );
        assert_eq!(
            port.calls(),
            1,
            "the breaker must reject the second attempt"
        );
    }

    /// WR-02 (`25-REVIEW.md`) regression: a `Permanent`-classified failure
    /// (a rejected credential) must be returned immediately, on the FIRST
    /// attempt, rather than retried up to `max_attempts` with exponential
    /// backoff. Uses a generous breaker (threshold well above 1) so a
    /// `CircuitBreakerOpen` on a later attempt cannot be mistaken for the
    /// fail-fast behaviour under test -- `port.calls() == 1` is the only
    /// way this test can pass.
    #[tokio::test]
    async fn permanent_failure_is_not_retried_by_buffered_retry_sites() {
        use crate::core::platform::container::paladin::MaxLoops;

        let mut paladin = create_test_paladin();
        paladin.data.max_loops = MaxLoops::Fixed(5);

        // Site: execute_with_retry_and_temperature.
        let (port, service) = failing_service(auth_failure, FailAt::Open, default_breaker());
        let result = service
            .execute_with_retry_and_temperature(
                &paladin,
                "hello",
                0.5,
                Uuid::new_v4(),
                1,
                &bare_cx(&paladin),
            )
            .await
            .map_err(|failure| failure.error);
        match result {
            Err(PaladinError::LlmFailure { transience, .. }) => {
                assert_eq!(transience, Transience::Permanent);
            }
            other => panic!("expected Err(LlmFailure {{ Permanent }}), got {other:?}"),
        }
        assert_eq!(
            port.calls(),
            1,
            "a Permanent failure must return on the first attempt, never retried"
        );

        // Site: execute_with_retry.
        let (port, service) = failing_service(auth_failure, FailAt::Open, default_breaker());
        let result = service
            .execute_with_retry(&paladin, "hello", Uuid::new_v4(), 1)
            .await;
        match result {
            Err(PaladinError::LlmFailure { transience, .. }) => {
                assert_eq!(transience, Transience::Permanent);
            }
            other => panic!("expected Err(LlmFailure {{ Permanent }}), got {other:?}"),
        }
        assert_eq!(
            port.calls(),
            1,
            "a Permanent failure must return on the first attempt, never retried"
        );
    }

    /// WR-02 (`25-REVIEW.md`) regression, the complementary case: a
    /// `Transient` failure (unchanged) and an `Unknown`-classified failure
    /// (`ProcessingError`, which has no typed field to tell it apart from a
    /// permanent one) must both still be retried up to `max_attempts`,
    /// exactly as before this fix -- only `Permanent` short-circuits.
    #[tokio::test(start_paused = true)]
    async fn transient_and_unknown_failures_still_retry_until_max_attempts() {
        use crate::core::platform::container::paladin::MaxLoops;

        fn processing_error() -> LlmError {
            LlmError::ProcessingError("transient decode noise".to_string())
        }

        let mut paladin = create_test_paladin();
        paladin.data.max_loops = MaxLoops::Fixed(2);

        for make in [provider_503, processing_error] {
            let (port, service) = failing_service(make, FailAt::Open, default_breaker());
            let result = service
                .execute_with_retry_and_temperature(
                    &paladin,
                    "hello",
                    0.5,
                    Uuid::new_v4(),
                    1,
                    &bare_cx(&paladin),
                )
                .await
                .map_err(|failure| failure.error);
            assert!(
                matches!(result, Err(PaladinError::MaxRetriesExceeded(2))),
                "expected MaxRetriesExceeded(2), got {result:?}"
            );
            assert_eq!(
                port.calls(),
                2,
                "both attempts must be spent before surfacing MaxRetriesExceeded"
            );

            let (port, service) = failing_service(make, FailAt::Open, default_breaker());
            let result = service
                .execute_with_retry(&paladin, "hello", Uuid::new_v4(), 1)
                .await;
            assert!(
                matches!(result, Err(PaladinError::MaxRetriesExceeded(2))),
                "expected MaxRetriesExceeded(2), got {result:?}"
            );
            assert_eq!(
                port.calls(),
                2,
                "both attempts must be spent before surfacing MaxRetriesExceeded"
            );
        }
    }

    /// Plan 25-06 Test 5 (T-25-27): for a fixed `LlmError`, what each
    /// migrated site in this file returns is a `PaladinError::LlmFailure`
    /// rendering `LLM error: {e}`.
    ///
    /// The two buffered retry-loop sites never return the converted error to
    /// a caller (they log it and end in `MaxRetriesExceeded` or
    /// `CircuitBreakerOpen`, unchanged); their rendering is pinned by the same
    /// helper's own every-variant test in `paladin_battalion::llm_failure`.
    #[tokio::test]
    async fn rendered_error_text_at_every_migrated_site_is_unchanged() {
        let expected = format!("LLM error: {}", provider_503());
        let paladin = create_test_paladin();

        // Stream-open site.
        let (_, service) = failing_service(provider_503, FailAt::Open, default_breaker());
        let err = service
            .execute_stream(&paladin, "hello")
            .await
            .expect_err("stream open fails");
        assert_eq!(err.to_string(), expected);

        // Mid-stream channel-send site.
        let (_, service) = failing_service(provider_503, FailAt::MidStream, default_breaker());
        let mut stream = service
            .execute_stream(&paladin, "hello")
            .await
            .expect("stream opens");
        let err = match stream.recv().await {
            Some(Err(err)) => err,
            other => panic!("expected Some(Err(_)), got {other:?}"),
        };
        assert_eq!(err.to_string(), expected);
    }

    #[tokio::test]
    async fn execute_stream_assembles_chunks_into_full_output() {
        use paladin_llm::mock::MockLlmAdapter;

        // MockLlmAdapter::generate_stream emits the content delta then a final marker.
        let llm: Arc<dyn LlmPort> = Arc::new(MockLlmAdapter::new());
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm, circuit_breaker, None, None);
        let paladin = create_test_paladin();

        let mut stream = service
            .execute_stream(&paladin, "hello")
            .await
            .expect("stream starts");

        let mut assembled = String::new();
        let mut saw_final = false;
        while let Some(item) = stream.recv().await {
            let chunk = item.expect("chunk should be Ok");
            if chunk.is_final {
                saw_final = true;
                break;
            }
            assembled.push_str(&chunk.text);
        }

        assert!(saw_final, "stream must end with a final chunk");
        assert_eq!(assembled, "Mock LLM response");
    }

    fn create_mock_search_result(content: &str, score: f32) -> SanctumSearchResult {
        let memory = Memory {
            id: Uuid::new_v4(),
            paladin_id: "test".to_string(),
            content: content.to_string(),
            memory_type: MemoryType::Episodic,
            importance: 0.5,
            access_count: 0,
            last_accessed: chrono::Utc::now(),
            created_at: chrono::Utc::now(),
            metadata: std::collections::HashMap::new(),
        };

        let entry = SanctumEntry::new(memory, vec![0.1; 384]).expect("Failed to create test entry");

        SanctumSearchResult { entry, score }
    }

    /// Wraps already-retrieved `SanctumSearchResult`s directly into a
    /// `RagRetrievalResult` for renderer tests that do not go through a real
    /// Commissary dispense.
    fn wrap_rag_result(results: Vec<SanctumSearchResult>) -> RagRetrievalResult {
        use crate::application::services::sanctum::rag_retrieval_service::RagRetainedMemory;

        let memories = results
            .into_iter()
            .map(|result| {
                let body = result.entry.memory.content.clone();
                RagRetainedMemory {
                    result,
                    body,
                    truncated: false,
                }
            })
            .collect();
        RagRetrievalResult {
            memories,
            ..RagRetrievalResult::default()
        }
    }

    #[tokio::test]
    async fn test_format_retrieved_context() {
        // Arrange
        let results = wrap_rag_result(vec![
            create_mock_search_result("First memory", 0.95),
            create_mock_search_result("Second memory", 0.85),
        ]);

        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Act
        let formatted = service.format_retrieved_context(&results);

        // Assert
        assert!(formatted.contains("1. [Score: 0.95] First memory"));
        assert!(formatted.contains("2. [Score: 0.85] Second memory"));
    }

    #[tokio::test]
    async fn test_format_retrieved_context_empty() {
        // Arrange
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Act
        let formatted = service.format_retrieved_context(&RagRetrievalResult::default());

        // Assert
        assert!(formatted.is_empty());
    }

    /// Byte-identity assertion (Phase 33, COMM-02, D-15): the facade renderer's
    /// omission marker must be produced by the same shared helper the crate renderer
    /// uses, sourced from the same `allotted_tokens` on the result, so the two
    /// renderers can never drift for the same result.
    #[tokio::test]
    async fn test_format_retrieved_rag_context_ends_with_shared_omission_marker() {
        use crate::application::services::sanctum::rag_retrieval_service::ShedItem;

        // Arrange
        let mut results = wrap_rag_result(vec![
            create_mock_search_result("First memory", 0.95),
            create_mock_search_result("Second memory", 0.85),
        ]);
        results.shed = vec![ShedItem {
            label: Uuid::new_v4().to_string(),
            priority: 2,
            original_bytes: 256,
        }];
        results.allotted_tokens = 1_234;

        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Act
        let formatted = service.format_retrieved_context(&results);

        // Assert: ends with exactly what the shared helper renders for the same inputs
        assert!(formatted.ends_with(&rag_omission_marker(1, 1_234)));
    }

    #[tokio::test]
    async fn test_format_retrieved_rag_context_no_marker_when_shed_empty() {
        // Arrange
        let results = wrap_rag_result(vec![create_mock_search_result("Kept memory", 0.9)]);
        assert!(results.shed.is_empty());

        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Act
        let formatted = service.format_retrieved_context(&results);

        // Assert: exactly the per-memory line, nothing appended after it — an empty
        // shed means no marker text of any kind (D-15). Byte-exact rather than a
        // substring check so this file never needs to re-type the marker's wording.
        assert_eq!(formatted, "1. [Score: 0.90] Kept memory\n");
    }

    #[tokio::test]
    async fn test_check_sanctum_configured() {
        // Arrange
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));

        // Act & Assert: Without RAG service
        let service_without = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);
        assert!(!service_without.check_sanctum_configured());
    }

    #[tokio::test]
    async fn test_should_extract_memories() {
        // Arrange
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));

        // Act & Assert: Without extraction service
        let service_without = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);
        assert!(!service_without.should_extract_memories(MemoryExtractionStrategy::OnCompletion));
    }

    #[tokio::test]
    async fn test_rag_context_injection() {
        // Arrange
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);
        let paladin = create_test_paladin();

        // Act: Build prompt with RAG context
        let retrieved_context = "1. [Score: 0.95] Previous conversation about Rust\n";
        let prompt = service.build_prompt_with_history_and_rag(
            &paladin,
            "What is Rust?",
            "",
            &[],
            Some(retrieved_context),
        );

        // Assert: Context should be injected
        assert!(prompt.contains("## Relevant Context from Memory"));
        assert!(prompt.contains("Previous conversation about Rust"));
    }

    #[tokio::test]
    async fn test_rag_context_injection_empty() {
        // Arrange
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);
        let paladin = create_test_paladin();

        // Act: Build prompt without RAG context
        let prompt =
            service.build_prompt_with_history_and_rag(&paladin, "What is Rust?", "", &[], None);

        // Assert: No RAG section should be present
        assert!(!prompt.contains("## Relevant Context from Memory"));
    }

    // Mock OrchestratorPort for wiring tests
    struct MockOrchestratorPort;

    #[async_trait]
    impl OrchestratorPort for MockOrchestratorPort {
        async fn schedule_job(
            &self,
            _request: paladin_ports::output::orchestrator_port::ScheduleJobRequest,
        ) -> Result<Uuid, paladin_ports::output::orchestrator_port::OrchestratorBridgeError>
        {
            Ok(Uuid::new_v4())
        }

        async fn queue_item(
            &self,
            _request: paladin_ports::output::orchestrator_port::QueueItemRequest,
        ) -> Result<Uuid, paladin_ports::output::orchestrator_port::OrchestratorBridgeError>
        {
            Ok(Uuid::new_v4())
        }

        async fn fire_event(
            &self,
            _request: paladin_ports::output::orchestrator_port::FireEventRequest,
        ) -> Result<
            paladin_ports::output::orchestrator_port::EventDispatchResult,
            paladin_ports::output::orchestrator_port::OrchestratorBridgeError,
        > {
            Ok(paladin_ports::output::orchestrator_port::EventDispatchResult::default())
        }

        async fn send_notification(
            &self,
            _request: paladin_ports::output::orchestrator_port::SendNotificationRequest,
        ) -> Result<Uuid, paladin_ports::output::orchestrator_port::OrchestratorBridgeError>
        {
            Ok(Uuid::new_v4())
        }
    }

    #[tokio::test]
    async fn test_orchestrator_port_wiring() {
        // Arrange
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));

        // Default: no orchestrator port attached
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);
        assert!(service.orchestrator_port().is_none());

        // After wiring: orchestrator port is attached
        let orchestrator_port: Arc<dyn OrchestratorPort> = Arc::new(MockOrchestratorPort);
        let service = service.with_orchestrator_port(orchestrator_port);
        assert!(service.orchestrator_port().is_some());
    }

    #[test]
    fn test_build_prompt_basic() {
        // Basic test without async context
        let prompt = "Test system prompt";
        let input = "Test input";
        let _accumulated = "";

        let expected = format!("{}\n\nUser: {}\n", prompt, input);
        assert!(expected.contains(prompt));
        assert!(expected.contains(input));
    }

    #[test]
    fn test_check_stop_words_case_insensitive() {
        // Test stop word detection logic
        let output = "This response contains STOP keyword";
        let stop_words = ["stop".to_string()];

        let output_lower = output.to_lowercase();
        let found = stop_words
            .iter()
            .any(|word| output_lower.contains(&word.to_lowercase()));

        assert!(found, "Should detect stop word case-insensitively");
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_vision_capability_check() {
        // Test that vision capability is checked
        // This is a placeholder until we implement the run_with_vision method
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let _service = PaladinExecutionService::new(llm_port.clone(), circuit_breaker, None, None);

        // Create a paladin with vision_enabled
        let data = PaladinData {
            vision_enabled: true,
            ..Default::default()
        };
        let paladin = Entity::new(data, Some("VisionPaladin".to_string()));

        // Verify that the MockLlmPort doesn't support vision
        let caps = llm_port.get_capabilities();
        assert!(
            !caps.supports_vision,
            "MockLlmPort should not support vision"
        );

        // Verify paladin has vision_enabled
        assert!(
            paladin.data.vision_enabled,
            "Paladin should have vision enabled"
        );
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_execute_with_vision_not_enabled() {
        // Test that execute_with_vision fails when vision is not enabled
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Create a paladin WITHOUT vision_enabled
        let data = PaladinData {
            vision_enabled: false,
            ..Default::default()
        };
        let paladin = Entity::new(data, Some("NormalPaladin".to_string()));

        // Try to execute with vision - should fail
        let images = vec![VisionContent::ImageUrl {
            url: "https://example.com/image.jpg".to_string(),
            detail: ImageDetail::Auto,
        }];

        let result = service
            .execute_with_vision(&paladin, "What's in this image?", images)
            .await;

        assert!(result.is_err(), "Should fail when vision not enabled");
        match result {
            Err(PaladinError::ConfigurationError(msg)) => {
                assert!(
                    msg.contains("vision_enabled=true"),
                    "Error should mention vision_enabled"
                );
            }
            _ => panic!("Should return ConfigurationError"),
        }
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_execute_with_vision_unsupported_provider() {
        // Test that execute_with_vision fails when LLM provider doesn't support vision
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Create a paladin with vision_enabled but MockLlmPort doesn't support vision
        let data = PaladinData {
            vision_enabled: true,
            ..Default::default()
        };
        let paladin = Entity::new(data, Some("VisionPaladin".to_string()));

        let images = vec![VisionContent::ImageUrl {
            url: "https://example.com/image.jpg".to_string(),
            detail: ImageDetail::Auto,
        }];

        let result = service
            .execute_with_vision(&paladin, "What's in this image?", images)
            .await;

        assert!(
            result.is_err(),
            "Should fail when provider doesn't support vision"
        );
        match result {
            Err(PaladinError::ConfigurationError(msg)) => {
                assert!(
                    msg.contains("does not support vision"),
                    "Error should mention lack of vision support"
                );
            }
            _ => panic!("Should return ConfigurationError"),
        }
    }

    // Mock VisionPort for testing
    #[cfg(feature = "vision")]
    struct MockVisionPort {
        provider: String,
        should_fail: bool,
        response_content: String,
    }

    #[cfg(feature = "vision")]
    impl MockVisionPort {
        fn new(provider: &str) -> Self {
            Self {
                provider: provider.to_string(),
                should_fail: false,
                response_content: "Mock vision analysis result".to_string(),
            }
        }

        // Test mock builder; retained for failure-path coverage.
        #[allow(dead_code)]
        fn with_failure(mut self) -> Self {
            self.should_fail = true;
            self
        }

        fn with_response(mut self, content: String) -> Self {
            self.response_content = content;
            self
        }
    }

    #[cfg(feature = "vision")]
    #[async_trait]
    impl paladin_ports::output::vision_port::VisionPort for MockVisionPort {
        async fn analyze_image(
            &self,
            _prompt: &str,
            _images: Vec<VisionContent>,
            _model: &str,
            _max_tokens: Option<u32>,
        ) -> Result<
            paladin_ports::output::vision_port::VisionResult,
            crate::core::platform::container::vision::VisionError,
        > {
            if self.should_fail {
                return Err(
                    crate::core::platform::container::vision::VisionError::InvalidRequest(
                        "Mock failure".to_string(),
                    ),
                );
            }

            Ok(paladin_ports::output::vision_port::VisionResult {
                content: self.response_content.clone(),
                model: "mock-model".to_string(),
                token_usage: paladin_ports::output::vision_port::VisionTokenUsage {
                    prompt_tokens: 100,
                    completion_tokens: 50,
                    total_tokens: 150,
                },
                metadata: std::collections::HashMap::new(),
                timestamp: chrono::Utc::now(),
            })
        }

        fn is_vision_model(&self, _model: &str) -> bool {
            true
        }

        fn provider_name(&self) -> &str {
            &self.provider
        }
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_extract_provider_from_openai_model() {
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Test OpenAI models
        assert_eq!(
            service.extract_provider_from_model("gpt-4o-mini").unwrap(),
            "openai"
        );
        assert_eq!(
            service.extract_provider_from_model("gpt-4-turbo").unwrap(),
            "openai"
        );
        assert_eq!(
            service
                .extract_provider_from_model("gpt-3.5-turbo")
                .unwrap(),
            "openai"
        );
        assert_eq!(
            service.extract_provider_from_model("o1-preview").unwrap(),
            "openai"
        );
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_extract_provider_from_anthropic_model() {
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Test Anthropic models
        assert_eq!(
            service
                .extract_provider_from_model("claude-3-opus-20240229")
                .unwrap(),
            "anthropic"
        );
        assert_eq!(
            service
                .extract_provider_from_model("claude-3-sonnet")
                .unwrap(),
            "anthropic"
        );
        assert_eq!(
            service
                .extract_provider_from_model("claude-3-5-sonnet")
                .unwrap(),
            "anthropic"
        );
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_extract_provider_from_unsupported_model() {
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Test unsupported model
        let result = service.extract_provider_from_model("llama-2-70b");
        assert!(result.is_err());
        match result {
            Err(PaladinError::ConfigurationError(msg)) => {
                assert!(msg.contains("Cannot determine provider"));
            }
            _ => panic!("Should return ConfigurationError"),
        }
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_with_vision_adapter() {
        let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));

        let mock_vision = Arc::new(MockVisionPort::new("openai"));

        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None)
            .with_vision_adapter("openai".to_string(), mock_vision.clone());

        // Verify adapter was registered
        assert!(service.vision_adapters.contains_key("openai"));
        assert_eq!(service.vision_adapters.len(), 1);
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_vision_execution_with_stop_word() {
        // Create mock LLM port with vision support
        struct VisionCapableMockLlmPort;

        #[async_trait]
        impl LlmPort for VisionCapableMockLlmPort {
            async fn generate(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
                unimplemented!()
            }

            async fn generate_stream(
                &self,
                _request: LlmRequest,
            ) -> Result<
                Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
                LlmError,
            > {
                unimplemented!()
            }

            async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
                Ok(true)
            }

            async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
                Ok(vec![])
            }

            fn get_provider_name(&self) -> &'static str {
                "MockWithVision"
            }

            fn get_capabilities(&self) -> ProviderCapabilities {
                ProviderCapabilities {
                    supports_streaming: false,
                    supports_function_calling: false,
                    supports_tool_calling: false,
                    supports_vision: true,
                    supports_embeddings: false,
                    max_context_tokens: Some(4096),
                    supports_system_messages: true,
                    temperature_range: None,
                }
            }
        }

        let llm_port: Arc<dyn LlmPort> = Arc::new(VisionCapableMockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));

        // Create mock vision adapter that returns content with stop word
        let mock_vision = Arc::new(
            MockVisionPort::new("openai").with_response("This is a STOP word test".to_string()),
        );

        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None)
            .with_vision_adapter("openai".to_string(), mock_vision);

        // Create paladin with vision enabled and stop word
        let data = PaladinData {
            vision_enabled: true,
            model: "gpt-4o-mini".to_string(),
            stop_words: vec!["STOP".to_string()],
            ..Default::default()
        };
        let paladin = Entity::new(data, Some("VisionPaladin".to_string()));

        let images = vec![VisionContent::ImageUrl {
            url: "https://example.com/image.jpg".to_string(),
            detail: ImageDetail::Auto,
        }];

        let result = service
            .execute_with_vision(&paladin, "What's in this image?", images)
            .await;

        // Should detect stop word and return error
        assert!(result.is_err());
        match result {
            Err(PaladinError::ExecutionError(msg)) => {
                assert!(
                    msg.contains("Stop word detected") || msg.contains("STOP"),
                    "Error should mention stop word: {}",
                    msg
                );
            }
            _ => panic!("Should return ExecutionError with stop word message"),
        }
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_vision_execution_missing_adapter() {
        // Create mock LLM port with vision support
        struct VisionCapableMockLlmPort;

        #[async_trait]
        impl LlmPort for VisionCapableMockLlmPort {
            async fn generate(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
                unimplemented!()
            }

            async fn generate_stream(
                &self,
                _request: LlmRequest,
            ) -> Result<
                Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
                LlmError,
            > {
                unimplemented!()
            }

            async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
                Ok(true)
            }

            async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
                Ok(vec![])
            }

            fn get_provider_name(&self) -> &'static str {
                "MockWithVision"
            }

            fn get_capabilities(&self) -> ProviderCapabilities {
                ProviderCapabilities {
                    supports_streaming: false,
                    supports_function_calling: false,
                    supports_tool_calling: false,
                    supports_vision: true,
                    supports_embeddings: false,
                    max_context_tokens: Some(4096),
                    supports_system_messages: true,
                    temperature_range: None,
                }
            }
        }

        let llm_port: Arc<dyn LlmPort> = Arc::new(VisionCapableMockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));

        // Create service WITHOUT registering vision adapter
        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None);

        // Create paladin with OpenAI model (requires openai adapter)
        let data = PaladinData {
            vision_enabled: true,
            model: "gpt-4o-mini".to_string(),
            ..Default::default()
        };
        let paladin = Entity::new(data, Some("VisionPaladin".to_string()));

        let images = vec![VisionContent::ImageUrl {
            url: "https://example.com/image.jpg".to_string(),
            detail: ImageDetail::Auto,
        }];

        let result = service
            .execute_with_vision(&paladin, "What's in this image?", images)
            .await;

        // Should fail because no vision adapter registered
        assert!(result.is_err());
        match result {
            Err(PaladinError::ExecutionError(msg)) => {
                assert!(
                    msg.contains("No vision adapter registered"),
                    "Error should mention missing adapter: {}",
                    msg
                );
            }
            _ => panic!("Should return ExecutionError about missing adapter"),
        }
    }

    #[tokio::test]
    #[cfg(feature = "vision")]
    async fn test_vision_execution_successful() {
        // Create mock LLM port with vision support
        struct VisionCapableMockLlmPort;

        #[async_trait]
        impl LlmPort for VisionCapableMockLlmPort {
            async fn generate(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
                unimplemented!()
            }

            async fn generate_stream(
                &self,
                _request: LlmRequest,
            ) -> Result<
                Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
                LlmError,
            > {
                unimplemented!()
            }

            async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
                Ok(true)
            }

            async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
                Ok(vec![])
            }

            fn get_provider_name(&self) -> &'static str {
                "MockWithVision"
            }

            fn get_capabilities(&self) -> ProviderCapabilities {
                ProviderCapabilities {
                    supports_streaming: false,
                    supports_function_calling: false,
                    supports_tool_calling: false,
                    supports_vision: true,
                    supports_embeddings: false,
                    max_context_tokens: Some(4096),
                    supports_system_messages: true,
                    temperature_range: None,
                }
            }
        }

        let llm_port: Arc<dyn LlmPort> = Arc::new(VisionCapableMockLlmPort);
        let circuit_breaker = Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60)));

        let mock_vision = Arc::new(MockVisionPort::new("openai"));

        let service = PaladinExecutionService::new(llm_port, circuit_breaker, None, None)
            .with_vision_adapter("openai".to_string(), mock_vision);

        // Create paladin with vision enabled
        let data = PaladinData {
            vision_enabled: true,
            model: "gpt-4o-mini".to_string(),
            ..Default::default()
        };
        let paladin = Entity::new(data, Some("VisionPaladin".to_string()));

        let images = vec![VisionContent::ImageUrl {
            url: "https://example.com/image.jpg".to_string(),
            detail: ImageDetail::Auto,
        }];

        let result = service
            .execute_with_vision(&paladin, "What's in this image?", images)
            .await;

        // Should succeed
        assert!(result.is_ok());
        let paladin_result = result.unwrap();
        assert_eq!(paladin_result.output, "Mock vision analysis result");
        assert_eq!(paladin_result.usage.total_tokens, 150);
        assert_eq!(paladin_result.loop_count, 1);
        assert_eq!(paladin_result.stop_reason, StopReason::Completed);
    }
}

/// Phase 26 Plan 01 (RT-01, D-01…D-06): the `ExecutionMiddleware` chain's
/// end-to-end wiring into the reasoning loop, proven against a real
/// [`paladin_llm::mock::MockLlmAdapter`] rather than the hand-rolled
/// `LlmPort` doubles `mod tests` uses.
#[cfg(test)]
mod middleware_wiring_tests {
    use super::*;
    use crate::application::services::paladin::middleware::{
        ExecutionMiddleware, FinalResult, LlmResponseView, MiddlewareFlow, ModelCallContext,
        PromptSection, SectionPlacement, ToolCallContext, ToolCallKind, ToolFlow,
    };
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use async_trait::async_trait;
    use paladin_llm::mock::{MockLlmAdapter, MockScriptEntry};
    use std::sync::Mutex;

    fn make_paladin(max_loops: u32) -> Paladin {
        let data = PaladinData {
            system_prompt: "You are a helpful assistant".to_string(),
            max_loops: MaxLoops::Fixed(max_loops),
            ..Default::default()
        };
        Entity::new(data, Some("TestPaladin".to_string()))
    }

    fn make_service(llm: Arc<MockLlmAdapter>) -> PaladinExecutionService {
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        )
    }

    fn make_service_with_arsenal(
        llm: Arc<MockLlmAdapter>,
        arsenal: Arc<dyn ArsenalPort>,
    ) -> PaladinExecutionService {
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            Some(arsenal),
        )
    }

    /// An `ArsenalPort` that records every call it receives and always
    /// succeeds.
    #[derive(Default)]
    struct RecordingArsenal {
        calls: Mutex<Vec<ArmamentCall>>,
    }

    #[async_trait]
    impl ArsenalPort for RecordingArsenal {
        async fn list_armaments(&self) -> Vec<crate::core::platform::container::arsenal::Armament> {
            Vec::new()
        }

        async fn invoke(
            &self,
            call: ArmamentCall,
        ) -> Result<crate::core::platform::container::arsenal::ArmamentResult, ArsenalError>
        {
            self.calls.lock().unwrap().push(call.clone());
            Ok(
                crate::core::platform::container::arsenal::ArmamentResult::success(
                    call.call_id,
                    serde_json::json!("ok"),
                    0,
                ),
            )
        }

        fn validate_call(&self, _call: &ArmamentCall) -> Result<(), ArsenalError> {
            Ok(())
        }
    }

    /// Records `"{name}.before({loop_index})"` / `"{name}.after({loop_index})"`.
    struct RecordingMiddleware {
        name: &'static str,
        log: Arc<Mutex<Vec<String>>>,
    }

    #[async_trait]
    impl ExecutionMiddleware for RecordingMiddleware {
        async fn before_model(
            &self,
            cx: &mut ModelCallContext<'_>,
        ) -> Result<MiddlewareFlow, PaladinError> {
            self.log
                .lock()
                .unwrap()
                .push(format!("{}.before({})", self.name, cx.loop_index));
            Ok(MiddlewareFlow::Continue)
        }

        async fn after_model(
            &self,
            cx: &mut ModelCallContext<'_>,
            _resp: &mut LlmResponseView,
        ) -> Result<MiddlewareFlow, PaladinError> {
            self.log
                .lock()
                .unwrap()
                .push(format!("{}.after({})", self.name, cx.loop_index));
            Ok(MiddlewareFlow::Continue)
        }

        fn name(&self) -> &str {
            self.name
        }
    }

    /// Records every `ToolCallContext::kind` it observes and allows the
    /// call through unchanged.
    struct RecordingAroundTool {
        kinds: Arc<Mutex<Vec<ToolCallKind>>>,
    }

    #[async_trait]
    impl ExecutionMiddleware for RecordingAroundTool {
        async fn around_tool(&self, cx: &mut ToolCallContext) -> Result<ToolFlow, PaladinError> {
            self.kinds.lock().unwrap().push(cx.kind);
            Ok(ToolFlow::Allow)
        }

        fn name(&self) -> &str {
            "recording-around-tool"
        }
    }

    /// Denies every tool call with a fixed reason.
    struct DenyingMiddleware {
        reason: &'static str,
    }

    #[async_trait]
    impl ExecutionMiddleware for DenyingMiddleware {
        async fn around_tool(&self, _cx: &mut ToolCallContext) -> Result<ToolFlow, PaladinError> {
            Ok(ToolFlow::Deny {
                reason: self.reason.to_string(),
            })
        }

        fn name(&self) -> &str {
            "denying"
        }
    }

    /// Rewrites every tool call to a fixed `ArmamentCall`.
    struct RewritingMiddleware {
        rewritten_name: &'static str,
    }

    #[async_trait]
    impl ExecutionMiddleware for RewritingMiddleware {
        async fn around_tool(&self, cx: &mut ToolCallContext) -> Result<ToolFlow, PaladinError> {
            Ok(ToolFlow::Rewrite(ArmamentCall::new(
                self.rewritten_name,
                cx.call.arguments.clone(),
            )))
        }

        fn name(&self) -> &str {
            "rewriting"
        }
    }

    /// Pushes a fixed `PromptSection` into the assembly on every
    /// `before_model`.
    struct SectionPushingMiddleware;

    #[async_trait]
    impl ExecutionMiddleware for SectionPushingMiddleware {
        async fn before_model(
            &self,
            cx: &mut ModelCallContext<'_>,
        ) -> Result<MiddlewareFlow, PaladinError> {
            cx.assembly.push_section(PromptSection::new(
                "Injected Section",
                "injected body text",
                SectionPlacement::End,
            ));
            Ok(MiddlewareFlow::Continue)
        }

        fn name(&self) -> &str {
            "section-pushing"
        }
    }

    /// Finishes the run from `before_model` with a fixed `FinalResult`,
    /// mirroring a real `ModelCallLimit` finishing early (CR-02, 26-REVIEW.md).
    struct FinishBeforeMiddleware;

    #[async_trait]
    impl ExecutionMiddleware for FinishBeforeMiddleware {
        async fn before_model(
            &self,
            _cx: &mut ModelCallContext<'_>,
        ) -> Result<MiddlewareFlow, PaladinError> {
            Ok(MiddlewareFlow::Finish(FinalResult::new(
                "before-finish-output",
                StopReason::CallLimit,
            )))
        }

        fn name(&self) -> &str {
            "finish-before"
        }
    }

    /// Finishes the run from `after_model` with a fixed `FinalResult`,
    /// mirroring a real `Guardrail` rule with `on_match: Finish` (CR-02,
    /// 26-REVIEW.md). Like `Guardrail::apply_to_field`, it mutates
    /// `resp.content` in place -- the service's `after_model` call site
    /// reads the final output from `resp.content`, not `FinalResult::output`
    /// (see `guardrail.rs`'s own `apply_to_field` doc comment).
    struct FinishAfterMiddleware;

    #[async_trait]
    impl ExecutionMiddleware for FinishAfterMiddleware {
        async fn after_model(
            &self,
            _cx: &mut ModelCallContext<'_>,
            resp: &mut LlmResponseView,
        ) -> Result<MiddlewareFlow, PaladinError> {
            resp.content = "after-finish-output".to_string();
            Ok(MiddlewareFlow::Finish(FinalResult::new(
                "after-finish-output",
                StopReason::Completed,
            )))
        }

        fn name(&self) -> &str {
            "finish-after"
        }
    }

    /// D-02's locked invariant: with no middleware attached, the rendered
    /// prompt, the `LlmPort` call count and the returned `PaladinResult` are
    /// byte-identical to a run with no chain -- the golden equivalence
    /// baseline every other test in this module is measured against.
    #[tokio::test]
    async fn empty_chain_renders_byte_identical_prompt() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("hello"));
        let service = make_service(llm.clone());
        let paladin = make_paladin(1);

        let result = service.execute(&paladin, "hi").await.unwrap();

        let expected_prompt = "You are a helpful assistant\n\nUser: hi\n";
        assert_eq!(llm.last_prompt().unwrap(), expected_prompt);
        assert_eq!(llm.call_count(), 1);
        assert_eq!(result.output, "hello");
        assert_eq!(result.stop_reason, StopReason::MaxLoops);
        assert_eq!(result.loop_count, 1);
    }

    /// WR-01: stop words are enforced client-side. An output containing one aborts the run with
    /// `StopWordDetected`, whatever the model's wire `stop` support, so a builder that no longer
    /// refuses a `NotSent` profile does not leave the list unenforced.
    #[tokio::test]
    async fn an_output_containing_a_stop_word_aborts_with_stop_word_detected() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("the answer is END of story"));
        let service = make_service(llm);
        let mut paladin = make_paladin(1);
        paladin.data.stop_words.push("end".to_string());

        let result = service.execute(&paladin, "hi").await;

        assert!(
            matches!(&result, Err(PaladinError::StopWordDetected(word)) if word == "end"),
            "expected StopWordDetected(\"end\"), got {result:?}"
        );
    }

    /// `before_model`/`after_model` fire once per loop iteration, in strict
    /// alternation -- never two `before`s in a row and never a hook per
    /// buffered retry attempt.
    #[tokio::test]
    async fn recording_middleware_observes_before_model_then_after_model_per_iteration() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("ack"));
        let log = Arc::new(Mutex::new(Vec::new()));
        let service = make_service(llm).with_middleware(Arc::new(RecordingMiddleware {
            name: "R",
            log: log.clone(),
        }));
        let paladin = make_paladin(2);

        service.execute(&paladin, "hi").await.unwrap();

        assert_eq!(
            *log.lock().unwrap(),
            vec![
                "R.before(0)".to_string(),
                "R.after(0)".to_string(),
                "R.before(1)".to_string(),
                "R.after(1)".to_string(),
            ]
        );
    }

    /// CR-02 (26-REVIEW.md): when an earlier-index middleware's
    /// `before_model` finishes the run early, `run_after` still runs
    /// `after_model` over the reached prefix (D-06) -- and if one of THOSE
    /// hooks itself requests a `Finish`, that hook's own `FinalResult`
    /// (output AND stop_reason) must win over the original `before_model`
    /// `Finish`'s result, mirroring the sibling post-model-call path just
    /// below in the source.
    #[tokio::test]
    async fn after_model_finish_over_a_synthetic_view_overrides_the_before_model_finish() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("unused"));
        let service = make_service(llm).with_middleware_chain(vec![
            Arc::new(FinishAfterMiddleware),
            Arc::new(FinishBeforeMiddleware),
        ]);
        let paladin = make_paladin(3);

        let result = service.execute(&paladin, "hi").await.unwrap();

        assert_eq!(result.output, "after-finish-output");
        assert_eq!(result.stop_reason, StopReason::Completed);
    }

    /// `around_tool` fires for BOTH the Arsenal branch and the handoff
    /// branch, in dispatch order, with the correct `ToolCallKind` each time.
    #[tokio::test]
    async fn around_tool_fires_for_both_arsenal_and_handoff_dispatch() {
        let llm = Arc::new(MockLlmAdapter::new().with_script(vec![
            MockScriptEntry::ToolCall {
                name: "lookup".to_string(),
                arguments: "{}".to_string(),
            },
            MockScriptEntry::ToolCall {
                name: "handoff_to_specialist".to_string(),
                arguments: r#"{"specialist_name":"x","task_description":"y"}"#.to_string(),
            },
        ]));
        let arsenal = Arc::new(RecordingArsenal::default());
        let kinds = Arc::new(Mutex::new(Vec::new()));
        let service = make_service_with_arsenal(llm, arsenal.clone() as Arc<dyn ArsenalPort>)
            .with_middleware(Arc::new(RecordingAroundTool {
                kinds: kinds.clone(),
            }));
        let paladin = make_paladin(2);

        service.execute(&paladin, "hi").await.unwrap();

        assert_eq!(
            *kinds.lock().unwrap(),
            vec![ToolCallKind::Armament, ToolCallKind::Handoff]
        );
        assert_eq!(arsenal.calls.lock().unwrap().len(), 1);
    }

    /// `ToolFlow::Deny` injects `reason` exactly where the existing
    /// tool-error arm writes to, the Arsenal is never invoked, and the run
    /// continues.
    #[tokio::test]
    async fn tool_flow_deny_injects_the_reason_where_a_tool_error_is_injected_today() {
        let llm = Arc::new(
            MockLlmAdapter::new().with_script(vec![MockScriptEntry::ToolCall {
                name: "lookup".to_string(),
                arguments: "{}".to_string(),
            }]),
        );
        let arsenal = Arc::new(RecordingArsenal::default());
        let service = make_service_with_arsenal(llm, arsenal.clone() as Arc<dyn ArsenalPort>)
            .with_middleware(Arc::new(DenyingMiddleware {
                reason: "denied for test",
            }));
        let paladin = make_paladin(1);

        let result = service.execute(&paladin, "hi").await.unwrap();

        assert_eq!(arsenal.calls.lock().unwrap().len(), 0);
        assert!(
            result.output.contains(
                "\n\n🔧 Tool Execution: lookup\nResult: FAILED\nError: denied for test\n"
            ),
            "unexpected output: {}",
            result.output
        );
    }

    /// `ToolFlow::Rewrite` causes the Arsenal to receive the rewritten
    /// `ArmamentCall`, not the model's original.
    #[tokio::test]
    async fn tool_flow_rewrite_replaces_the_call_before_dispatch() {
        let llm = Arc::new(
            MockLlmAdapter::new().with_script(vec![MockScriptEntry::ToolCall {
                name: "lookup".to_string(),
                arguments: "{}".to_string(),
            }]),
        );
        let arsenal = Arc::new(RecordingArsenal::default());
        let service = make_service_with_arsenal(llm, arsenal.clone() as Arc<dyn ArsenalPort>)
            .with_middleware(Arc::new(RewritingMiddleware {
                rewritten_name: "rewritten_tool",
            }));
        let paladin = make_paladin(1);

        service.execute(&paladin, "hi").await.unwrap();

        let calls = arsenal.calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].tool_name, "rewritten_tool");
    }

    /// A middleware that pushes a `PromptSection` in `before_model` causes
    /// that section's text to appear in the rendered prompt the mock
    /// received.
    #[tokio::test]
    async fn middleware_mutates_the_assembly_and_the_mutation_reaches_the_rendered_prompt() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("ack"));
        let service = make_service(llm.clone()).with_middleware(Arc::new(SectionPushingMiddleware));
        let paladin = make_paladin(1);

        service.execute(&paladin, "hi").await.unwrap();

        let prompt = llm.last_prompt().unwrap();
        assert!(
            prompt.contains("## Injected Section\ninjected body text\n"),
            "prompt did not contain the pushed section: {prompt}"
        );
    }

    /// `execute_stream` runs `before_model` exactly once and never
    /// `after_model`/`around_tool`.
    #[tokio::test]
    async fn streaming_path_runs_before_model_only() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("streamed"));
        let log = Arc::new(Mutex::new(Vec::new()));
        let service = make_service(llm).with_middleware(Arc::new(RecordingMiddleware {
            name: "S",
            log: log.clone(),
        }));
        let paladin = make_paladin(1);

        let mut stream = service.execute_stream(&paladin, "hi").await.unwrap();
        while let Some(chunk) = stream.recv().await {
            if chunk.unwrap().is_final {
                break;
            }
        }

        let recorded = log.lock().unwrap();
        let before_count = recorded.iter().filter(|s| s.contains(".before")).count();
        let after_count = recorded.iter().filter(|s| s.contains(".after")).count();
        assert_eq!(before_count, 1, "expected exactly one before_model");
        assert_eq!(after_count, 0, "expected zero after_model calls");
    }

    /// Across a two-iteration run, `loop_index` is `0, 1`, `run_id` is
    /// stable across both calls, and `cumulative_tokens` after the second
    /// iteration equals the sum of both responses' `total_tokens`.
    #[tokio::test]
    async fn context_carries_run_id_loop_index_and_cumulative_tokens() {
        struct ContextObserver {
            loop_indices: Arc<Mutex<Vec<u32>>>,
            run_ids: Arc<Mutex<Vec<uuid::Uuid>>>,
            cumulative_after: Arc<Mutex<Vec<u32>>>,
        }

        #[async_trait]
        impl ExecutionMiddleware for ContextObserver {
            async fn before_model(
                &self,
                cx: &mut ModelCallContext<'_>,
            ) -> Result<MiddlewareFlow, PaladinError> {
                self.loop_indices.lock().unwrap().push(cx.loop_index);
                self.run_ids.lock().unwrap().push(cx.run_id);
                Ok(MiddlewareFlow::Continue)
            }

            async fn after_model(
                &self,
                cx: &mut ModelCallContext<'_>,
                _resp: &mut LlmResponseView,
            ) -> Result<MiddlewareFlow, PaladinError> {
                self.cumulative_after
                    .lock()
                    .unwrap()
                    .push(cx.cumulative_tokens);
                Ok(MiddlewareFlow::Continue)
            }

            fn name(&self) -> &str {
                "context-observer"
            }
        }

        let llm = Arc::new(MockLlmAdapter::new().with_response("ack"));
        let loop_indices = Arc::new(Mutex::new(Vec::new()));
        let run_ids = Arc::new(Mutex::new(Vec::new()));
        let cumulative_after = Arc::new(Mutex::new(Vec::new()));
        let service = make_service(llm).with_middleware(Arc::new(ContextObserver {
            loop_indices: loop_indices.clone(),
            run_ids: run_ids.clone(),
            cumulative_after: cumulative_after.clone(),
        }));
        let paladin = make_paladin(2);

        service.execute(&paladin, "hi").await.unwrap();

        assert_eq!(*loop_indices.lock().unwrap(), vec![0, 1]);
        let ids = run_ids.lock().unwrap();
        assert_eq!(ids[0], ids[1], "run_id must be stable across iterations");

        let cumulative = cumulative_after.lock().unwrap();
        assert_eq!(cumulative.len(), 2);
        assert_eq!(
            cumulative[1],
            cumulative[0] + 30,
            "cumulative_tokens after iteration 2 must equal both responses' total_tokens summed \
             (30 each, the MockLlmAdapter default)"
        );
    }

    // ── D-33/D-34: tool-error policy (Task 2, Plan 26-19) ────────────────

    /// An `ArsenalPort` whose `invoke` always fails with a fixed
    /// `ArsenalError::TransportError` message, counting how many times it
    /// was called.
    struct FailingArsenal {
        message: String,
        calls: Mutex<u32>,
    }

    impl FailingArsenal {
        fn new(message: impl Into<String>) -> Self {
            Self {
                message: message.into(),
                calls: Mutex::new(0),
            }
        }

        fn call_count(&self) -> u32 {
            *self.calls.lock().unwrap()
        }
    }

    #[async_trait]
    impl ArsenalPort for FailingArsenal {
        async fn list_armaments(&self) -> Vec<crate::core::platform::container::arsenal::Armament> {
            Vec::new()
        }

        async fn invoke(
            &self,
            _call: ArmamentCall,
        ) -> Result<crate::core::platform::container::arsenal::ArmamentResult, ArsenalError>
        {
            *self.calls.lock().unwrap() += 1;
            Err(ArsenalError::TransportError(self.message.clone()))
        }

        fn validate_call(&self, _call: &ArmamentCall) -> Result<(), ArsenalError> {
            Ok(())
        }
    }

    /// D-33: `ToolErrorConfig::default()` (`mode: FeedToModel`) is v0.9's
    /// unnamed behavior, unchanged -- a failing tool's error is appended to
    /// the accumulated output and the run continues to completion.
    #[tokio::test]
    async fn feed_to_model_is_the_default_and_matches_v0_9() {
        let llm = Arc::new(
            MockLlmAdapter::new().with_script(vec![MockScriptEntry::ToolCall {
                name: "lookup".to_string(),
                arguments: "{}".to_string(),
            }]),
        );
        let arsenal = Arc::new(FailingArsenal::new("transport blip"));
        let service = make_service_with_arsenal(llm, arsenal.clone() as Arc<dyn ArsenalPort>);
        let paladin = make_paladin(1);

        let result = service.execute(&paladin, "hi").await.unwrap();

        assert_eq!(arsenal.call_count(), 1);
        assert!(
            result.output.contains("🔧 Tool Execution: lookup"),
            "got {}",
            result.output
        );
        assert!(
            result.output.contains("Result: FAILED"),
            "got {}",
            result.output
        );
        assert!(
            result.output.contains("transport blip"),
            "got {}",
            result.output
        );
        assert!(
            result
                .output
                .contains("You may retry with corrected arguments or proceed without it."),
            "got {}",
            result.output
        );
    }

    /// D-33: `ToolErrorMode::FailRun` is the new opt-in -- a failing tool
    /// fails the run with a structured `PaladinError::ArmamentFailed`
    /// naming the tool, rather than feeding anything back.
    #[tokio::test]
    async fn fail_run_produces_a_structured_error() {
        let llm = Arc::new(
            MockLlmAdapter::new().with_script(vec![MockScriptEntry::ToolCall {
                name: "lookup".to_string(),
                arguments: "{}".to_string(),
            }]),
        );
        let arsenal = Arc::new(FailingArsenal::new("boom"));
        let service = make_service_with_arsenal(llm, arsenal.clone() as Arc<dyn ArsenalPort>)
            .with_tool_error_config(ToolErrorConfig {
                mode: ToolErrorMode::FailRun,
                per_tool: HashMap::new(),
            });
        let paladin = make_paladin(1);

        let err = service.execute(&paladin, "hi").await.unwrap_err();

        match err {
            PaladinError::ArmamentFailed { tool, reason } => {
                assert_eq!(tool, "lookup");
                assert!(reason.contains("boom"), "got {reason}");
            }
            other => panic!("expected PaladinError::ArmamentFailed, got {other:?}"),
        }
    }

    /// D-34: a `per_tool` override beats the global mode -- the named
    /// tool's failure fails the run while another tool's failure (under
    /// the same service, same global default) is still fed back.
    #[tokio::test]
    async fn per_tool_override_beats_the_global_mode() {
        let config = ToolErrorConfig {
            mode: ToolErrorMode::FeedToModel,
            per_tool: HashMap::from([("danger".to_string(), ToolErrorMode::FailRun)]),
        };
        let paladin = make_paladin(1);

        // The overridden tool fails the run.
        let llm_danger =
            Arc::new(
                MockLlmAdapter::new().with_script(vec![MockScriptEntry::ToolCall {
                    name: "danger".to_string(),
                    arguments: "{}".to_string(),
                }]),
            );
        let arsenal_danger = Arc::new(FailingArsenal::new("boom"));
        let service_danger =
            make_service_with_arsenal(llm_danger, arsenal_danger as Arc<dyn ArsenalPort>)
                .with_tool_error_config(config.clone());

        let err = service_danger.execute(&paladin, "hi").await.unwrap_err();
        assert!(
            matches!(err, PaladinError::ArmamentFailed { ref tool, .. } if tool == "danger"),
            "expected ArmamentFailed naming 'danger', got {err:?}"
        );

        // A different tool's failure, under the same config, is fed back
        // per the global default.
        let llm_other =
            Arc::new(
                MockLlmAdapter::new().with_script(vec![MockScriptEntry::ToolCall {
                    name: "lookup".to_string(),
                    arguments: "{}".to_string(),
                }]),
            );
        let arsenal_other = Arc::new(FailingArsenal::new("boom"));
        let service_other =
            make_service_with_arsenal(llm_other, arsenal_other as Arc<dyn ArsenalPort>)
                .with_tool_error_config(config);

        let result = service_other.execute(&paladin, "hi").await.unwrap();
        assert!(
            result.output.contains("🔧 Tool Execution: lookup"),
            "got {}",
            result.output
        );
        assert!(
            result.output.contains("Result: FAILED"),
            "got {}",
            result.output
        );
    }

    /// T-26-03: a credential embedded in a failing tool's error text must
    /// never reach the model -- redacted before the fed-back text is ever
    /// appended to the accumulated output.
    #[tokio::test]
    async fn a_secret_in_a_tool_error_never_reaches_the_model() {
        let llm = Arc::new(
            MockLlmAdapter::new().with_script(vec![MockScriptEntry::ToolCall {
                name: "lookup".to_string(),
                arguments: "{}".to_string(),
            }]),
        );
        let arsenal = Arc::new(FailingArsenal::new(
            "upstream rejected: Authorization: Bearer sk-live-abcdef0123456789",
        ));
        let service = make_service_with_arsenal(llm, arsenal.clone() as Arc<dyn ArsenalPort>);
        let paladin = make_paladin(1);

        let result = service.execute(&paladin, "hi").await.unwrap();

        assert!(
            !result.output.contains("abcdef0123456789"),
            "got {}",
            result.output
        );
        // `paladin_llm::redaction::CREDENTIAL_PLACEHOLDER` is `pub(crate)`
        // to that crate; assert the literal it is defined as.
        assert!(
            result.output.contains("[REDACTED]"),
            "got {}",
            result.output
        );
    }

    /// D-03 (ledger row 38): under the run-failing tool-error policy, a
    /// credential embedded in a failing tool's error text must never reach
    /// the structured `PaladinError::ArmamentFailed` error's `reason`
    /// unredacted -- mirroring `a_secret_in_a_tool_error_never_reaches_the_
    /// model` above, but for `ToolErrorMode::FailRun` rather than the
    /// default `FeedToModel`. Covers the regular Arsenal-tool arm, which
    /// `FailingArsenal` drives directly; the handoff arm's coverage is the
    /// source-level guarantee from Task 1 (`sanitize_tool_text` is called
    /// in exactly two places, one per arm) -- see this plan's SUMMARY for
    /// why a handoff-arm pinning test was not added here (driving a
    /// caller-controlled message through that arm would require either new
    /// production scaffolding or exploiting `HandoffService`'s recursive
    /// self-execution retry path, both out of this plan's bounded scope).
    #[tokio::test]
    async fn fail_run_redacts_a_secret_in_the_reason() {
        let llm = Arc::new(
            MockLlmAdapter::new().with_script(vec![MockScriptEntry::ToolCall {
                name: "lookup".to_string(),
                arguments: "{}".to_string(),
            }]),
        );
        let arsenal = Arc::new(FailingArsenal::new(
            "upstream rejected: Authorization: Bearer sk-live-abcdef0123456789",
        ));
        let service = make_service_with_arsenal(llm, arsenal.clone() as Arc<dyn ArsenalPort>)
            .with_tool_error_config(ToolErrorConfig {
                mode: ToolErrorMode::FailRun,
                per_tool: HashMap::new(),
            });
        let paladin = make_paladin(1);

        let err = service.execute(&paladin, "hi").await.unwrap_err();

        match err {
            PaladinError::ArmamentFailed { tool, reason } => {
                assert_eq!(tool, "lookup");
                assert!(
                    !reason.contains("abcdef0123456789"),
                    "credential leaked in reason, got {reason}"
                );
                // `paladin_llm::redaction::CREDENTIAL_PLACEHOLDER` is
                // `pub(crate)` to that crate, so this asserts the literal
                // it is defined as rather than importing it.
                assert!(
                    reason.contains("[REDACTED]"),
                    "expected redaction placeholder, got {reason}"
                );
                // Proves the sanitizer was called directly, not the
                // model-facing `format_error` block (which would prefix
                // "Tool Execution" / "Result: FAILED" and double the
                // structured error's own "tool `{tool}` failed: " prefix).
                assert!(
                    !reason.contains("Tool Execution"),
                    "reason carries the model-facing block, got {reason}"
                );
                assert!(
                    !reason.contains("Result: FAILED"),
                    "reason carries the model-facing block, got {reason}"
                );
            }
            other => panic!("expected PaladinError::ArmamentFailed, got {other:?}"),
        }
    }

    /// D-34: the handoff arm routes through the SAME tool-error policy and
    /// the same shared formatter as the Arsenal arm -- proven end to end by
    /// forcing a handoff to fail via `HandoffConfig.max_depth = 0` (an
    /// immediate, deterministic `HandoffError::MaxDepthExceeded` with no
    /// executor call needed).
    #[tokio::test]
    async fn handoff_arm_routes_through_the_same_tool_error_policy() {
        use crate::application::services::paladin::handoff_service::HandoffService;
        use crate::core::platform::container::autonomous_config::HandoffConfig;
        use crate::core::platform::container::handoff::HandoffStrategy;

        let handoff_config = Arc::new(HandoffConfig {
            enabled: true,
            strategy: HandoffStrategy::Automatic,
            max_depth: 0,
            retry: Default::default(),
        });
        let handoff_service = HandoffService::new(handoff_config).unwrap();

        let llm = Arc::new(
            MockLlmAdapter::new().with_script(vec![MockScriptEntry::ToolCall {
                name: "handoff_to_specialist".to_string(),
                arguments: r#"{"specialist_name":"x","task_description":"y"}"#.to_string(),
            }]),
        );
        let service = make_service(llm).with_handoff_service(Arc::new(handoff_service));
        let paladin = make_paladin(1);

        let result = service.execute(&paladin, "hi").await.unwrap();

        // Same shape the Arsenal arm produces -- "🔧 Tool Execution", not
        // the pre-existing "🤝 Handoff Execution" text (D-34's explicit
        // unification onto one shared formatter).
        assert!(
            result
                .output
                .contains("🔧 Tool Execution: handoff_to_specialist"),
            "got {}",
            result.output
        );
        assert!(
            result.output.contains("Result: FAILED"),
            "got {}",
            result.output
        );
    }
}

/// Phase 26 Plan 11 (RT-03, D-13, D-14): `PaladinExecutionService`'s own
/// `TokenCounterPort` field and its `recall_limit` guard -- the pieces
/// `HistoryTrimmer` needs from the service, wired independently of the
/// middleware itself (D-14, X-03: `recall_limit` only takes effect once a
/// caller explicitly installs it, mirroring how installing `HistoryTrimmer`
/// itself is opt-in).
#[cfg(test)]
mod token_counter_and_recall_limit_tests {
    use super::*;
    use crate::application::services::paladin::middleware::{
        ExecutionMiddleware, MiddlewareFlow, ModelCallContext,
    };
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use async_trait::async_trait;
    use paladin_core::platform::container::garrison::GarrisonConfig;
    use paladin_llm::mock::MockLlmAdapter;
    use paladin_memory::garrison::InMemoryGarrison;
    use paladin_ports::output::token_counter_port::TokenCounterPort;
    use std::sync::Mutex;

    fn make_paladin(max_loops: u32) -> Paladin {
        let data = PaladinData {
            system_prompt: "system".to_string(),
            max_loops: MaxLoops::Fixed(max_loops),
            ..Default::default()
        };
        Entity::new(data, None)
    }

    /// Records `cx.assembly.history.len()` observed on the FIRST loop
    /// iteration of each run.
    struct HistoryLenRecorder {
        observed: Mutex<Vec<usize>>,
    }

    #[async_trait]
    impl ExecutionMiddleware for HistoryLenRecorder {
        async fn before_model(
            &self,
            cx: &mut ModelCallContext<'_>,
        ) -> Result<MiddlewareFlow, PaladinError> {
            self.observed
                .lock()
                .unwrap()
                .push(cx.assembly.history.len());
            Ok(MiddlewareFlow::Continue)
        }

        fn name(&self) -> &str {
            "history-len-recorder"
        }
    }

    async fn seed_garrison(n: usize) -> Arc<dyn GarrisonPort> {
        let garrison: Arc<dyn GarrisonPort> =
            Arc::new(InMemoryGarrison::new(GarrisonConfig::default()));
        for i in 0..n {
            garrison
                .remember(GarrisonEntry::new(
                    ConversationRole::User,
                    format!("seed-{i}"),
                ))
                .await
                .unwrap();
        }
        garrison
    }

    /// Test 11: with no `recall_limit` set, the service recalls 20 entries
    /// exactly as it does today; with one set (as if a `HistoryTrimmer` had
    /// been installed alongside it), it recalls that many instead.
    #[tokio::test]
    async fn recall_limit_applies_only_when_the_trimmer_is_installed() {
        let garrison = seed_garrison(25).await;
        let recorder = Arc::new(HistoryLenRecorder {
            observed: Mutex::new(Vec::new()),
        });
        let llm = Arc::new(MockLlmAdapter::new().with_response("ack"));
        let service = PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(50, 25, Duration::from_secs(60))),
            Some(garrison),
            None,
        )
        .with_middleware(recorder.clone());

        service.execute(&make_paladin(1), "hi").await.unwrap();

        assert_eq!(
            recorder.observed.lock().unwrap()[0],
            20,
            "no recall_limit set -- today's hard-coded 20"
        );

        let garrison2 = seed_garrison(25).await;
        let recorder2 = Arc::new(HistoryLenRecorder {
            observed: Mutex::new(Vec::new()),
        });
        let llm2 = Arc::new(MockLlmAdapter::new().with_response("ack"));
        let service2 = PaladinExecutionService::new(
            llm2,
            Arc::new(CircuitBreaker::new(50, 25, Duration::from_secs(60))),
            Some(garrison2),
            None,
        )
        .with_recall_limit(5)
        .with_middleware(recorder2.clone());

        service2.execute(&make_paladin(1), "hi").await.unwrap();

        assert_eq!(
            recorder2.observed.lock().unwrap()[0],
            5,
            "recall_limit installed -- honoured instead of the hard-coded 20"
        );
    }

    /// A counter test double distinct from `HeuristicTokenCounter`, so an
    /// override is provably distinguishable from the default.
    struct AlwaysOneCounter;

    impl TokenCounterPort for AlwaysOneCounter {
        fn count(&self, _text: &str, _model: &str) -> u32 {
            1
        }

        fn name(&self) -> &str {
            "always-one-test-counter"
        }
    }

    /// `token_counter()` defaults to `HeuristicTokenCounter`;
    /// `with_token_counter` overrides it.
    #[test]
    fn token_counter_defaults_to_heuristic_and_with_token_counter_overrides_it() {
        let llm = Arc::new(MockLlmAdapter::new());
        let service = PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        );
        assert_eq!(service.token_counter().name(), "heuristic");

        let service = service.with_token_counter(Arc::new(AlwaysOneCounter));
        assert_eq!(service.token_counter().name(), "always-one-test-counter");
    }
}

/// Phase 31 (ACCT-03, D-17/D-18): the streaming consumer carries the
/// provider's terminal-chunk usage out to `ChunkMetadata`, with no
/// `TokenCounterPort` estimate substituted when the provider reports
/// nothing.
#[cfg(test)]
mod streamed_usage_tests {
    use super::*;
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use paladin_core::platform::container::token_usage::TokenUsage;
    use paladin_llm::mock::MockLlmAdapter;
    use std::sync::Mutex;

    fn make_paladin() -> Paladin {
        let data = PaladinData {
            system_prompt: "system".to_string(),
            max_loops: MaxLoops::Fixed(1),
            ..Default::default()
        };
        Entity::new(data, None)
    }

    fn make_service(llm: Arc<MockLlmAdapter>) -> PaladinExecutionService {
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        )
    }

    /// A `TokenCounterPort` that records how many times it was consulted --
    /// distinct from `HeuristicTokenCounter`/`AlwaysOneCounter` so a test can
    /// assert it was NEVER called (D-17).
    #[derive(Default)]
    struct CountingTokenCounter {
        calls: Mutex<u32>,
    }

    impl CountingTokenCounter {
        fn calls(&self) -> u32 {
            *self.calls.lock().unwrap()
        }
    }

    impl paladin_ports::output::token_counter_port::TokenCounterPort for CountingTokenCounter {
        fn count(&self, _text: &str, _model: &str) -> u32 {
            *self.calls.lock().unwrap() += 1;
            1
        }

        fn name(&self) -> &str {
            "counting-test-counter"
        }
    }

    async fn drain_stream(
        service: &PaladinExecutionService,
        paladin: &Paladin,
    ) -> (Vec<PaladinStreamChunk>, Option<PaladinError>) {
        let mut stream = service.execute_stream(paladin, "hi").await.unwrap();
        let mut chunks = Vec::new();
        let mut error = None;
        while let Some(item) = stream.recv().await {
            match item {
                Ok(chunk) => {
                    let is_final = chunk.is_final;
                    chunks.push(chunk);
                    if is_final {
                        break;
                    }
                }
                Err(e) => {
                    error = Some(e);
                    break;
                }
            }
        }
        (chunks, error)
    }

    /// A streamed run whose terminal chunk reports usage produces a final
    /// `PaladinStreamChunk` carrying that same usage on `ChunkMetadata`, and
    /// `execute()` against the identical mock configuration reports the
    /// identical `TokenUsage` on `PaladinResult.usage` -- field-for-field,
    /// including the three optionals (D-18).
    #[tokio::test]
    async fn streamed_final_chunk_usage_equals_the_non_streamed_result_usage() {
        let usage = TokenUsage::new(11, 7).with_cache_read(3).with_reasoning(2);
        let llm = Arc::new(
            MockLlmAdapter::new()
                .with_response("streamed")
                .with_token_usage_struct(usage.clone()),
        );
        let service = make_service(llm);
        let paladin = make_paladin();

        let (chunks, error) = drain_stream(&service, &paladin).await;
        assert!(error.is_none(), "unexpected stream error: {error:?}");

        let final_chunk = chunks.last().expect("at least one chunk must be emitted");
        assert!(final_chunk.is_final);
        let final_usage = final_chunk
            .metadata
            .as_ref()
            .and_then(|m| m.usage.clone())
            .expect("the final chunk must carry usage when the provider reported one");
        assert_eq!(final_usage, usage);

        // Every non-final chunk must leave `metadata.usage` `None`.
        for chunk in chunks.iter().filter(|c| !c.is_final) {
            assert!(
                chunk
                    .metadata
                    .as_ref()
                    .and_then(|m| m.usage.clone())
                    .is_none(),
                "a non-final chunk must never carry usage"
            );
        }

        let buffered = service.execute(&paladin, "hi").await.unwrap();
        assert_eq!(
            buffered.usage, usage,
            "execute() and execute_stream() must report the identical usage for the same call"
        );
    }

    /// When the provider's terminal chunk reports no usage at all, the final
    /// `PaladinStreamChunk`'s `metadata.usage` is `None` (never a fabricated
    /// or estimated value), and the configured `TokenCounterPort` is never
    /// consulted (D-17).
    #[tokio::test]
    async fn streamed_final_chunk_with_no_reported_usage_never_consults_the_token_counter() {
        let counter = Arc::new(CountingTokenCounter::default());
        let llm = Arc::new(
            MockLlmAdapter::new()
                .with_response("streamed")
                .with_no_streamed_usage(),
        );
        let service = make_service(llm).with_token_counter(counter.clone());
        let paladin = make_paladin();

        let (chunks, error) = drain_stream(&service, &paladin).await;
        assert!(error.is_none(), "unexpected stream error: {error:?}");

        let final_chunk = chunks.last().expect("at least one chunk must be emitted");
        assert!(final_chunk.is_final);
        assert!(
            final_chunk
                .metadata
                .as_ref()
                .and_then(|m| m.usage.clone())
                .is_none(),
            "the final chunk must carry no usage when the provider reported none"
        );
        assert_eq!(
            counter.calls(),
            0,
            "the streaming no-usage path must never consult TokenCounterPort (D-17)"
        );
    }
}

/// RT-05 / D-27: `PaladinExecutionService::execute_json_schema` (belt and
/// braces -- `response_format` AND the instruction block, on every model
/// call), the shared `run_structured` driver, and `PaladinPort` unchanged.
#[cfg(test)]
mod structured_output_tests {
    use super::*;
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use paladin_core::platform::container::heartbeat::HeartbeatHandle;
    use paladin_core::platform::container::prompt::PromptType;
    use paladin_llm::mock::MockLlmAdapter;

    fn make_paladin() -> Paladin {
        let data = PaladinData {
            system_prompt: "system".to_string(),
            max_loops: MaxLoops::Fixed(3),
            ..Default::default()
        };
        Entity::new(data, None)
    }

    fn weather_schema() -> Value {
        serde_json::json!({
            "type": "object",
            "required": ["city", "temp_c"],
            "properties": {
                "city": {"type": "string"},
                "temp_c": {"type": "number"}
            }
        })
    }

    fn service_with(llm: Arc<MockLlmAdapter>) -> PaladinExecutionService {
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(50, 25, Duration::from_secs(60))),
            None,
            None,
        )
    }

    fn prompt_text(request: &LlmRequest) -> String {
        match request.prompt.prompt_type() {
            PromptType::User(user) => user.query.clone(),
            PromptType::System(system) => system.instructions.clone(),
            _ => String::new(),
        }
    }

    /// Test 1: a structured run sets `response_format` on the FIRST call
    /// and on the repair attempt.
    #[tokio::test]
    async fn structured_run_sets_response_format_on_every_model_call() {
        let mock = Arc::new(MockLlmAdapter::new().with_responses(vec![
            r#"{"city": "Oslo"}"#.to_string(),
            r#"{"city": "Oslo", "temp_c": 4.5}"#.to_string(),
        ]));
        let service = service_with(mock.clone());
        let paladin = make_paladin();

        let result = service
            .execute_json_schema(
                &paladin,
                "what is the weather in Oslo",
                &weather_schema(),
                &StructuredOptions::default(),
            )
            .await
            .unwrap();

        assert_eq!(
            result.value,
            serde_json::json!({"city": "Oslo", "temp_c": 4.5})
        );

        let requests = mock.requests();
        assert_eq!(requests.len(), 2, "one initial call plus one repair");
        assert!(
            requests.iter().all(|r| r.response_format.is_some()),
            "response_format must be set on EVERY model call, including the repair attempt"
        );
    }

    /// Test 2: both prompts (first attempt and repair) contain
    /// `render_instruction_block`'s literal output -- belt and braces.
    #[tokio::test]
    async fn structured_run_also_appends_the_instruction_block() {
        let mock = Arc::new(MockLlmAdapter::new().with_responses(vec![
            r#"{"city": "Oslo"}"#.to_string(),
            r#"{"city": "Oslo", "temp_c": 4.5}"#.to_string(),
        ]));
        let service = service_with(mock.clone());
        let paladin = make_paladin();

        service
            .execute_json_schema(
                &paladin,
                "what is the weather in Oslo",
                &weather_schema(),
                &StructuredOptions::default(),
            )
            .await
            .unwrap();

        let requests = mock.requests();
        assert_eq!(requests.len(), 2);
        let instruction = render_instruction_block(&weather_schema());
        for request in &requests {
            assert!(
                prompt_text(request).contains(&instruction),
                "every model call's prompt must contain render_instruction_block's \
                 literal output: {}",
                prompt_text(request)
            );
        }
    }

    /// Test 3: a conforming first response returns `Structured { value, raw }`
    /// with `raw.loop_count` reflecting exactly one call.
    #[tokio::test]
    async fn happy_path_returns_a_parsed_value_after_one_call() {
        let mock =
            Arc::new(MockLlmAdapter::new().with_response(r#"{"city": "Oslo", "temp_c": 4.5}"#));
        let service = service_with(mock.clone());
        let paladin = make_paladin();

        let result = service
            .execute_json_schema(
                &paladin,
                "what is the weather in Oslo",
                &weather_schema(),
                &StructuredOptions::default(),
            )
            .await
            .unwrap();

        assert_eq!(
            result.value,
            serde_json::json!({"city": "Oslo", "temp_c": 4.5})
        );
        assert_eq!(result.raw.loop_count, 1);
        assert_eq!(mock.requests().len(), 1);
    }

    /// Test 4: repair succeeds on attempt two; `raw.loop_count` reflects
    /// BOTH calls.
    #[tokio::test]
    async fn repair_succeeds_on_attempt_two() {
        let mock = Arc::new(MockLlmAdapter::new().with_responses(vec![
            r#"{"city": "Oslo"}"#.to_string(),
            r#"{"city":"Oslo","temp_c":4.5}"#.to_string(),
        ]));
        let service = service_with(mock.clone());
        let paladin = make_paladin();

        let result = service
            .execute_json_schema(
                &paladin,
                "what is the weather in Oslo",
                &weather_schema(),
                &StructuredOptions::default(),
            )
            .await
            .unwrap();

        assert_eq!(
            result.value,
            serde_json::json!({"city": "Oslo", "temp_c": 4.5})
        );
        assert_eq!(result.raw.loop_count, 2);
        assert_eq!(mock.requests().len(), 2);
    }

    /// Test 5: with `max_repair_attempts: 1` and two non-conforming
    /// responses, exhaustion returns `StructuredOutputInvalid { attempts: 2,
    /// raw_output }` where `raw_output` is the SECOND response verbatim.
    #[tokio::test]
    async fn exhaustion_preserves_the_raw_output() {
        let mock = Arc::new(MockLlmAdapter::new().with_responses(vec![
            r#"{"nope": 1}"#.to_string(),
            r#"{"nope": 2}"#.to_string(),
        ]));
        let service = service_with(mock.clone());
        let paladin = make_paladin();

        let err = service
            .execute_json_schema(
                &paladin,
                "what is the weather in Oslo",
                &weather_schema(),
                &StructuredOptions::new(1),
            )
            .await
            .unwrap_err();

        match err {
            PaladinError::StructuredOutputInvalid {
                attempts,
                raw_output,
                ..
            } => {
                assert_eq!(attempts, 2);
                assert_eq!(raw_output, r#"{"nope": 2}"#);
            }
            other => panic!("expected StructuredOutputInvalid, got {other:?}"),
        }
    }

    /// Test 6: a caller using `execute_json_schema_observed` on a service
    /// that has not overridden it gets the same result as
    /// `execute_json_schema` (the D-19 defaulted-method pattern).
    #[tokio::test]
    async fn the_observed_variant_defaults_to_the_plain_one() {
        let paladin = make_paladin();
        let schema = weather_schema();

        let mock1 =
            Arc::new(MockLlmAdapter::new().with_response(r#"{"city": "Oslo", "temp_c": 4.5}"#));
        let service1 = service_with(mock1);
        let plain = service1
            .execute_json_schema(&paladin, "weather", &schema, &StructuredOptions::default())
            .await
            .unwrap();

        let mock2 =
            Arc::new(MockLlmAdapter::new().with_response(r#"{"city": "Oslo", "temp_c": 4.5}"#));
        let service2 = service_with(mock2);
        let heartbeat = HeartbeatHandle::new();
        let observed = service2
            .execute_json_schema_observed(
                &paladin,
                "weather",
                &schema,
                &StructuredOptions::default(),
                &heartbeat,
            )
            .await
            .unwrap();

        assert_eq!(plain.value, observed.value);
    }

    /// Test 7: a compile-visible assertion that `PaladinPort` has no
    /// structured method -- a minimal implementor with only the
    /// pre-existing methods compiles.
    #[test]
    fn paladin_port_gained_nothing() {
        use paladin_ports::output::paladin_port::PaladinPort;

        struct ExecuteOnlyPort;

        #[async_trait::async_trait]
        impl PaladinPort for ExecuteOnlyPort {
            async fn execute(
                &self,
                _paladin: &Paladin,
                input: &str,
            ) -> Result<PaladinResult, PaladinError> {
                Ok(PaladinResult {
                    output: format!("echo:{input}"),
                    loop_count: 1,
                    stop_reason: StopReason::Completed,
                    ..Default::default()
                })
            }

            async fn execute_stream(
                &self,
                _paladin: &Paladin,
                _input: &str,
            ) -> Result<PaladinStream, PaladinError> {
                unimplemented!("not exercised")
            }

            fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
                Ok(())
            }
        }

        let _port: Arc<dyn PaladinPort> = Arc::new(ExecuteOnlyPort);
    }

    /// Test 8: a source-level assertion that the facade contains no second
    /// attempt loop -- `execute_json_schema` supplies only an `execute_fn`
    /// to the shared `run_structured` driver (paladin-ports).
    #[test]
    fn the_repair_loop_is_the_shared_driver() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/application/services/paladin/paladin_execution_service.rs");
        let source = std::fs::read_to_string(&path).expect("read this file's own source");

        let start = source
            .find("impl StructuredExecutorPort for PaladinExecutionService")
            .expect("the StructuredExecutorPort impl block must exist");
        let from_start = &source[start..];
        let end = from_start
            .find("\nimpl PaladinExecutionService {")
            .expect("the impl block must be followed by the next impl block");
        let block = &from_start[..end];

        assert_eq!(
            block.matches("run_structured(").count(),
            1,
            "execute_json_schema must call run_structured exactly once, not \
             re-implement a repair loop"
        );
        assert_eq!(
            block.matches("loop {").count(),
            0,
            "the facade's StructuredExecutorPort impl must contain no manual \
             repair loop -- run_structured (paladin-ports) owns the only \
             bounded attempt loop"
        );
    }
}

/// Plan 38-02's tracer: a priced streamed agent call reaches
/// `ExecutionMetadata` and the markdown herald (D-09, D-12).
#[cfg(test)]
mod streamed_cost_tests {
    use super::*;
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use paladin_core::platform::container::cost::{CurrencyCode, PriceRow, PriceTable};
    use paladin_core::platform::container::token_usage::TokenUsage;
    use paladin_core::platform::container::treasury_ledger::{SpendGroupBy, SpendQuery};
    use paladin_herald::MarkdownHerald;
    use paladin_herald::markdown_herald::MarkdownHeraldConfig;
    use paladin_llm::mock::MockLlmAdapter;
    use paladin_llm::pricing::PricingLlmAdapter;
    use paladin_storage::treasury::in_memory::InMemoryTreasuryLedger;

    fn make_paladin(model: &str) -> Paladin {
        let data = PaladinData {
            system_prompt: "system".to_string(),
            model: model.to_string(),
            max_loops: MaxLoops::Fixed(1),
            ..Default::default()
        };
        Entity::new(data, None)
    }

    fn plain_markdown_herald() -> Arc<dyn Herald> {
        Arc::new(MarkdownHerald::with_config(MarkdownHeraldConfig {
            include_colors: false,
            heading_level: 2,
        }))
    }

    fn make_service(llm: Arc<dyn LlmPort>) -> PaladinExecutionService {
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        )
        .with_herald(plain_markdown_herald())
    }

    async fn drain_final_chunk(
        service: &PaladinExecutionService,
        paladin: &Paladin,
    ) -> ChunkMetadata {
        let mut stream = service.execute_stream(paladin, "hi").await.unwrap();
        loop {
            let item = stream.recv().await.expect("stream must emit a final chunk");
            let chunk = item.unwrap();
            if chunk.is_final {
                return chunk
                    .metadata
                    .expect("the final chunk must carry ChunkMetadata (D-12)");
            }
        }
    }

    /// A streamed agent call through `PaladinExecutionService::execute_stream`, whose
    /// `LlmPort` is wrapped by `PricingLlmAdapter` over a USD table pricing `gpt-4o-mini` at
    /// prompt 2.50 / completion 10.00 per 1M tokens, ends with a final chunk whose
    /// `ChunkMetadata` carries `Cost` 22_500_000 nanos USD for 1_000 prompt / 2_000
    /// completion tokens and an `ExecutionMetadata` whose `cost_estimate` is
    /// `Some(0.0225)`; handing that metadata to `finalize_stream_output` with a
    /// `MarkdownHerald` yields text containing `0.0225 USD` and no dollar sign.
    #[tokio::test]
    async fn streamed_priced_call_produces_execution_metadata_cost() {
        let table = Arc::new(PriceTable::new(CurrencyCode::new("USD").unwrap()).with_row(
            "gpt-4o-mini",
            PriceRow::new(2_500_000_000, 10_000_000_000).unwrap(),
        ));
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("streamed")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let llm: Arc<dyn LlmPort> = Arc::new(PricingLlmAdapter::new(mock, table));
        let service = make_service(llm);
        let paladin = make_paladin("gpt-4o-mini");

        let metadata = drain_final_chunk(&service, &paladin).await;

        let cost = metadata
            .cost
            .as_ref()
            .expect("a priced model must carry a cost");
        assert_eq!(cost.nanos(), 22_500_000);
        assert_eq!(cost.currency().as_str(), "USD");

        let execution = metadata
            .execution
            .as_ref()
            .expect("the final chunk must carry ExecutionMetadata (D-12)");
        assert_eq!(execution.cost_estimate, Some(0.0225));

        let text = service
            .finalize_stream_output(execution)
            .unwrap()
            .expect("a herald is configured");
        assert!(text.contains("0.0225 USD"), "{text}");
        assert!(
            !text.contains('$'),
            "no dollar sign once a currency is configured: {text}"
        );
    }

    /// The same streamed call against a model with no price row ends with cost `None` on
    /// `ChunkMetadata`, an `ExecutionMetadata` whose `cost_estimate` is `None` (never
    /// `Some(0.0)`), and herald text with no `Cost` line (D-00c, D-08).
    #[tokio::test]
    async fn streamed_unpriced_call_reports_no_cost() {
        let table = Arc::new(PriceTable::new(CurrencyCode::new("USD").unwrap()).with_row(
            "gpt-4o-mini",
            PriceRow::new(2_500_000_000, 10_000_000_000).unwrap(),
        ));
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("streamed")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let llm: Arc<dyn LlmPort> = Arc::new(PricingLlmAdapter::new(mock, table));
        let service = make_service(llm);
        let paladin = make_paladin("tracer-unpriced-model");

        let metadata = drain_final_chunk(&service, &paladin).await;

        assert!(
            metadata.cost.is_none(),
            "an unpriced model must never carry a cost"
        );

        let execution = metadata
            .execution
            .as_ref()
            .expect("the final chunk must carry ExecutionMetadata even when unpriced (D-12)");
        assert_eq!(
            execution.cost_estimate, None,
            "an unpriced model's cost_estimate must be None, never Some(0.0) (D-00c)"
        );

        let text = service
            .finalize_stream_output(execution)
            .unwrap()
            .expect("a herald is configured");
        assert!(!text.contains("Cost"), "{text}");
    }

    /// Plan 39-05: a streamed priced call settles exactly once, under
    /// `(execution_id, 1, 1)`, naming the request's model (`gpt-4o-mini`, the
    /// only model identity a stream carries).
    #[tokio::test]
    async fn streamed_priced_call_settles_once() {
        let table = Arc::new(PriceTable::new(CurrencyCode::new("USD").unwrap()).with_row(
            "gpt-4o-mini",
            PriceRow::new(2_500_000_000, 10_000_000_000).unwrap(),
        ));
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("streamed")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let llm: Arc<dyn LlmPort> = Arc::new(PricingLlmAdapter::new(mock, table));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin("gpt-4o-mini");

        let _ = drain_final_chunk(&service, &paladin).await;

        let rows = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Model,
                ..Default::default()
            })
            .await
            .expect("spend query succeeds");
        assert_eq!(rows.len(), 1, "exactly one (model, currency) row");
        assert_eq!(rows[0].group, "gpt-4o-mini");
        assert_eq!(rows[0].amount.nanos(), 22_500_000);
        assert_eq!(rows[0].settlements, 1);
    }

    /// Drain every item `execute_stream` delivers, in order, until the channel closes.
    async fn drain_all(
        service: &PaladinExecutionService,
        paladin: &Paladin,
    ) -> Vec<Result<PaladinStreamChunk, PaladinError>> {
        let mut stream = service.execute_stream(paladin, "hi").await.unwrap();
        let mut items = Vec::new();
        while let Some(item) = stream.recv().await {
            items.push(item);
        }
        items
    }

    /// G-50-5a (plan 50-28): a stream that yields one delta and then ends in
    /// a billed, priced `EmptyCompletion` settles exactly once -- ordinal 1,
    /// naming the bill's own model (WR-02; `model_used` only when the bill
    /// names none), the billed nanos -- while the caller still receives
    /// the delta and then the converted `LlmFailure`. Control: a stream that
    /// ends in an unbilled error settles nothing.
    #[tokio::test]
    async fn billed_stream_failure_is_settled() {
        use paladin_ports::output::llm_port::{BilledUsage, LlmError};

        let usd = CurrencyCode::new("USD").unwrap();
        let billed = LlmError::empty_completion("finish_reason=stop with empty content")
            .with_billed_usage(
                BilledUsage::new("bill-model", TokenUsage::new(1_000, 2_000))
                    .with_cost(Cost::new(22_500_000, usd)),
            );
        let mock = Arc::new(
            MockLlmAdapter::new().with_stream_items(vec![Ok("partial".to_string()), Err(billed)]),
        );
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(mock).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin("gpt-4o-mini");

        let items = drain_all(&service, &paladin).await;
        assert_eq!(items.len(), 2, "the delta, then the error: {items:?}");
        let delta = items[0].as_ref().expect("the delta was delivered");
        assert_eq!(delta.text, "partial");
        assert!(!delta.is_final);
        assert!(
            matches!(items[1], Err(PaladinError::LlmFailure { .. })),
            "the stream ends with the converted error, got {:?}",
            items[1]
        );

        let rows = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Model,
                ..Default::default()
            })
            .await
            .expect("spend query succeeds");
        assert_eq!(rows.len(), 1, "exactly one settled row: {rows:?}");
        // WR-02: keyed by the model that billed it (the bill's own), not `model_used`.
        assert_eq!(rows[0].group, "bill-model");
        assert_eq!(rows[0].amount.nanos(), 22_500_000);
        assert_eq!(rows[0].settlements, 1);

        // Control: an unbilled stream error settles nothing.
        let mock = Arc::new(MockLlmAdapter::new().with_stream_items(vec![
            Ok("partial".to_string()),
            Err(LlmError::empty_completion(
                "finish_reason=stop with empty content",
            )),
        ]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(mock).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let items = drain_all(&service, &paladin).await;
        assert!(matches!(
            items.last(),
            Some(Err(PaladinError::LlmFailure { .. }))
        ));
        let rows = ledger
            .spend(SpendQuery::default())
            .await
            .expect("spend query succeeds");
        assert!(
            rows.is_empty(),
            "an unbilled failure settles nothing: {rows:?}"
        );
    }

    /// G-50-5a (plan 50-29): the streamed path's spawned task re-installs the
    /// attempt scope that was active when `execute_stream` was called (the
    /// `stream_trace_emitter` capture pattern -- a task-local never crosses
    /// a `tokio::spawn`), so a priced terminal chunk and a billed stream
    /// failure both leave their spend in the caller's scope.
    #[tokio::test]
    async fn streamed_calls_are_recorded_in_the_attempt_spend_scope() {
        use paladin_ports::output::llm_port::{BilledUsage, LlmError};
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let usd = CurrencyCode::new("USD").unwrap();
        let table = Arc::new(PriceTable::new(usd.clone()).with_row(
            "gpt-4o-mini",
            PriceRow::new(2_500_000_000, 10_000_000_000).unwrap(),
        ));
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("streamed")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let llm: Arc<dyn LlmPort> = Arc::new(PricingLlmAdapter::new(mock, table));
        let service = make_service(llm);
        let paladin = make_paladin("gpt-4o-mini");

        let scope = SpendScope::new();
        let items = ATTEMPT_SPEND
            .scope(scope.clone(), drain_all(&service, &paladin))
            .await;
        assert!(items.iter().all(Result::is_ok), "a clean stream: {items:?}");
        let spend = scope.snapshot();
        assert_eq!(
            spend.calls(),
            1,
            "the terminal chunk is the stream's one bill"
        );
        assert_eq!(spend.usage(), &TokenUsage::new(1_000, 2_000));
        assert_eq!(spend.cost(), Some(Cost::new(22_500_000, usd.clone())));

        let billed = LlmError::empty_completion("finish_reason=stop with empty content")
            .with_billed_usage(
                BilledUsage::new("bill-model", TokenUsage::new(200, 50))
                    .with_cost(Cost::new(1_000_000, usd.clone())),
            );
        let mock = Arc::new(
            MockLlmAdapter::new().with_stream_items(vec![Ok("partial".to_string()), Err(billed)]),
        );
        let service = make_service(mock);
        let scope = SpendScope::new();
        let items = ATTEMPT_SPEND
            .scope(scope.clone(), drain_all(&service, &paladin))
            .await;
        assert!(matches!(
            items.last(),
            Some(Err(PaladinError::LlmFailure { .. }))
        ));
        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 1, "the billed failure is recorded");
        assert_eq!(spend.usage(), &TokenUsage::new(200, 50));
        assert_eq!(spend.cost(), Some(Cost::new(1_000_000, usd)));
    }

    /// `Pricing(Fallback[hop1 -> m1, hop2 -> m2].hop_on_refusal(true))` over two mock hops on
    /// the stream path: hop 1 answers `first`, hop 2 answers `second` (plan 50-30).
    fn priced_refusal_stream_chain(
        first: impl LlmPort + 'static,
        second: impl LlmPort + 'static,
    ) -> (Arc<dyn LlmPort>, Arc<PriceTable>) {
        use paladin_llm::fallback::{FallbackLlmAdapter, FallbackStep};

        let usd = CurrencyCode::new("USD").unwrap();
        let table = Arc::new(
            PriceTable::new(usd)
                .with_row("m1", PriceRow::new(3_000_000_000, 15_000_000_000).unwrap())
                .with_row("m2", PriceRow::new(2_500_000_000, 10_000_000_000).unwrap()),
        );
        let chain = FallbackLlmAdapter::from_steps(vec![
            FallbackStep::new(Arc::new(first) as Arc<dyn LlmPort>, "m1"),
            FallbackStep::new(Arc::new(second) as Arc<dyn LlmPort>, "m2"),
        ])
        .unwrap()
        .hop_on_refusal(true);
        let llm: Arc<dyn LlmPort> =
            Arc::new(PricingLlmAdapter::new(Arc::new(chain), table.clone()));
        (llm, table)
    }

    fn billed_refusal_hop(name: &'static str, model: &str, usage: TokenUsage) -> MockLlmAdapter {
        use paladin_ports::output::llm_port::{BilledUsage, LlmError};

        MockLlmAdapter::new().with_provider_name(name).with_error(
            LlmError::refusal(name, model, "I can't help with that.")
                .with_billed_usage(BilledUsage::new(model, usage)),
        )
    }

    async fn spend_by_model(
        ledger: &InMemoryTreasuryLedger,
    ) -> std::collections::BTreeMap<String, (i64, u64)> {
        ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Model,
                ..Default::default()
            })
            .await
            .expect("spend by model succeeds")
            .into_iter()
            .map(|row| (row.group, (row.amount.nanos(), row.settlements)))
            .collect()
    }

    /// G-50-5a remainder (a), plan 50-30, streamed: hop 1 refuses after billing U1 on `m1`, hop
    /// 2 streams the answer on `m2` with U2. The terminal settle (ordinal 1) is ONE row carrying
    /// both parts, the final chunk reports U1 + U2 and c1 + c2, and the attempt scope holds both.
    #[tokio::test]
    async fn hopped_refusal_bill_is_settled_on_the_stream() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let u1 = TokenUsage::new(1_000, 40);
        let u2 = TokenUsage::new(1_000, 2_000);
        let (llm, table) = priced_refusal_stream_chain(
            billed_refusal_hop("hop1", "m1", u1.clone()),
            MockLlmAdapter::new()
                .with_provider_name("hop2")
                .with_response("streamed")
                .with_token_usage_struct(u2.clone()),
        );
        let c1 = table.price("m1", &u1).expect("m1 is priced");
        let c2 = table.price("m2", &u2).expect("m2 is priced");
        let total = c1.checked_add(&c2).expect("one currency");
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        // The stream names its call by the Paladin's model (Phase 31: a stream carries no
        // served-model string), so the served part is keyed and priced under `m2`.
        let paladin = make_paladin("m2");

        let scope = SpendScope::new();
        let metadata = ATTEMPT_SPEND
            .scope(scope.clone(), drain_final_chunk(&service, &paladin))
            .await;

        let mut both = u1;
        both += u2;
        assert_eq!(
            metadata.usage,
            Some(both.clone()),
            "the hop bill is in the run usage"
        );
        assert_eq!(metadata.cost, Some(total.clone()), "and in its price");

        let by_run = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(by_run.len(), 1);
        assert_eq!(by_run[0].settlements, 1, "one terminal row");
        assert_eq!(by_run[0].amount, total);
        assert_eq!(
            spend_by_model(&ledger).await,
            std::collections::BTreeMap::from([
                ("m1".to_string(), (c1.nanos(), 1)),
                ("m2".to_string(), (c2.nanos(), 1)),
            ])
        );

        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 2);
        assert_eq!(spend.usage(), &both);
        assert_eq!(spend.cost(), Some(total));
    }

    /// Plan 50-30, streamed exhaustion: both hops refuse after billing, so `generate_stream`
    /// itself fails before any chunk. Both bills still settle in one row and reach the attempt
    /// scope, and the caller gets the converted error.
    #[tokio::test]
    async fn hopped_bills_survive_stream_exhaustion() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let u1 = TokenUsage::new(1_000, 40);
        let u2 = TokenUsage::new(800, 30);
        let (llm, table) = priced_refusal_stream_chain(
            billed_refusal_hop("hop1", "m1", u1.clone()),
            billed_refusal_hop("hop2", "m2", u2.clone()),
        );
        let c1 = table.price("m1", &u1).expect("m1 is priced");
        let c2 = table.price("m2", &u2).expect("m2 is priced");
        let total = c1.checked_add(&c2).expect("one currency");
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        // WR-02: the Paladin's configured model is neither hop's model, so the last hop's own
        // bill (carried on `AllProvidersFailed`) must be keyed by `m2`, not by this name.
        let paladin = make_paladin("configured-model");

        let scope = SpendScope::new();
        let opened = ATTEMPT_SPEND
            .scope(scope.clone(), service.execute_stream(&paladin, "hi"))
            .await;
        assert!(
            matches!(opened, Err(PaladinError::LlmFailure { .. })),
            "every hop refused: {:?}",
            opened.err()
        );

        assert_eq!(
            spend_by_model(&ledger).await,
            std::collections::BTreeMap::from([
                ("m1".to_string(), (c1.nanos(), 1)),
                ("m2".to_string(), (c2.nanos(), 1)),
            ]),
            "one row, both hops, each at its own model's rate"
        );
        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 2);
        assert_eq!(spend.cost(), Some(total));
    }

    /// 40-04 (D-16, HTTP path): through `Arc<dyn StreamingExecutorPort>` in
    /// `EveryCall` mode, `execute_stream_scoped` settles the streamed priced
    /// call under the scope's `ledger_scope` -- `(acme, svc-a)`, never the
    /// sentinel.
    #[tokio::test]
    async fn stream_scoped_settles_under_the_scope_ledger_scope() {
        let table = Arc::new(PriceTable::new(CurrencyCode::new("USD").unwrap()).with_row(
            "gpt-4o-mini",
            PriceRow::new(2_500_000_000, 10_000_000_000).unwrap(),
        ));
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("streamed")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let llm: Arc<dyn LlmPort> = Arc::new(PricingLlmAdapter::new(mock, table));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin("gpt-4o-mini");
        let streamer: Arc<dyn StreamingExecutorPort> = Arc::new(service);
        let scope = RunScope::default().with_ledger_scope(LedgerScope::new("acme", "svc-a"));

        let mut stream = streamer
            .execute_stream_scoped(&paladin, "hi", &scope)
            .await
            .unwrap();
        loop {
            let item = stream.recv().await.expect("stream must emit a final chunk");
            if item.unwrap().is_final {
                break;
            }
        }

        let attributed = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::ApiKey,
                tenant_id: Some("acme".to_string()),
                ..Default::default()
            })
            .await
            .expect("spend query succeeds");
        assert_eq!(attributed.len(), 1, "the streamed call settled under acme");
        assert_eq!(attributed[0].group, "svc-a");
        assert_eq!(attributed[0].amount.nanos(), 22_500_000);
        assert_eq!(attributed[0].settlements, 1);

        let sentinel = ledger
            .spend(SpendQuery {
                tenant_id: Some(LedgerScope::UNATTRIBUTED.to_string()),
                ..Default::default()
            })
            .await
            .expect("spend query succeeds");
        assert!(
            sentinel.is_empty(),
            "a scoped stream never settles under the sentinel"
        );
    }

    /// WR-03, plan 50-32, streamed: hop 1 refuses after billing U1 on `m1`, then hop 2's
    /// `generate_stream` never resolves, so the attempt is dropped by a deadline while the
    /// stream is still opening. Hop 1's priced bill is already in the attempt scope.
    #[tokio::test(start_paused = true)]
    async fn streamed_hop_bill_counts_when_the_attempt_is_dropped_mid_open() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let u1 = TokenUsage::new(1_000, 40);
        let (llm, table) = priced_refusal_stream_chain(
            billed_refusal_hop("hop1", "m1", u1.clone()),
            super::agent_loop_cost_tests::StallingLlmPort,
        );
        let c1 = table.price("m1", &u1).expect("m1 is priced");
        let service = make_service(llm);
        let paladin = make_paladin("m2");

        let scope = SpendScope::new();
        let cut = tokio::time::timeout(
            Duration::from_millis(500),
            ATTEMPT_SPEND.scope(scope.clone(), drain_final_chunk(&service, &paladin)),
        )
        .await;
        assert!(cut.is_err(), "the attempt was dropped mid-open");

        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 1, "hop 1's bill is already counted");
        assert_eq!(spend.usage(), &u1);
        assert_eq!(spend.cost(), Some(c1), "and it is priced");
    }
}

/// Plan 38-07: the agent loop folds each model call's cost into
/// `PaladinResult.cost` beside `usage` (D-10, D-00c).
#[cfg(test)]
mod agent_loop_cost_tests {
    use super::*;
    use crate::application::services::paladin::middleware::MiddlewareFlow;
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use async_trait::async_trait;
    use chrono::{DateTime, Utc};
    use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    use paladin_core::platform::container::token_usage::TokenUsage;
    use paladin_core::platform::container::treasury_ledger::{
        ReservationId, ReserveRequest, SpendGroupBy, SpendQuery, SpendRow,
    };
    use paladin_llm::mock::MockLlmAdapter;
    use paladin_ports::output::llm_port::{
        BilledUsage, FinishReason, LlmError, LlmPort, LlmRequest, LlmResponse,
        ProviderCapabilities, StreamingResponse,
    };
    use paladin_ports::output::treasury_ledger_port::TreasuryLedgerError;
    use paladin_storage::treasury::in_memory::InMemoryTreasuryLedger;
    use std::sync::Mutex as StdMutex;
    use uuid::Uuid;

    fn make_paladin(max_loops: u32) -> Paladin {
        let data = PaladinData {
            system_prompt: "system".to_string(),
            max_loops: MaxLoops::Fixed(max_loops),
            ..Default::default()
        };
        Entity::new(data, None)
    }

    fn make_service(llm: Arc<dyn LlmPort>) -> PaladinExecutionService {
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        )
    }

    /// A stub `LlmPort` returning a preset queue of `(content, usage, cost)`
    /// tuples, one per call, holding on the last entry once exhausted --
    /// lets a test drive per-call `cost` independently of
    /// `MockLlmAdapter`'s single shared, cost-less response shape.
    struct ScriptedCostLlmPort {
        entries: StdMutex<std::collections::VecDeque<(String, TokenUsage, Option<Cost>)>>,
    }

    impl ScriptedCostLlmPort {
        fn new(entries: Vec<(&str, TokenUsage, Option<Cost>)>) -> Self {
            Self {
                entries: StdMutex::new(
                    entries
                        .into_iter()
                        .map(|(content, usage, cost)| (content.to_string(), usage, cost))
                        .collect(),
                ),
            }
        }
    }

    #[async_trait]
    impl LlmPort for ScriptedCostLlmPort {
        async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
            let mut entries = self.entries.lock().unwrap();
            let (content, usage, cost) = if entries.len() > 1 {
                entries.pop_front().unwrap()
            } else {
                entries.front().cloned().expect("at least one entry")
            };
            Ok(LlmResponse {
                id: Uuid::new_v4(),
                request_id: request.id,
                model: request.model,
                content,
                finish_reason: FinishReason::Stop,
                usage,
                cost,
                created_at: chrono::Utc::now(),
                metadata: HashMap::new(),
                function_call: None,
                reasoning: None,
            })
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            unimplemented!("ScriptedCostLlmPort only supports generate()")
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![])
        }

        fn get_provider_name(&self) -> &'static str {
            "scripted-cost-stub"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    /// G-50-5a (plan 50-29): a one-loop Paladin executed inside an
    /// `ATTEMPT_SPEND` scope leaves a snapshot equal to the response's usage
    /// and cost -- the buffered loop records every call at the point it folds
    /// it into its own tallies. Outside a scope nothing is recorded.
    #[tokio::test]
    async fn buffered_calls_are_recorded_in_the_attempt_spend_scope() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let usd = CurrencyCode::new("USD").unwrap();
        let usage = TokenUsage::new(1_000, 2_000);
        let cost = Cost::new(22_500_000, usd);
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![(
            "done",
            usage.clone(),
            Some(cost.clone()),
        )]));
        let service = make_service(llm);
        let paladin = make_paladin(1);

        let scope = SpendScope::new();
        let result = ATTEMPT_SPEND
            .scope(scope.clone(), service.execute(&paladin, "hi"))
            .await
            .expect("the run succeeds");

        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 1, "one loop, one recorded call");
        assert_eq!(spend.usage(), &usage);
        assert_eq!(spend.cost(), Some(cost));
        assert_eq!(
            spend.usage(),
            &result.usage,
            "equal to what the run reports"
        );
        assert_eq!(spend.cost(), result.cost);

        let outside = SpendScope::new();
        service
            .execute(&paladin, "hi")
            .await
            .expect("still succeeds");
        assert!(outside.snapshot().is_empty(), "no scope: nothing recorded");
    }

    /// D-10: two loop iterations whose responses carry costs 22_500_000 and
    /// 1_000_000 nanos USD sum to `PaladinResult.cost == Some(23_500_000 USD)`
    /// -- the exact `CostTally` sum of the run's priced calls.
    #[tokio::test]
    async fn agent_loop_sums_cost_across_calls() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![
            (
                "first",
                TokenUsage::new(1_000, 2_000),
                Some(Cost::new(22_500_000, usd.clone())),
            ),
            (
                "second",
                TokenUsage::new(200, 50),
                Some(Cost::new(1_000_000, usd.clone())),
            ),
        ]));
        let service = make_service(llm);
        let paladin = make_paladin(2);

        let result = service.execute(&paladin, "hi").await.unwrap();

        let cost = result
            .cost
            .expect("two priced calls must sum to a priced run cost");
        assert_eq!(cost.nanos(), 23_500_000);
        assert_eq!(cost.currency(), &usd);
    }

    /// D-10, D-00c: an in-test `LlmPort` whose first response carries
    /// `Some` cost and second carries `None` poisons the run total --
    /// `PaladinResult.cost == None`, never a partial sum of just the first
    /// call.
    #[tokio::test]
    async fn agent_loop_cost_is_none_when_any_call_unpriced() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![
            (
                "first",
                TokenUsage::new(1_000, 2_000),
                Some(Cost::new(22_500_000, usd)),
            ),
            ("second", TokenUsage::new(200, 50), None),
        ]));
        let service = make_service(llm);
        let paladin = make_paladin(2);

        let result = service.execute(&paladin, "hi").await.unwrap();

        assert!(
            result.cost.is_none(),
            "one unpriced call must poison the run total"
        );
    }

    /// D-00c: an unwrapped `MockLlmAdapter` (no `PricingLlmAdapter`
    /// decorator) reports `cost: None` on every response -- the run's
    /// `PaladinResult.cost` is `None` while `usage` is still reported in
    /// full, never a fabricated zero.
    #[tokio::test]
    async fn agent_loop_cost_is_none_without_pricing() {
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("plain")
                .with_token_usage_struct(TokenUsage::new(10, 20)),
        );
        let llm: Arc<dyn LlmPort> = mock;
        let service = make_service(llm);
        let paladin = make_paladin(1);

        let result = service.execute(&paladin, "hi").await.unwrap();

        assert!(
            result.cost.is_none(),
            "no pricing installed must yield None"
        );
        assert_eq!(
            result.usage.total_tokens, 30,
            "usage must still be reported in full even with no cost"
        );
    }

    /// A ledger whose `settle` always fails with `TreasuryLedgerError::Backend`
    /// -- proves D-08's "never fails the agent loop" guarantee.
    /// `reserve`/`release` are unreachable: the agent loop's settle-only
    /// production writer never calls them.
    struct FailingTreasuryLedger;

    #[async_trait]
    impl TreasuryLedgerPort for FailingTreasuryLedger {
        async fn reserve(
            &self,
            _request: ReserveRequest,
        ) -> Result<ReservationId, TreasuryLedgerError> {
            unreachable!("not exercised by the agent loop's settle-only production writer")
        }

        async fn release(&self, _reservation: ReservationId) -> Result<(), TreasuryLedgerError> {
            unreachable!("not exercised by the agent loop's settle-only production writer")
        }

        async fn settle(
            &self,
            _request: SettleRequest,
        ) -> Result<SettleOutcome, TreasuryLedgerError> {
            Err(TreasuryLedgerError::Backend {
                source: Box::new(std::io::Error::other("ledger backend unavailable")),
            })
        }

        async fn spend(&self, _query: SpendQuery) -> Result<Vec<SpendRow>, TreasuryLedgerError> {
            Ok(Vec::new())
        }

        async fn store_now(&self) -> Result<DateTime<Utc>, TreasuryLedgerError> {
            Ok(Utc::now())
        }
    }

    /// D-07: every priced model call of a plain `execute()` (no `RunScope`
    /// run id) settles under the service's own execution id -- the in-memory
    /// ledger's spend by run has one row with 2 settlements whose amount
    /// equals `PaladinResult.cost`; spend by model is keyed on the
    /// responses' model.
    #[tokio::test]
    async fn every_priced_model_call_settles_under_the_execution_id() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![
            (
                "first",
                TokenUsage::new(1_000, 2_000),
                Some(Cost::new(22_500_000, usd.clone())),
            ),
            (
                "second",
                TokenUsage::new(200, 50),
                Some(Cost::new(1_000_000, usd)),
            ),
        ]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin(2);

        let result = service.execute(&paladin, "hi").await.unwrap();
        let cost = result.cost.expect("two priced calls must sum to a cost");

        let by_run = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(by_run.len(), 1, "exactly one run settled");
        assert_eq!(by_run[0].amount, cost);
        assert_eq!(by_run[0].settlements, 2);

        let by_model = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Model,
                ..Default::default()
            })
            .await
            .expect("spend by model succeeds");
        assert_eq!(by_model.len(), 1, "both calls named the same model");
        assert_eq!(by_model[0].group, "gpt-4o-mini");
        assert_eq!(by_model[0].amount, cost);
    }

    /// D-08: an unpriced call writes no settlement row -- one priced and one
    /// unpriced call settle exactly once.
    #[tokio::test]
    async fn unpriced_model_call_writes_no_settlement() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![
            (
                "first",
                TokenUsage::new(1_000, 2_000),
                Some(Cost::new(22_500_000, usd)),
            ),
            ("second", TokenUsage::new(200, 50), None),
        ]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin(2);

        let _ = service.execute(&paladin, "hi").await.unwrap();

        let by_run = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(by_run.len(), 1);
        assert_eq!(
            by_run[0].settlements, 1,
            "the unpriced call must write no row"
        );
    }

    /// One scripted call outcome: a success `(content, usage, cost)` or an error.
    type ScriptedOutcome<S> = Result<(S, TokenUsage, Option<Cost>), LlmError>;

    /// A stub `LlmPort` answering a preset queue of outcomes, one per call --
    /// a success `(content, usage, cost)` or an error -- holding on the last
    /// entry once exhausted (G-50-5a, plan 50-28): lets a test end a run in a
    /// billed failure after earlier priced successes.
    struct ScriptedOutcomeLlmPort {
        outcomes: StdMutex<std::collections::VecDeque<ScriptedOutcome<String>>>,
    }

    impl ScriptedOutcomeLlmPort {
        fn new(outcomes: Vec<ScriptedOutcome<&str>>) -> Self {
            Self {
                outcomes: StdMutex::new(
                    outcomes
                        .into_iter()
                        .map(|outcome| {
                            outcome.map(|(content, usage, cost)| (content.to_string(), usage, cost))
                        })
                        .collect(),
                ),
            }
        }
    }

    #[async_trait]
    impl LlmPort for ScriptedOutcomeLlmPort {
        async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
            let outcome = {
                let mut outcomes = self.outcomes.lock().unwrap();
                if outcomes.len() > 1 {
                    outcomes.pop_front().unwrap()
                } else {
                    outcomes.front().cloned().expect("at least one outcome")
                }
            };
            let (content, usage, cost) = outcome?;
            Ok(LlmResponse {
                id: Uuid::new_v4(),
                request_id: request.id,
                model: request.model,
                content,
                finish_reason: FinishReason::Stop,
                usage,
                cost,
                created_at: chrono::Utc::now(),
                metadata: HashMap::new(),
                function_call: None,
                reasoning: None,
            })
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            unimplemented!("ScriptedOutcomeLlmPort only supports generate()")
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![])
        }

        fn get_provider_name(&self) -> &'static str {
            "scripted-outcome-stub"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    /// An `EmptyCompletion` the vendor billed for `usage` on `model`, priced at
    /// `cost` when `Some` (as `PricingLlmAdapter` would have priced it).
    fn billed_empty_completion(model: &str, usage: TokenUsage, cost: Option<Cost>) -> LlmError {
        let mut bill = BilledUsage::new(model, usage);
        if let Some(cost) = cost {
            bill = bill.with_cost(cost);
        }
        LlmError::empty_completion("finish_reason=length with empty content")
            .with_billed_usage(bill)
    }

    /// G-50-5a (plan 50-28 tracer): a model call that fails with a billed,
    /// priced `EmptyCompletion` is settled to the treasury ledger exactly once
    /// -- one row of the billed 2_403_000 nanos, breakdown key `m` -- while the
    /// caller still sees exactly the error `to_paladin_error` produces.
    #[tokio::test]
    async fn billed_empty_completion_is_settled() {
        let usd = CurrencyCode::new("USD").unwrap();
        let billed = billed_empty_completion(
            "m",
            TokenUsage::new(1_000, 62_000),
            Some(Cost::new(2_403_000, usd)),
        );
        let expected = to_paladin_error(&billed);
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedOutcomeLlmPort::new(vec![Err(billed)]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin(1);

        let err = service
            .execute(&paladin, "hi")
            .await
            .expect_err("a billed empty completion still fails the run");
        assert!(
            matches!(
                err,
                PaladinError::LlmFailure {
                    transience: Transience::Permanent,
                    ..
                }
            ),
            "expected a permanent LlmFailure, got {err:?}"
        );
        assert_eq!(
            err.to_string(),
            expected.to_string(),
            "the caller sees exactly what to_paladin_error produces"
        );

        let by_model = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Model,
                ..Default::default()
            })
            .await
            .expect("spend by model succeeds");
        assert_eq!(by_model.len(), 1, "exactly one settled row");
        assert_eq!(by_model[0].group, "m");
        assert_eq!(by_model[0].amount.nanos(), 2_403_000);
        assert_eq!(by_model[0].settlements, 1);

        let by_run = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(by_run.len(), 1, "settled under the execution's own run");
        assert_eq!(by_run[0].settlements, 1);
    }

    /// G-50-5a: a priced success on loop 1 and a billed failure on loop 2
    /// settle once per call ordinal -- two rows, A and B.
    #[tokio::test]
    async fn billed_failure_after_a_priced_call_settles_both_ordinals() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedOutcomeLlmPort::new(vec![
            Ok((
                "first",
                TokenUsage::new(1_000, 2_000),
                Some(Cost::new(22_500_000, usd.clone())),
            )),
            Err(billed_empty_completion(
                "gpt-4o-mini",
                TokenUsage::new(200, 50),
                Some(Cost::new(1_000_000, usd.clone())),
            )),
        ]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin(2);

        let _ = service
            .execute(&paladin, "hi")
            .await
            .expect_err("the second call's billed failure fails the run");

        let by_run = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(by_run.len(), 1);
        assert_eq!(by_run[0].settlements, 2, "one settle per call ordinal");
        assert_eq!(by_run[0].amount, Cost::new(23_500_000, usd));
    }

    /// An `ExecutionMiddleware` whose SECOND `before_model` fails the run
    /// with a non-LLM `ExecutionError` -- a terminal error after a billed
    /// call (G-50-5a remainder (b), plan 50-29).
    struct FailOnSecondLoop {
        loops_seen: std::sync::atomic::AtomicU32,
    }

    #[async_trait]
    impl ExecutionMiddleware for FailOnSecondLoop {
        async fn before_model(
            &self,
            _cx: &mut ModelCallContext<'_>,
        ) -> Result<MiddlewareFlow, PaladinError> {
            let seen = self
                .loops_seen
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if seen == 0 {
                Ok(MiddlewareFlow::Continue)
            } else {
                Err(PaladinError::ExecutionError(
                    "middleware refused the second loop".to_string(),
                ))
            }
        }

        fn name(&self) -> &str {
            "fail-on-second-loop"
        }
    }

    /// G-50-5a remainder (b), plan 50-29: inside an `ATTEMPT_SPEND` scope, a
    /// two-loop Paladin whose first call succeeds at cost A and whose second
    /// iteration fails with a non-LLM error returns that error, and the
    /// scope holds A and the first call's usage -- the billed call before a
    /// non-`LlmFailure` terminal error still reports its spend.
    #[tokio::test]
    async fn non_llm_failure_after_billed_calls_reports_their_spend() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let usd = CurrencyCode::new("USD").unwrap();
        let first_usage = TokenUsage::new(1_000, 2_000);
        let cost_a = Cost::new(22_500_000, usd);
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![(
            "first",
            first_usage.clone(),
            Some(cost_a.clone()),
        )]));
        let service = make_service(llm).with_middleware(Arc::new(FailOnSecondLoop {
            loops_seen: std::sync::atomic::AtomicU32::new(0),
        }));
        let paladin = make_paladin(2);

        let scope = SpendScope::new();
        let err = ATTEMPT_SPEND
            .scope(scope.clone(), service.execute(&paladin, "hi"))
            .await
            .expect_err("the second loop's middleware error fails the run");
        assert!(
            matches!(&err, PaladinError::ExecutionError(msg) if msg.contains("second loop")),
            "the middleware's own error, unchanged: {err:?}"
        );

        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 1, "the one billed call before the error");
        assert_eq!(spend.usage(), &first_usage);
        assert_eq!(spend.cost(), Some(cost_a));
    }

    /// G-50-5a (plan 50-29): a billed `EmptyCompletion` priced at B leaves B
    /// in the attempt scope beside its ledger settle (plan 50-28).
    #[tokio::test]
    async fn billed_failure_is_recorded_in_the_attempt_spend_scope() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let usd = CurrencyCode::new("USD").unwrap();
        let billed_usage = TokenUsage::new(1_000, 62_000);
        let cost_b = Cost::new(2_403_000, usd);
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedOutcomeLlmPort::new(vec![Err(
            billed_empty_completion("m", billed_usage.clone(), Some(cost_b.clone())),
        )]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin(1);

        let scope = SpendScope::new();
        let err = ATTEMPT_SPEND
            .scope(scope.clone(), service.execute(&paladin, "hi"))
            .await
            .expect_err("a billed empty completion still fails the run");
        assert!(matches!(err, PaladinError::LlmFailure { .. }));

        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 1, "the bill is one recorded call");
        assert_eq!(spend.usage(), &billed_usage);
        assert_eq!(spend.cost(), Some(cost_b.clone()));

        let by_run = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(by_run.len(), 1, "the 50-28 settle is unchanged beside it");
        assert_eq!(by_run[0].amount, cost_b);
        assert_eq!(by_run[0].settlements, 1);
    }

    /// G-50-5a (plan 50-29): `execute_json_schema` with `max_repair_attempts:
    /// 1` and two priced non-conforming responses returns
    /// `StructuredOutputInvalid { attempts: 2, .. }`, and the attempt scope
    /// holds BOTH calls -- the first and the repair. Outside any scope the
    /// same run behaves exactly as before and records nothing.
    #[tokio::test]
    async fn structured_exhaustion_reports_every_call() {
        use paladin_core::platform::container::structured::StructuredOptions;
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let usd = CurrencyCode::new("USD").unwrap();
        let scripted = || -> Arc<dyn LlmPort> {
            Arc::new(ScriptedCostLlmPort::new(vec![
                (
                    r#"{"nope": 1}"#,
                    TokenUsage::new(300, 20),
                    Some(Cost::new(1_000_000, usd.clone())),
                ),
                (
                    r#"{"nope": 2}"#,
                    TokenUsage::new(500, 30),
                    Some(Cost::new(1_500_000, usd.clone())),
                ),
            ]))
        };
        let schema = serde_json::json!({
            "type": "object",
            "required": ["city"],
            "properties": {"city": {"type": "string"}}
        });
        let paladin = make_paladin(1);

        let service = make_service(scripted());
        let scope = SpendScope::new();
        let err = ATTEMPT_SPEND
            .scope(
                scope.clone(),
                service.execute_json_schema(
                    &paladin,
                    "weather",
                    &schema,
                    &StructuredOptions::new(1),
                ),
            )
            .await
            .expect_err("two non-conforming responses exhaust one repair");
        assert!(
            matches!(
                err,
                PaladinError::StructuredOutputInvalid { attempts: 2, .. }
            ),
            "got {err:?}"
        );
        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 2, "the first call and the repair call");
        assert_eq!(spend.usage(), &TokenUsage::new(800, 50));
        assert_eq!(spend.cost(), Some(Cost::new(2_500_000, usd.clone())));

        // Outside any scope: the same error, nothing recorded anywhere.
        let service = make_service(scripted());
        let err = service
            .execute_json_schema(&paladin, "weather", &schema, &StructuredOptions::new(1))
            .await
            .expect_err("still exhausts");
        assert!(matches!(
            err,
            PaladinError::StructuredOutputInvalid { attempts: 2, .. }
        ));
        assert!(SpendScope::new().snapshot().is_empty());
    }

    /// G-50-5a / D-00c: a failure with no bill settles nothing, and a bill
    /// with `cost: None` (an unpriced model) settles nothing either.
    #[tokio::test]
    async fn unbilled_or_unpriced_failure_settles_nothing() {
        for failure in [
            LlmError::empty_completion("finish_reason=stop with empty content"),
            billed_empty_completion("m", TokenUsage::new(1_000, 62_000), None),
        ] {
            let llm: Arc<dyn LlmPort> = Arc::new(ScriptedOutcomeLlmPort::new(vec![Err(failure)]));
            let ledger = Arc::new(InMemoryTreasuryLedger::new());
            let service = make_service(llm)
                .with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);

            let _ = service
                .execute(&make_paladin(1), "hi")
                .await
                .expect_err("the failure still fails the run");

            let rows = ledger
                .spend(SpendQuery::default())
                .await
                .expect("spend succeeds");
            assert!(rows.is_empty(), "nothing priced, nothing settled: {rows:?}");
        }
    }

    /// D-07: `EveryCall` prefers the scope's own run id over this service's
    /// execution id -- `execute_scoped` with a `RunScope::with_run_id(R)`
    /// settles both loop iterations under R, at supersteps 1 and 2, attempt
    /// 1 (proven by re-settling the exact same keys directly against the
    /// ledger and observing `AlreadySettled`, never a fresh `Settled`).
    #[tokio::test]
    async fn every_call_mode_prefers_the_scope_run_id() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![
            (
                "first",
                TokenUsage::new(1_000, 2_000),
                Some(Cost::new(22_500_000, usd.clone())),
            ),
            (
                "second",
                TokenUsage::new(200, 50),
                Some(Cost::new(1_000_000, usd.clone())),
            ),
        ]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin(2);
        let run_id = RunId::new_v7();
        let scope = RunScope::default().with_run_id(run_id.clone());

        let _ = service
            .execute_scoped(&paladin, "hi", None, &scope)
            .await
            .unwrap();

        let rows = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                run_ids: vec![run_id.clone()],
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(rows.len(), 1, "both calls settled under the scope's run id");
        assert_eq!(rows[0].settlements, 2);

        for superstep in [1_u64, 2_u64] {
            let outcome = ledger
                .settle(SettleRequest::unreserved(
                    LedgerScope::unattributed(),
                    SettlementKey::new(run_id.clone(), superstep, 1),
                    Cost::new(1, usd.clone()),
                    BTreeMap::from([("probe".to_string(), 1_i64)]),
                ))
                .await
                .expect("settle probe succeeds");
            assert_eq!(
                outcome,
                SettleOutcome::AlreadySettled,
                "superstep {superstep} attempt 1 must already be settled under run {run_id}"
            );
        }
    }

    /// D-16 (run path): a `RunScope` carrying `ledger_scope == (acme, svc-a)`
    /// settles every priced call under that scope -- a spend query filtered
    /// to that tenant and key sees both settlements, and the sentinel sees
    /// none.
    #[tokio::test]
    async fn agent_loop_settles_under_the_run_scope_ledger_scope() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![
            (
                "first",
                TokenUsage::new(1_000, 2_000),
                Some(Cost::new(22_500_000, usd.clone())),
            ),
            (
                "second",
                TokenUsage::new(200, 50),
                Some(Cost::new(1_000_000, usd.clone())),
            ),
        ]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin(2);
        let run_id = RunId::new_v7();
        let scope = RunScope::default()
            .with_run_id(run_id.clone())
            .with_ledger_scope(LedgerScope::new("acme", "svc-a"));

        let _ = service
            .execute_scoped(&paladin, "hi", None, &scope)
            .await
            .unwrap();

        let attributed = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                tenant_id: Some("acme".to_string()),
                api_key_id: Some("svc-a".to_string()),
                run_ids: vec![run_id.clone()],
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(
            attributed.len(),
            1,
            "both calls settled under (acme, svc-a)"
        );
        assert_eq!(attributed[0].settlements, 2);

        let sentinel = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                tenant_id: Some(LedgerScope::UNATTRIBUTED.to_string()),
                run_ids: vec![run_id],
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert!(
            sentinel.is_empty(),
            "an attributed run must never settle under the sentinel"
        );
    }

    /// D-10/D-16: a `RunScope` carrying no `ledger_scope` settles under the
    /// unattributed sentinel -- the only case the sentinel is stamped.
    #[tokio::test]
    async fn agent_loop_without_a_ledger_scope_settles_unattributed() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![(
            "first",
            TokenUsage::new(1_000, 2_000),
            Some(Cost::new(22_500_000, usd)),
        )]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin(1);
        let run_id = RunId::new_v7();
        let scope = RunScope::default().with_run_id(run_id.clone());
        assert!(scope.ledger_scope.is_none());

        let _ = service
            .execute_scoped(&paladin, "hi", None, &scope)
            .await
            .unwrap();

        let rows = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Tenant,
                run_ids: vec![run_id],
                ..Default::default()
            })
            .await
            .expect("spend by tenant succeeds");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].group, LedgerScope::UNATTRIBUTED);
        assert_eq!(rows[0].settlements, 1);
    }

    /// D-16 (HTTP path): through `Arc<dyn PaladinExecutorPort>` -- the
    /// handle `agent_controller` holds -- `execute_scoped` settles the priced
    /// call under the scope's `ledger_scope`, proving the trait override
    /// reaches the inherent scoped path rather than the default delegate.
    #[tokio::test]
    async fn executor_port_execute_scoped_settles_under_the_scope_ledger_scope() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![(
            "first",
            TokenUsage::new(1_000, 2_000),
            Some(Cost::new(22_500_000, usd)),
        )]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let executor: Arc<dyn PaladinExecutorPort> = Arc::new(service);
        let paladin = make_paladin(1);
        let scope = RunScope::default().with_ledger_scope(LedgerScope::new("acme", "svc-a"));

        let _ = executor
            .execute_scoped(&paladin, "hi", &scope)
            .await
            .unwrap();

        let rows = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::ApiKey,
                tenant_id: Some("acme".to_string()),
                ..Default::default()
            })
            .await
            .expect("spend by api key succeeds");
        assert_eq!(rows.len(), 1, "the call settled under tenant acme");
        assert_eq!(rows[0].group, "svc-a");
        assert_eq!(rows[0].settlements, 1);
        assert_eq!(rows[0].amount.nanos(), 22_500_000);
    }

    /// D-07/D-08: `PlatformRunsOnly` never settles a plain `execute()` call
    /// (no run id in scope) -- only an `execute_scoped` call whose
    /// `RunScope` names a run id settles.
    #[tokio::test]
    async fn platform_runs_only_settles_only_scoped_runs() {
        let usd = CurrencyCode::new("USD").unwrap();
        let llm: Arc<dyn LlmPort> = Arc::new(ScriptedCostLlmPort::new(vec![(
            "first",
            TokenUsage::new(1_000, 2_000),
            Some(Cost::new(22_500_000, usd)),
        )]));
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service = make_service(llm)
            .with_treasury_ledger(ledger.clone(), AgentLoopSettlement::PlatformRunsOnly);
        let paladin = make_paladin(1);

        let _ = service.execute(&paladin, "hi").await.unwrap();
        let empty = ledger
            .spend(SpendQuery::default())
            .await
            .expect("spend succeeds");
        assert!(
            empty.is_empty(),
            "a call with no scope run id must never settle under PlatformRunsOnly"
        );

        let run_id = RunId::new_v7();
        let scope = RunScope::default().with_run_id(run_id.clone());
        let _ = service
            .execute_scoped(&paladin, "hi", None, &scope)
            .await
            .unwrap();

        let rows = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                run_ids: vec![run_id],
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(rows.len(), 1, "the scoped run's call settled");
    }

    /// D-08, LEDGR-03: a ledger `Err` on every `settle` call never fails,
    /// retries, or alters the run's output -- `execute` returns the exact
    /// same output and cost as the identical run with no ledger installed.
    #[tokio::test]
    async fn ledger_failure_never_fails_the_agent_loop() {
        let usd = CurrencyCode::new("USD").unwrap();
        let make_llm = || -> Arc<dyn LlmPort> {
            Arc::new(ScriptedCostLlmPort::new(vec![(
                "first",
                TokenUsage::new(1_000, 2_000),
                Some(Cost::new(22_500_000, usd.clone())),
            )]))
        };
        let paladin = make_paladin(1);

        let baseline = make_service(make_llm())
            .execute(&paladin, "hi")
            .await
            .unwrap();

        let failing_service = make_service(make_llm()).with_treasury_ledger(
            Arc::new(FailingTreasuryLedger),
            AgentLoopSettlement::EveryCall,
        );
        let with_failing_ledger = failing_service.execute(&paladin, "hi").await.unwrap();

        assert_eq!(with_failing_ledger.output, baseline.output);
        assert_eq!(with_failing_ledger.cost, baseline.cost);
        assert_eq!(with_failing_ledger.loop_count, baseline.loop_count);
    }

    // ---- G-50-5a remainder (a), plan 50-30: hopped-past fallback bills ----

    use paladin_core::platform::container::cost::{PriceRow, PriceTable};
    use paladin_llm::fallback::{FallbackLlmAdapter, FallbackStep};
    use paladin_llm::pricing::PricingLlmAdapter;

    /// The price table the plan 50-30 hop tests price against: `m1` (the
    /// hop that refused) and `m2` (the hop that answered), USD.
    fn hop_price_table() -> Arc<PriceTable> {
        let usd = CurrencyCode::new("USD").unwrap();
        Arc::new(
            PriceTable::new(usd)
                .with_row("m1", PriceRow::new(3_000_000_000, 15_000_000_000).unwrap())
                .with_row("m2", PriceRow::new(2_500_000_000, 10_000_000_000).unwrap()),
        )
    }

    /// A refusal hop `model` refused after the vendor billed `usage` (no cost
    /// yet: the pricing decorator outside the chain prices it).
    fn billed_refusal(provider: &str, model: &str, usage: TokenUsage) -> LlmError {
        LlmError::refusal(provider, model, "I can't help with that.")
            .with_billed_usage(BilledUsage::new(model, usage))
    }

    /// `Pricing(Fallback[hop1 -> m1, hop2 -> m2].hop_on_refusal(true))`, the
    /// composition ADR-0052 prescribes, over two scripted hops.
    fn priced_refusal_chain(
        hop1: Vec<ScriptedOutcome<&str>>,
        hop2: Vec<ScriptedOutcome<&str>>,
    ) -> Arc<dyn LlmPort> {
        let hop1: Arc<dyn LlmPort> = Arc::new(ScriptedOutcomeLlmPort::new(hop1));
        let hop2: Arc<dyn LlmPort> = Arc::new(ScriptedOutcomeLlmPort::new(hop2));
        let chain = FallbackLlmAdapter::from_steps(vec![
            FallbackStep::new(hop1, "m1"),
            FallbackStep::new(hop2, "m2"),
        ])
        .unwrap()
        .hop_on_refusal(true);
        Arc::new(PricingLlmAdapter::new(Arc::new(chain), hop_price_table()))
    }

    /// Every settled row's `(amount nanos, settlements)` by model, from the
    /// ledger's own `SpendGroupBy::Model` read (it sums `model_breakdown`).
    async fn spend_by_model(ledger: &InMemoryTreasuryLedger) -> BTreeMap<String, (i64, u64)> {
        ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Model,
                ..Default::default()
            })
            .await
            .expect("spend by model succeeds")
            .into_iter()
            .map(|row| (row.group, (row.amount.nanos(), row.settlements)))
            .collect()
    }

    /// G-50-5a remainder (a), plan 50-30 tracer: hop 1 refuses after the
    /// vendor billed U1 on `m1`; the chain hops (`hop_on_refusal`) and hop 2
    /// answers on `m2` with U2. The refused hop's bill is priced against its
    /// own model and settled with the served call in ONE row for ordinal 1
    /// (amount c1 + c2, breakdown `{m1: c1, m2: c2}`), and the run reports
    /// U1 + U2 and c1 + c2 -- to the caller and to the attempt scope.
    #[tokio::test]
    async fn hopped_refusal_bill_is_settled_with_the_served_call() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let u1 = TokenUsage::new(1_000, 40);
        let u2 = TokenUsage::new(1_000, 2_000);
        let table = hop_price_table();
        let c1 = table.price("m1", &u1).expect("m1 is priced");
        let c2 = table.price("m2", &u2).expect("m2 is priced");
        let total = c1.checked_add(&c2).expect("one currency");

        let llm = priced_refusal_chain(
            vec![Err(billed_refusal("hop1", "m1", u1.clone()))],
            vec![Ok(("answer", u2.clone(), None))],
        );
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);
        let paladin = make_paladin(1);

        let scope = SpendScope::new();
        let result = ATTEMPT_SPEND
            .scope(scope.clone(), service.execute(&paladin, "hi"))
            .await
            .expect("hop 2 serves the call");

        let mut both = u1.clone();
        both += u2.clone();
        assert_eq!(
            result.usage, both,
            "the refused hop's billed usage is counted"
        );
        assert_eq!(result.cost, Some(total.clone()), "and its price");

        let by_run = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(by_run.len(), 1);
        assert_eq!(
            by_run[0].settlements, 1,
            "one row for the call, not one per hop"
        );
        assert_eq!(by_run[0].amount, total);
        assert_eq!(
            spend_by_model(&ledger).await,
            BTreeMap::from([
                ("m1".to_string(), (c1.nanos(), 1)),
                ("m2".to_string(), (c2.nanos(), 1)),
            ]),
            "the row's breakdown names each model with its own nanos"
        );

        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 2, "the hop bill and the served call");
        assert_eq!(spend.usage(), &both);
        assert_eq!(spend.cost(), Some(total));
    }

    /// Control (plan 50-30): a call through the same chain with no hop bill
    /// settles exactly the row it settled before -- one part, one breakdown
    /// entry.
    #[tokio::test]
    async fn a_call_with_no_hop_bill_settles_one_part() {
        let u2 = TokenUsage::new(1_000, 2_000);
        let c2 = hop_price_table().price("m2", &u2).expect("m2 is priced");
        let llm = priced_refusal_chain(
            vec![Err(LlmError::ProviderError {
                provider: "hop1".to_string(),
                status: 503,
                message: "upstream unavailable".to_string(),
            })],
            vec![Ok(("answer", u2.clone(), None))],
        );
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);

        let result = service.execute(&make_paladin(1), "hi").await.unwrap();

        assert_eq!(result.usage, u2);
        assert_eq!(result.cost, Some(c2.clone()));
        assert_eq!(
            spend_by_model(&ledger).await,
            BTreeMap::from([("m2".to_string(), (c2.nanos(), 1))])
        );
    }

    /// G-50-5a remainder (a), plan 50-30: both hops refuse after billing, so the chain ends in
    /// `AllProvidersFailed`. Hop 1's bill was recorded at its hop, hop 2's rides on the error;
    /// the call settles ONE row holding both, each priced against its own model, and the run
    /// still fails with the converted error.
    #[tokio::test]
    async fn hopped_bills_survive_chain_exhaustion() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let u1 = TokenUsage::new(1_000, 40);
        let u2 = TokenUsage::new(800, 30);
        let table = hop_price_table();
        let c1 = table.price("m1", &u1).expect("m1 is priced");
        let c2 = table.price("m2", &u2).expect("m2 is priced");
        let total = c1.checked_add(&c2).expect("one currency");

        let llm = priced_refusal_chain(
            vec![Err(billed_refusal("hop1", "m1", u1.clone()))],
            vec![Err(billed_refusal("hop2", "m2", u2.clone()))],
        );
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let service =
            make_service(llm).with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall);

        let scope = SpendScope::new();
        let err = ATTEMPT_SPEND
            .scope(scope.clone(), service.execute(&make_paladin(1), "hi"))
            .await
            .expect_err("every hop refused");
        assert!(
            matches!(
                err,
                PaladinError::LlmFailure {
                    transience: Transience::Permanent,
                    ..
                }
            ),
            "got {err:?}"
        );

        let by_run = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(by_run.len(), 1);
        assert_eq!(by_run[0].settlements, 1, "one row for the call");
        assert_eq!(by_run[0].amount, total);
        assert_eq!(
            spend_by_model(&ledger).await,
            BTreeMap::from([
                ("m1".to_string(), (c1.nanos(), 1)),
                ("m2".to_string(), (c2.nanos(), 1)),
            ])
        );

        let mut both = u1;
        both += u2;
        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 2, "both refused hops were billed");
        assert_eq!(spend.usage(), &both);
        assert_eq!(spend.cost(), Some(total));
    }

    /// Plan 50-30: a structured call whose chain hopped past a billed refusal records the hop
    /// bill in the attempt scope beside the served call, so the engine's structured arm (which
    /// reads the scope) charges both.
    #[tokio::test]
    async fn structured_call_records_its_hopped_bill() {
        use paladin_core::platform::container::structured::StructuredOptions;
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let u1 = TokenUsage::new(1_000, 40);
        let u2 = TokenUsage::new(300, 20);
        let table = hop_price_table();
        let total = table
            .price("m1", &u1)
            .and_then(|c1| table.price("m2", &u2).and_then(|c2| c1.checked_add(&c2)))
            .expect("both priced, one currency");
        let llm = priced_refusal_chain(
            vec![Err(billed_refusal("hop1", "m1", u1.clone()))],
            vec![Ok((r#"{"city": "Paris"}"#, u2.clone(), None))],
        );
        let schema = serde_json::json!({
            "type": "object",
            "required": ["city"],
            "properties": {"city": {"type": "string"}}
        });
        let service = make_service(llm);

        let scope = SpendScope::new();
        ATTEMPT_SPEND
            .scope(
                scope.clone(),
                service.execute_json_schema(
                    &make_paladin(1),
                    "weather",
                    &schema,
                    &StructuredOptions::new(0),
                ),
            )
            .await
            .expect("hop 2 answers a conforming object");

        let mut both = u1;
        both += u2;
        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 2, "the hop bill and the served call");
        assert_eq!(spend.usage(), &both);
        assert_eq!(spend.cost(), Some(total));
    }

    // ---- WR-03, plan 50-32: a hopped-past bill is counted at its hop ----

    /// A model port that accepts a call and never answers it: `generate` and `generate_stream`
    /// both stay pending forever, so a test can cut the attempt off by a deadline while a later
    /// fallback hop is still in flight.
    pub(super) struct StallingLlmPort;

    #[async_trait]
    impl LlmPort for StallingLlmPort {
        async fn generate(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
            std::future::pending().await
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            std::future::pending().await
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![])
        }

        fn get_provider_name(&self) -> &'static str {
            "stalling-stub"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    /// `Pricing(Fallback[hop1 -> m1, hop2 -> m2].hop_on_refusal(true))`: hop 1 refuses after the
    /// vendor billed `u1` on `m1`, hop 2 never answers.
    fn stalling_second_hop_chain(u1: TokenUsage) -> Arc<dyn LlmPort> {
        let hop1: Arc<dyn LlmPort> = Arc::new(ScriptedOutcomeLlmPort::new(vec![Err(
            billed_refusal("hop1", "m1", u1),
        )]));
        let hop2: Arc<dyn LlmPort> = Arc::new(StallingLlmPort);
        let chain = FallbackLlmAdapter::from_steps(vec![
            FallbackStep::new(hop1, "m1"),
            FallbackStep::new(hop2, "m2"),
        ])
        .unwrap()
        .hop_on_refusal(true);
        Arc::new(PricingLlmAdapter::new(Arc::new(chain), hop_price_table()))
    }

    /// WR-03: the engine drops an attempt mid-call (`race_attempt`'s exact shape: the attempt
    /// future runs under a deadline inside the `ATTEMPT_SPEND` scope the engine holds outside it).
    /// Hop 1 returned a billed refusal and hop 2 had not answered, yet the scope already holds
    /// hop 1's priced bill.
    #[tokio::test(start_paused = true)]
    async fn hop_bill_counts_when_the_attempt_is_dropped_mid_call() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let u1 = TokenUsage::new(1_000, 40);
        let c1 = hop_price_table().price("m1", &u1).expect("m1 is priced");
        let service = make_service(stalling_second_hop_chain(u1.clone()));
        let paladin = make_paladin(1);

        let scope = SpendScope::new();
        let cut = tokio::time::timeout(
            Duration::from_millis(500),
            ATTEMPT_SPEND.scope(scope.clone(), service.execute(&paladin, "hi")),
        )
        .await;
        assert!(cut.is_err(), "the attempt was dropped by the deadline");

        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 1, "hop 1's bill is already counted");
        assert_eq!(spend.usage(), &u1);
        assert_eq!(spend.cost(), Some(c1), "priced at m1's own rate");
    }

    /// The engine-facing [`PaladinPort`](paladin_ports::output::paladin_port::PaladinPort) seam
    /// over the real execution service, local to this test (the same minimal adapter
    /// `run::tracer_e2e` uses; no production adapter of this shape exists yet).
    struct PaladinPortAdapter(Arc<PaladinExecutionService>);

    #[async_trait]
    impl paladin_ports::output::paladin_port::PaladinPort for PaladinPortAdapter {
        async fn execute(
            &self,
            paladin: &Paladin,
            input: &str,
        ) -> Result<PaladinResult, PaladinError> {
            self.0.execute(paladin, input).await
        }

        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            unreachable!("this test's WarGraph never streams")
        }

        fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
            Ok(())
        }
    }

    /// WR-03, the literal Battalion case: a real `WarEngine` over the real execution service runs
    /// a one-node Paladin graph whose chain refuses on hop 1 (billed) and stalls on hop 2. The
    /// attempt is cut by the run deadline (variant A) or the idle bound (variant B); the node
    /// fails with the typed timeout and the superstep settle charges hop 1's priced bill once.
    #[tokio::test(start_paused = true)]
    async fn engine_charges_a_hop_bill_when_the_attempt_is_cut_mid_call() {
        use paladin_battalion::engine::{
            EngineLimits, InputMapping, NodeSpec, WarEngine, WarGraph,
        };
        use paladin_core::platform::container::aegis::{Aegis, TimeoutPolicy};
        use paladin_core::platform::container::battlefield::{
            BattlefieldSchema, DispatchRule, FieldName, FieldSpec, StateDelta,
        };
        use paladin_core::platform::container::node_error::{NodeErrorSource, TimeoutKind};
        use paladin_core::platform::container::treasury_ledger::{LedgerScope, SettlementContext};
        use paladin_core::platform::container::waypoint::{NodeId, ThreadId};
        use paladin_storage::waypoint::in_memory::InMemoryWaypointStore;

        let u1 = TokenUsage::new(1_000, 40);
        let c1 = hop_price_table().price("m1", &u1).expect("m1 is priced");

        for (label, run_timeout, idle_timeout, expected_kind) in [
            (
                "run-deadline",
                Duration::from_millis(500),
                None,
                TimeoutKind::Run,
            ),
            (
                "idle-window",
                Duration::from_secs(20),
                Some(Duration::from_millis(250)),
                TimeoutKind::Idle,
            ),
        ] {
            let service = Arc::new(make_service(stalling_second_hop_chain(u1.clone())));
            let port: Arc<dyn paladin_ports::output::paladin_port::PaladinPort> =
                Arc::new(PaladinPortAdapter(service));

            let out = FieldName::new("out").unwrap();
            let schema = BattlefieldSchema::new(vec![FieldSpec::new(
                out.clone(),
                DispatchRule::LastWrite,
                None,
                false,
            )]);
            let mut graph = WarGraph::new(schema, EngineLimits::default());
            let node_id = NodeId::new("scout");
            graph.add_node(
                node_id.clone(),
                NodeSpec::paladin(make_paladin(1), InputMapping::new("go"), out),
            );
            graph.add_entry(node_id.clone());
            graph.set_aegis(
                node_id,
                Aegis {
                    timeout: Some(TimeoutPolicy {
                        run_timeout: Some(run_timeout),
                        idle_timeout,
                    }),
                    ..Default::default()
                },
            );

            let ledger = Arc::new(InMemoryTreasuryLedger::new());
            let run_id = RunId::new_v7();
            let context = SettlementContext {
                scope: LedgerScope::unattributed(),
                run_id: run_id.clone(),
                attempt: 1,
            };
            let engine = WarEngine::new(port, Arc::new(InMemoryWaypointStore::new()))
                .with_treasury_ledger(ledger.clone(), context);
            let outcome = engine
                .start(
                    &graph,
                    ThreadId::new(format!("wr-03-{label}")).unwrap(),
                    StateDelta::new(),
                )
                .await
                .unwrap();

            let node_error = outcome
                .node_error()
                .unwrap_or_else(|| panic!("{label}: expected a timed-out node, got {outcome:?}"));
            assert_eq!(
                node_error.source,
                NodeErrorSource::Timeout(expected_kind),
                "{label}: the typed bound fired"
            );
            let rows = ledger
                .spend(SpendQuery {
                    group_by: SpendGroupBy::Run,
                    run_ids: vec![run_id],
                    ..Default::default()
                })
                .await
                .expect("spend by run succeeds");
            assert_eq!(
                rows.first()
                    .map(|row| (row.amount.clone(), row.settlements)),
                Some((c1.clone(), 1)),
                "{label}: the boundary settles hop 1's priced bill once"
            );
        }
    }

    /// Guard (plan 50-32; green before and after the fix): a call whose retries hop past the
    /// same billed refusal twice counts each hop bill into the attempt scope once and settles
    /// them once, in the call's one row. Hop 1 refuses (billed U1 on `m1`) on every attempt;
    /// hop 2 fails with a 503 on the first attempt and answers on the second.
    #[tokio::test(start_paused = true)]
    async fn hop_bills_are_counted_once_across_the_calls_retries() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};

        let u1 = TokenUsage::new(1_000, 40);
        let u2 = TokenUsage::new(1_000, 2_000);
        let table = hop_price_table();
        let c1 = table.price("m1", &u1).expect("m1 is priced");
        let c2 = table.price("m2", &u2).expect("m2 is priced");
        let two_c1 = c1.checked_add(&c1).expect("one currency");
        let total = two_c1.checked_add(&c2).expect("one currency");

        let llm = priced_refusal_chain(
            vec![Err(billed_refusal("hop1", "m1", u1.clone()))],
            vec![
                Err(LlmError::ProviderError {
                    provider: "hop2".to_string(),
                    status: 503,
                    message: "upstream unavailable".to_string(),
                }),
                Ok(("answer", u2.clone(), None)),
            ],
        );
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        // One reasoning loop, two attempts of its model call: the retry policy (not `max_loops`,
        // which would run a second loop and a second call) allows the second attempt.
        let service = make_service(llm)
            .with_treasury_ledger(ledger.clone(), AgentLoopSettlement::EveryCall)
            .with_middleware(Arc::new(
                crate::application::services::paladin::middleware::ModelRetryMiddleware::new(
                    paladin_core::platform::container::aegis::RetryPolicy {
                        max_attempts: 2,
                        initial_interval: Duration::from_millis(100),
                        jitter: false,
                        ..Default::default()
                    },
                ),
            ));

        let scope = SpendScope::new();
        let result = ATTEMPT_SPEND
            .scope(scope.clone(), service.execute(&make_paladin(1), "hi"))
            .await
            .expect("the retry is served by hop 2");

        let mut all = u1.clone();
        all += u1;
        all += u2;
        assert_eq!(result.usage, all);
        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 3, "two hop bills and the served call");
        assert_eq!(spend.usage(), &all);
        assert_eq!(spend.cost(), Some(total));

        let by_run = ledger
            .spend(SpendQuery {
                group_by: SpendGroupBy::Run,
                ..Default::default()
            })
            .await
            .expect("spend by run succeeds");
        assert_eq!(by_run.len(), 1);
        assert_eq!(by_run[0].settlements, 1, "one row for the one call");
        assert_eq!(
            spend_by_model(&ledger).await,
            BTreeMap::from([
                ("m1".to_string(), (two_c1.nanos(), 1)),
                ("m2".to_string(), (c2.nanos(), 1)),
            ])
        );
    }
}

/// Phase 41 D-18: the allowance warnings an HTTP agent-route admission won travel in
/// `RunScope::allowance_warnings`; the execution service emits them once through its trace
/// emitter and the streamed final chunk's `ExecutionMetadata` carries the herald line.
/// ALLOW-05 "works alongside, replaces none" (ROADMAP success criterion 3), proven on a real
/// service: the Treasurer's derived budget composes with the Commissary's input-side rationing
/// instead of replacing it (Phase 42 D-11).
#[cfg(test)]
mod derived_budget_tests {
    use super::*;
    use crate::application::services::paladin::middleware::TokenBudget;
    use crate::application::services::sanctum::RagConfig;
    use crate::config::agent_runtime::TokenBudgetConfig;
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use crate::core::platform::container::sanctum::{MemoryBuilder, MemoryType, SanctumEntry};
    use crate::infrastructure::adapters::sanctum::InMemorySanctum;
    use async_trait::async_trait;
    use chrono::{TimeZone, Utc};
    use paladin_core::platform::container::allowance::{
        AllowanceLimitKind, AllowanceRefusal, AllowanceScopeKind, DerivedTokenBudget,
    };
    use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    use paladin_llm::mock::MockLlmAdapter;
    use paladin_ports::output::embedding_port::{Embedding, EmbeddingError, EmbeddingPort};
    use paladin_ports::output::paladin_port::StopReason;
    use paladin_ports::output::sanctum_port::SanctumPort;

    /// The query used for every run: it starts with none of `A`/`B`/`C`, so the deterministic
    /// embedding gives it the highest-scoring memory's own vector.
    const QUERY: &str = "find the relevant memories";

    /// A deterministic, reproducible embedding port (a test-local copy of the one in
    /// `tests/integration/rag_commissary_test.rs`): content starting with `A`/`B`/`C` maps to a
    /// fixed vector at decreasing cosine similarity to the query vector.
    struct DeterministicEmbeddingPort;

    #[async_trait]
    impl EmbeddingPort for DeterministicEmbeddingPort {
        async fn embed_text(&self, text: &str) -> Result<Embedding, EmbeddingError> {
            let vector = if text.starts_with('A') {
                vec![1.0, 0.0, 0.0]
            } else if text.starts_with('B') {
                vec![0.8, 0.6, 0.0]
            } else if text.starts_with('C') {
                vec![0.6, 0.8, 0.0]
            } else {
                vec![1.0, 0.0, 0.0]
            };
            Ok(Embedding {
                vector,
                model: "deterministic-mock".to_string(),
                dimension: 3,
                token_count: Some(10),
            })
        }

        async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Embedding>, EmbeddingError> {
            let mut out = Vec::with_capacity(texts.len());
            for text in texts {
                out.push(self.embed_text(text).await?);
            }
            Ok(out)
        }

        fn dimension(&self) -> usize {
            3
        }

        fn model_name(&self) -> &str {
            "deterministic-mock"
        }
    }

    /// Embed `content` and store it in `sanctum` as one of `paladin_id`'s memories.
    async fn store_memory(
        sanctum: &Arc<dyn SanctumPort>,
        embedding: &Arc<dyn EmbeddingPort>,
        paladin_id: &str,
        content: &str,
    ) {
        let memory = MemoryBuilder::new(paladin_id.to_string(), content.to_string())
            .memory_type(MemoryType::Semantic)
            .importance(0.8)
            .build()
            .expect("a test memory builds");
        let embedded = embedding
            .embed_text(content)
            .await
            .expect("the deterministic embedding never fails");
        let entry = SanctumEntry::new(memory, embedded.vector).expect("a sanctum entry builds");
        sanctum.store(entry).await.expect("the entry is stored");
    }

    /// The Commissary's shed-forcing fixture: three memories of 987 / 654 / 321 bytes under a
    /// 233-token RAG budget (the figures `rag_commissary_test.rs` proves force a shed).
    async fn rag_service(paladin_id: &str) -> Arc<RagRetrievalService> {
        let sanctum: Arc<dyn SanctumPort> = Arc::new(InMemorySanctum::new(100));
        let embedding: Arc<dyn EmbeddingPort> = Arc::new(DeterministicEmbeddingPort);
        store_memory(&sanctum, &embedding, paladin_id, &"A".repeat(987)).await;
        store_memory(&sanctum, &embedding, paladin_id, &"B".repeat(654)).await;
        store_memory(&sanctum, &embedding, paladin_id, &"C".repeat(321)).await;
        let config = RagConfig {
            max_tokens: 233,
            min_similarity: 0.0,
            top_k: 10,
            ..RagConfig::default()
        };
        Arc::new(RagRetrievalService::new(sanctum, embedding, config))
    }

    fn paladin(max_loops: u32) -> Paladin {
        let data = PaladinData {
            system_prompt: "You are a helpful assistant".to_string(),
            max_loops: MaxLoops::Fixed(max_loops),
            ..Default::default()
        };
        Entity::new(data, Some("BudgetPaladin".to_string()))
    }

    fn derived(max_tokens: u32) -> DerivedTokenBudget {
        let usd = CurrencyCode::new("USD").expect("USD is valid");
        DerivedTokenBudget::new(
            max_tokens,
            AllowanceRefusal {
                scope_kind: AllowanceScopeKind::Tenant,
                limit_kind: AllowanceLimitKind::Lifetime,
                balance: Cost::new(1_000, usd.clone()),
                ceiling: Cost::new(1_000, usd),
                window: None,
                evaluated_at: Utc
                    .with_ymd_and_hms(2026, 10, 6, 12, 0, 0)
                    .single()
                    .expect("valid instant"),
            },
        )
    }

    /// One service with RAG retrieval attached and the one `TokenBudget` installed (operator
    /// figure off, so only the Treasurer's derived figure can bind).
    async fn service_with_rag(
        llm: Arc<MockLlmAdapter>,
        paladin_id: &str,
    ) -> PaladinExecutionService {
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        )
        .with_rag_retrieval(rag_service(paladin_id).await)
        .with_middleware(Arc::new(TokenBudget::new(TokenBudgetConfig {
            enabled: false,
            max_tokens: 1,
        })))
    }

    /// One run through the real service. A run carrying a derived figure is cut by the one
    /// `TokenBudget` on the OUTPUT side after the crossing response, while the SAME run's INPUT
    /// side was already rationed by the Commissary: the RAG context that reached the prompt the
    /// model received was shed to its budget and carries the Commissary's own shared omission
    /// marker. Neither limit replaced the other; and the same run without a derived figure sees
    /// the identical first prompt and is not halted.
    #[tokio::test]
    async fn derived_budget_composes_with_the_commissary_rationed_rag_context() {
        let agent = paladin(3);
        let paladin_id = agent.uuid.to_string();

        // What the Commissary alone does for this fixture: the shed count and allotted budget
        // the shared omission marker is built from.
        let retrieval = rag_service(&paladin_id)
            .await
            .retrieve_context(&paladin_id, QUERY)
            .await
            .expect("retrieval succeeds");
        assert!(
            !retrieval.shed.is_empty(),
            "the fixture's small budget must force the Commissary to shed"
        );
        let marker = rag_omission_marker(retrieval.shed.len(), retrieval.allotted_tokens);

        // Run 1: a derived figure of 50 against a model that reports 100 tokens per response.
        let llm = Arc::new(
            MockLlmAdapter::new()
                .with_response("chunk")
                .with_token_usage(0, 100, 100),
        );
        let service = service_with_rag(llm.clone(), &paladin_id).await;
        let scope = RunScope::default().with_derived_token_budget(derived(50));
        let halted = service
            .execute_scoped(&agent, QUERY, None, &scope)
            .await
            .expect("the run ends gracefully");

        // Output side: the derived budget cut the run after the crossing response.
        assert_eq!(
            llm.call_count(),
            1,
            "cut after the first, crossing response"
        );
        assert!(
            matches!(halted.stop_reason, StopReason::AllowanceHalted(_)),
            "got {:?}",
            halted.stop_reason
        );
        assert!(!halted.stop_reason.is_successful());
        assert!(
            halted.output.contains("chunk"),
            "the crossing response is kept"
        );

        // Input side: the prompt the model received carries the rationed RAG context.
        let first_prompt = llm.last_prompt().expect("one model call was made");
        assert!(
            first_prompt.contains("## Relevant Context from Memory"),
            "the RAG section reached the prompt: {first_prompt}"
        );
        assert!(
            first_prompt.contains(&marker),
            "the Commissary's shared omission marker {marker:?} reached the prompt: {first_prompt}"
        );

        // The same run without a derived figure: identical first prompt, not halted.
        let llm_plain = Arc::new(
            MockLlmAdapter::new()
                .with_response("chunk")
                .with_token_usage(0, 100, 100),
        );
        let plain_agent = paladin(1);
        // Same paladin identity so the memories (keyed by it) retrieve identically.
        let plain_agent = Entity {
            uuid: agent.uuid,
            ..plain_agent
        };
        let plain_service = service_with_rag(llm_plain.clone(), &paladin_id).await;
        let plain = plain_service
            .execute_scoped(&plain_agent, QUERY, None, &RunScope::default())
            .await
            .expect("the run completes");

        assert!(
            !matches!(plain.stop_reason, StopReason::AllowanceHalted(_)),
            "no derived figure, so the allowance never halts: {:?}",
            plain.stop_reason
        );
        assert_eq!(
            llm_plain.last_prompt().expect("one model call was made"),
            first_prompt,
            "a derived figure never changes what the Commissary dispenses"
        );
    }
}

#[cfg(test)]
mod allowance_warning_tests {
    use super::*;
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use paladin_core::platform::container::allowance::{AllowanceLimitKind, AllowanceScopeKind};
    use paladin_core::platform::container::cost::CurrencyCode;
    use paladin_core::platform::container::waypoint::ThreadId;
    use paladin_herald::MarkdownHerald;
    use paladin_herald::markdown_herald::MarkdownHeraldConfig;
    use paladin_llm::mock::MockLlmAdapter;
    use paladin_ports::output::trace_sink_port::{
        StandaloneEmitter, TraceRecord, TraceSink, TraceSinkError,
    };

    #[derive(Default)]
    struct RecordingSink {
        events: std::sync::Mutex<Vec<TraceRecord>>,
    }

    #[async_trait::async_trait]
    impl TraceSink for RecordingSink {
        async fn on_event(&self, record: TraceRecord) -> Result<(), TraceSinkError> {
            self.events.lock().unwrap().push(record);
            Ok(())
        }
    }

    /// The sink drains on its own schedule: wait (bounded) for `expected` records.
    async fn records_eventually(sink: &RecordingSink, expected: usize) -> Vec<TraceRecord> {
        for _ in 0..300 {
            let events = sink.events.lock().unwrap().clone();
            if events.len() >= expected {
                return events;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        sink.events.lock().unwrap().clone()
    }

    fn warning() -> AllowanceWarning {
        let usd = CurrencyCode::new("USD").unwrap();
        AllowanceWarning {
            scope_kind: AllowanceScopeKind::Tenant,
            limit_kind: AllowanceLimitKind::Lifetime,
            balance: Cost::new(20_500_000_000, usd.clone()),
            ceiling: Cost::new(25_000_000_000, usd),
            window_start: None,
            window_end: None,
            warn_at: 80,
        }
    }

    fn paladin() -> Paladin {
        let data = PaladinData {
            system_prompt: "system".to_string(),
            model: "gpt-4o-mini".to_string(),
            max_loops: MaxLoops::Fixed(1),
            ..Default::default()
        };
        Entity::new(data, None)
    }

    fn service() -> PaladinExecutionService {
        let llm: Arc<dyn LlmPort> = Arc::new(MockLlmAdapter::new().with_response("answer"));
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        )
        .with_herald(Arc::new(MarkdownHerald::with_config(
            MarkdownHeraldConfig {
                include_colors: false,
                heading_level: 2,
            },
        )))
    }

    fn emitter_over(sink: &Arc<RecordingSink>) -> Arc<dyn TraceEmitter> {
        Arc::new(StandaloneEmitter::new(
            ThreadId::new("allowance-warning-test").unwrap(),
            None,
            Some(sink.clone() as Arc<dyn TraceSink>),
        ))
    }

    #[tokio::test]
    async fn scoped_execute_emits_scope_allowance_warnings_through_the_emitter() {
        let sink = Arc::new(RecordingSink::default());
        let service = service().with_trace_emitter(emitter_over(&sink));
        let scope = RunScope::default().with_allowance_warnings(vec![warning()]);

        let result = PaladinExecutorPort::execute_scoped(&service, &paladin(), "hi", &scope)
            .await
            .unwrap();
        assert_eq!(result.output, "answer");

        let events = records_eventually(&sink, 1).await;
        let warnings: Vec<_> = events
            .iter()
            .filter_map(|r| AllowanceWarning::from_trace_event(&r.event))
            .collect();
        assert_eq!(warnings, vec![warning()], "exactly one warning: {events:?}");
    }

    #[tokio::test]
    async fn scoped_execute_without_an_emitter_ignores_allowance_warnings() {
        let service = service();
        let scope = RunScope::default().with_allowance_warnings(vec![warning()]);

        let with = PaladinExecutorPort::execute_scoped(&service, &paladin(), "hi", &scope)
            .await
            .unwrap();
        let without =
            PaladinExecutorPort::execute_scoped(&service, &paladin(), "hi", &RunScope::default())
                .await
                .unwrap();
        assert_eq!(with.output, without.output);
        assert_eq!(with.usage, without.usage);
    }

    #[tokio::test]
    async fn scoped_execute_with_no_warnings_emits_no_allowance_event() {
        let sink = Arc::new(RecordingSink::default());
        let service = service().with_trace_emitter(emitter_over(&sink));

        PaladinExecutorPort::execute_scoped(&service, &paladin(), "hi", &RunScope::default())
            .await
            .unwrap();

        let events = sink.events.lock().unwrap().clone();
        assert!(
            events
                .iter()
                .all(|r| AllowanceWarning::from_trace_event(&r.event).is_none()),
            "{events:?}"
        );
    }

    /// Drain a scoped stream and return its final chunk's metadata.
    async fn final_chunk_metadata(
        service: &PaladinExecutionService,
        scope: &RunScope,
    ) -> ChunkMetadata {
        let mut stream =
            StreamingExecutorPort::execute_stream_scoped(service, &paladin(), "hi", scope)
                .await
                .unwrap();
        loop {
            let chunk = stream
                .recv()
                .await
                .expect("stream must emit a final chunk")
                .unwrap();
            if chunk.is_final {
                return chunk.metadata.expect("the final chunk carries metadata");
            }
        }
    }

    #[tokio::test]
    async fn streamed_final_chunk_metadata_carries_allowance_warnings() {
        let service = service();
        let scope = RunScope::default().with_allowance_warnings(vec![warning()]);

        let metadata = final_chunk_metadata(&service, &scope).await;
        let execution = metadata
            .execution
            .expect("the final chunk carries ExecutionMetadata");
        assert_eq!(
            execution.allowance_warning_display().as_deref(),
            Some("\u{26A0} allowance: 82% of 25.0000 USD (tenant, lifetime cap)")
        );
        let text = service
            .finalize_stream_output(&execution)
            .unwrap()
            .expect("a herald is configured");
        assert_eq!(text.matches("allowance:").count(), 1, "{text}");

        // A scope without a warning renders no allowance line at all.
        let plain = final_chunk_metadata(&service, &RunScope::default())
            .await
            .execution
            .expect("the final chunk carries ExecutionMetadata");
        assert_eq!(plain.allowance_warning_display(), None);
    }

    #[tokio::test]
    async fn streamed_scope_warnings_are_emitted_once_through_the_emitter() {
        let sink = Arc::new(RecordingSink::default());
        let service = service().with_trace_emitter(emitter_over(&sink));
        let scope = RunScope::default().with_allowance_warnings(vec![warning()]);

        let _ = final_chunk_metadata(&service, &scope).await;

        let events = records_eventually(&sink, 2).await;
        let count = events
            .iter()
            .filter(|r| AllowanceWarning::from_trace_event(&r.event).is_some())
            .count();
        assert_eq!(count, 1, "{events:?}");
    }
}

/// Phase 51 (plan 51-07, D-00e): the agent's reasoning effort and fallback ride on every
/// request the execution service builds, and nothing is set when the agent set nothing.
#[cfg(test)]
mod reasoning_wiring_tests {
    use super::*;
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use crate::core::platform::container::reasoning::{ReasoningEffort, ReasoningFallback};
    use paladin_llm::mock::MockLlmAdapter;

    fn paladin(effort: Option<ReasoningEffort>, fallback: Option<ReasoningFallback>) -> Paladin {
        let data = PaladinData {
            system_prompt: "You are a helpful assistant".to_string(),
            max_loops: MaxLoops::Fixed(1),
            reasoning_effort: effort,
            reasoning_fallback: fallback,
            ..Default::default()
        };
        Entity::new(data, Some("ReasoningPaladin".to_string()))
    }

    fn service(llm: Arc<MockLlmAdapter>) -> PaladinExecutionService {
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        )
    }

    #[tokio::test]
    async fn the_loop_request_carries_the_agents_effort_and_fallback() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("ack"));
        let agent = paladin(
            Some(ReasoningEffort::High),
            Some(ReasoningFallback::NearestLower),
        );

        service(llm.clone()).execute(&agent, "hi").await.unwrap();

        let request = llm.last_request().expect("the model was called");
        assert_eq!(request.reasoning, Some(ReasoningEffort::High));
        assert_eq!(
            request.reasoning_fallback,
            Some(ReasoningFallback::NearestLower)
        );
    }

    #[tokio::test]
    async fn an_agent_with_no_effort_builds_a_request_with_none() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("ack"));

        service(llm.clone())
            .execute(&paladin(None, None), "hi")
            .await
            .unwrap();

        let request = llm.last_request().expect("the model was called");
        assert_eq!(request.reasoning, None);
        assert_eq!(request.reasoning_fallback, None);
    }

    #[tokio::test]
    async fn the_retry_request_carries_the_agents_effort_and_fallback() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("ack"));
        let agent = paladin(
            Some(ReasoningEffort::Medium),
            Some(ReasoningFallback::NearestHigher),
        );

        service(llm.clone())
            .execute_with_retry(&agent, "hi", uuid::Uuid::new_v4(), 0)
            .await
            .unwrap();

        let request = llm.last_request().expect("the model was called");
        assert_eq!(request.reasoning, Some(ReasoningEffort::Medium));
        assert_eq!(
            request.reasoning_fallback,
            Some(ReasoningFallback::NearestHigher)
        );

        let plain = Arc::new(MockLlmAdapter::new().with_response("ack"));
        service(plain.clone())
            .execute_with_retry(&paladin(None, None), "hi", uuid::Uuid::new_v4(), 0)
            .await
            .unwrap();
        let request = plain.last_request().expect("the model was called");
        assert_eq!(request.reasoning, None);
        assert_eq!(request.reasoning_fallback, None);
    }

    async fn drain(service: &PaladinExecutionService, agent: &Paladin) {
        let mut stream = service.execute_stream(agent, "hi").await.unwrap();
        while let Some(chunk) = stream.recv().await {
            if chunk.unwrap().is_final {
                break;
            }
        }
    }

    #[tokio::test]
    async fn the_streaming_request_carries_the_agents_effort_and_fallback_only_when_set() {
        let llm = Arc::new(MockLlmAdapter::new().with_response("streamed"));
        let agent = paladin(
            Some(ReasoningEffort::XHigh),
            Some(ReasoningFallback::NearestLower),
        );
        drain(&service(llm.clone()), &agent).await;
        let request = llm.last_request().expect("the model was called");
        assert_eq!(request.reasoning, Some(ReasoningEffort::XHigh));
        assert_eq!(
            request.reasoning_fallback,
            Some(ReasoningFallback::NearestLower)
        );

        let plain = Arc::new(MockLlmAdapter::new().with_response("streamed"));
        drain(&service(plain.clone()), &paladin(None, None)).await;
        let request = plain.last_request().expect("the model was called");
        assert_eq!(request.reasoning, None);
        assert_eq!(request.reasoning_fallback, None);
    }

    /// Research Pitfall 11 / D-11: the reasoning keys start with `paladin.`, so the run-level
    /// merge carries them, the latest call's value winning.
    #[test]
    fn run_metadata_keeps_the_latest_calls_reasoning_keys() {
        use paladin_core::platform::container::reasoning::{
            REASONING_EFFECTIVE_METADATA_KEY, REASONING_REQUESTED_METADATA_KEY,
        };
        let call = |requested: &str, effective: &str| -> HashMap<String, String> {
            HashMap::from([
                (
                    REASONING_REQUESTED_METADATA_KEY.to_string(),
                    requested.to_string(),
                ),
                (
                    REASONING_EFFECTIVE_METADATA_KEY.to_string(),
                    effective.to_string(),
                ),
            ])
        };
        let mut merged = BTreeMap::new();
        PaladinExecutionService::merge_run_metadata(&mut merged, &call("high", "high"));
        PaladinExecutionService::merge_run_metadata(&mut merged, &call("high", "medium"));
        assert_eq!(
            merged
                .get(REASONING_REQUESTED_METADATA_KEY)
                .map(String::as_str),
            Some("high")
        );
        assert_eq!(
            merged
                .get(REASONING_EFFECTIVE_METADATA_KEY)
                .map(String::as_str),
            Some("medium")
        );
    }
}

/// Phase 66 D-21 (plan 66-20): the Paladin execution wall clock (`max_loops * 60 s`) and its
/// vision twin never report a cut Responses send as a retryable `Timeout`.
///
/// Every test runs on a paused clock: the 60 s bound elapses in virtual time, and the model port
/// is a stub that arms a send in flight exactly as the Responses adapter does.
#[cfg(test)]
mod no_resend_tests {
    use super::*;
    use crate::core::base::entity::Entity;
    use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
    use async_trait::async_trait;
    use paladin_core::platform::container::token_usage::TokenUsage;
    use paladin_ports::output::llm_port::{
        FinishReason, LlmError, LlmPort, LlmRequest, LlmResponse, ProviderCapabilities,
        StreamingResponse,
    };
    use paladin_ports::output::spend_scope::{SpendScope, mark_send_in_flight};
    use uuid::Uuid;

    /// What a [`SendingLlmPort`] does after arming a send.
    #[derive(Clone, Copy)]
    enum Then {
        /// Never answer: the wall clock cuts the call while the send is armed.
        Hang,
        /// Answer after the delay, settling the send first (its outcome was read).
        SettleAfter(Duration),
        /// Hang without ever marking a send (the chat-wire or pre-send shape).
        HangUnmarked,
    }

    /// A model port whose behaviour is chosen by the request's model name, so two executions
    /// polled in one task can behave differently without depending on poll order.
    struct SendingLlmPort {
        by_model: HashMap<String, Then>,
        record_spend_first: bool,
    }

    impl SendingLlmPort {
        fn new(entries: &[(&str, Then)]) -> Self {
            Self {
                by_model: entries.iter().map(|(m, t)| (m.to_string(), *t)).collect(),
                record_spend_first: false,
            }
        }

        fn recording_spend(mut self) -> Self {
            self.record_spend_first = true;
            self
        }
    }

    #[async_trait]
    impl LlmPort for SendingLlmPort {
        async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
            if self.record_spend_first {
                let _ = record_incurred_spend(&TokenUsage::new(10, 5), None);
            }
            let then = self
                .by_model
                .get(&request.model)
                .copied()
                .unwrap_or(Then::HangUnmarked);
            match then {
                Then::HangUnmarked => std::future::pending().await,
                Then::Hang => {
                    let _armed = mark_send_in_flight();
                    std::future::pending().await
                }
                Then::SettleAfter(delay) => {
                    let armed = mark_send_in_flight();
                    sleep(delay).await;
                    armed.settle();
                    Ok(LlmResponse {
                        id: Uuid::new_v4(),
                        request_id: request.id,
                        model: request.model,
                        content: "done".to_string(),
                        finish_reason: FinishReason::Stop,
                        usage: TokenUsage::new(1, 1),
                        cost: None,
                        created_at: chrono::Utc::now(),
                        metadata: HashMap::new(),
                        function_call: None,
                        reasoning: None,
                    })
                }
            }
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            unimplemented!("these tests drive the buffered path only")
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![])
        }

        fn get_provider_name(&self) -> &'static str {
            "sending-stub"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    fn make_service(llm: Arc<dyn LlmPort>) -> PaladinExecutionService {
        PaladinExecutionService::new(
            llm,
            Arc::new(CircuitBreaker::new(5, 3, Duration::from_secs(60))),
            None,
            None,
        )
    }

    fn make_paladin(model: &str) -> Paladin {
        let data = PaladinData {
            system_prompt: "system".to_string(),
            model: model.to_string(),
            max_loops: MaxLoops::Fixed(1),
            ..Default::default()
        };
        Entity::new(data, None)
    }

    /// D-21: the wall clock cut a call that marked a send in flight, so the failure is the
    /// `Permanent` `LlmFailure` no retry layer re-sends, not the `Transient` `Timeout`.
    #[tokio::test(start_paused = true)]
    async fn a_wall_clock_that_cuts_a_marked_send_is_a_permanent_llm_failure() {
        let service = make_service(Arc::new(SendingLlmPort::new(&[("pro", Then::Hang)])));

        let error = service
            .execute(&make_paladin("pro"), "hi")
            .await
            .expect_err("the 60 s wall clock cuts the call");

        assert!(
            matches!(error, PaladinError::LlmFailure { .. }),
            "got {error:?}"
        );
        assert_eq!(error.transience(), Transience::Permanent);
    }

    /// Control: nothing was sent, so the wall clock keeps today's `Transient` `Timeout`.
    #[tokio::test(start_paused = true)]
    async fn a_wall_clock_that_cuts_no_send_is_still_a_transient_timeout() {
        let service = make_service(Arc::new(SendingLlmPort::new(&[(
            "chat",
            Then::HangUnmarked,
        )])));

        let error = service
            .execute(&make_paladin("chat"), "hi")
            .await
            .expect_err("the 60 s wall clock cuts the call");

        assert!(matches!(error, PaladinError::Timeout(_)), "got {error:?}");
        assert_eq!(error.transience(), Transience::Transient);
    }

    /// The call's own scope shares the enclosing scope's spend and counts upward, so an enclosing
    /// reader (the engine, the legacy attempt runner) still sees what the call recorded and the
    /// send it left cut.
    #[tokio::test(start_paused = true)]
    async fn the_enclosing_scope_still_receives_spend_and_the_cut_send() {
        let service = make_service(Arc::new(
            SendingLlmPort::new(&[("pro", Then::Hang)]).recording_spend(),
        ));
        let outer = SpendScope::new();

        let result = ATTEMPT_SPEND
            .scope(outer.clone(), service.execute(&make_paladin("pro"), "hi"))
            .await;

        assert!(result.is_err());
        assert_eq!(outer.snapshot().calls(), 1, "spend is not shadowed");
        assert_eq!(
            outer.sends_cut_in_flight(),
            1,
            "the enclosing reader sees the cut"
        );
    }

    /// Two executions polled in one task share one enclosing scope. The first arms a send that
    /// settles at 30 s; the second arms one that never completes. A before/after reading of the
    /// shared scope would see the first's settled send and hide the second's cut; the call's own
    /// scope does not (plan 66-19 rule).
    #[tokio::test(start_paused = true)]
    async fn a_peer_whose_send_settles_does_not_hide_this_calls_cut() {
        let service = make_service(Arc::new(SendingLlmPort::new(&[
            ("settles", Then::SettleAfter(Duration::from_secs(30))),
            ("hangs", Then::Hang),
        ])));
        let peer = make_paladin("settles");
        let this = make_paladin("hangs");
        let outer = SpendScope::new();

        let (peer_result, this_result) = ATTEMPT_SPEND
            .scope(outer.clone(), async {
                tokio::join!(service.execute(&peer, "hi"), service.execute(&this, "hi"))
            })
            .await;

        assert!(peer_result.is_ok(), "the peer's send settled at 30 s");
        let error = this_result.expect_err("this call's send was cut at 60 s");
        assert!(
            matches!(error, PaladinError::LlmFailure { .. }),
            "got {error:?}"
        );
        assert_eq!(error.transience(), Transience::Permanent);
    }

    /// The opposite direction: a peer whose send is cut must not make a call that sent nothing
    /// `Permanent`.
    #[tokio::test(start_paused = true)]
    async fn a_peer_that_is_cut_does_not_make_an_unsent_call_permanent() {
        let service = make_service(Arc::new(SendingLlmPort::new(&[
            ("hangs", Then::Hang),
            ("chat", Then::HangUnmarked),
        ])));
        let peer = make_paladin("hangs");
        let this = make_paladin("chat");

        let (_peer_result, this_result) = ATTEMPT_SPEND
            .scope(SpendScope::new(), async {
                tokio::join!(service.execute(&peer, "hi"), service.execute(&this, "hi"))
            })
            .await;

        let error = this_result.expect_err("this call is cut at 60 s");
        assert!(matches!(error, PaladinError::Timeout(_)), "got {error:?}");
        assert_eq!(error.transience(), Transience::Transient);
    }

    #[cfg(feature = "vision")]
    mod vision {
        use super::*;
        use crate::core::platform::container::vision::{ImageDetail, VisionContent};
        use paladin_ports::output::vision_port::{VisionPort, VisionResult};

        /// A vision adapter that optionally arms a send, then never answers.
        struct HangingVisionPort {
            marks: bool,
        }

        #[async_trait]
        impl VisionPort for HangingVisionPort {
            async fn analyze_image(
                &self,
                _prompt: &str,
                _images: Vec<VisionContent>,
                _model: &str,
                _max_tokens: Option<u32>,
            ) -> Result<VisionResult, crate::core::platform::container::vision::VisionError>
            {
                let _armed = self.marks.then(mark_send_in_flight);
                std::future::pending().await
            }

            fn is_vision_model(&self, _model: &str) -> bool {
                true
            }

            fn provider_name(&self) -> &str {
                "openai"
            }
        }

        /// A vision adapter answering with the error the OpenAI adapter returns for a
        /// Responses-wire post-send failure: `VisionError::PostSendFailure` carrying the
        /// `LlmError::PostSendFailure` text (plan 66-22).
        struct PostSendFailingVisionPort;

        #[async_trait]
        impl VisionPort for PostSendFailingVisionPort {
            async fn analyze_image(
                &self,
                _prompt: &str,
                _images: Vec<VisionContent>,
                _model: &str,
                _max_tokens: Option<u32>,
            ) -> Result<VisionResult, crate::core::platform::container::vision::VisionError>
            {
                let source = LlmError::post_send_failure("openai", "gpt-5.5-pro", "overloaded");
                Err(
                    crate::core::platform::container::vision::VisionError::PostSendFailure(
                        source.to_string(),
                    ),
                )
            }

            fn is_vision_model(&self, _model: &str) -> bool {
                true
            }

            fn provider_name(&self) -> &str {
                "openai"
            }
        }

        /// A buffered LLM port that only reports vision support.
        struct VisionCapableLlmPort;

        #[async_trait]
        impl LlmPort for VisionCapableLlmPort {
            async fn generate(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
                unimplemented!()
            }

            async fn generate_stream(
                &self,
                _request: LlmRequest,
            ) -> Result<
                Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
                LlmError,
            > {
                unimplemented!()
            }

            async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
                Ok(true)
            }

            async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
                Ok(vec![])
            }

            fn get_provider_name(&self) -> &'static str {
                "vision-stub"
            }

            fn get_capabilities(&self) -> ProviderCapabilities {
                ProviderCapabilities {
                    supports_vision: true,
                    ..ProviderCapabilities::default()
                }
            }
        }

        async fn run_vision(marks: bool) -> Result<PaladinResult, PaladinError> {
            let service = make_service(Arc::new(VisionCapableLlmPort))
                .with_vision_adapter("openai".to_string(), Arc::new(HangingVisionPort { marks }));
            let data = PaladinData {
                vision_enabled: true,
                model: "gpt-4o-mini".to_string(),
                max_loops: MaxLoops::Fixed(1),
                ..Default::default()
            };
            let paladin = Entity::new(data, Some("VisionPaladin".to_string()));
            let images = vec![VisionContent::ImageUrl {
                url: "https://example.com/image.jpg".to_string(),
                detail: ImageDetail::Auto,
            }];
            service
                .execute_with_vision(&paladin, "What is in this image?", images)
                .await
        }

        /// Plan 66-22 (WR-06, D-23): a vision post-send failure reaches `execute_with_vision` as
        /// `VisionError::PostSendFailure`, which maps to `PaladinError::LlmFailure` with
        /// `Transience::Permanent`, so no `TransientAndUnknown` retry layer re-sends a
        /// possibly-billed pro call (before the owner's 2026-12-12 choice it fell into the
        /// catch-all arm as `ExecutionError` with `Transience::Unknown`).
        #[tokio::test]
        async fn execute_with_vision_maps_a_vision_post_send_failure() {
            let service = make_service(Arc::new(VisionCapableLlmPort))
                .with_vision_adapter("openai".to_string(), Arc::new(PostSendFailingVisionPort));
            let data = PaladinData {
                vision_enabled: true,
                model: "gpt-4o-mini".to_string(),
                max_loops: MaxLoops::Fixed(1),
                ..Default::default()
            };
            let paladin = Entity::new(data, Some("VisionPaladin".to_string()));
            let images = vec![VisionContent::ImageUrl {
                url: "https://example.com/image.jpg".to_string(),
                detail: ImageDetail::Auto,
            }];

            let error = service
                .execute_with_vision(&paladin, "What is in this image?", images)
                .await
                .expect_err("a post-send failure is an error");
            assert!(
                matches!(
                    &error,
                    PaladinError::LlmFailure { status: None, provider: Some(p), message, .. }
                        if p == "openai" && message.contains("was not re-sent")
                ),
                "got {error:?}"
            );
            assert_eq!(error.transience(), Transience::Permanent);
        }

        #[tokio::test(start_paused = true)]
        async fn a_vision_bound_that_cuts_a_marked_send_is_a_permanent_llm_failure() {
            let error = run_vision(true).await.expect_err("the 60 s bound cuts it");
            assert!(
                matches!(error, PaladinError::LlmFailure { .. }),
                "got {error:?}"
            );
            assert_eq!(error.transience(), Transience::Permanent);
        }

        #[tokio::test(start_paused = true)]
        async fn a_vision_bound_that_cuts_no_send_keeps_its_execution_error() {
            let error = run_vision(false).await.expect_err("the 60 s bound cuts it");
            assert!(
                matches!(&error, PaladinError::ExecutionError(m) if m.contains("timed out")),
                "got {error:?}"
            );
        }
    }
}
