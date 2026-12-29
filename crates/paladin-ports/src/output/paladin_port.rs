//! Paladin Port - AI Agent Execution Abstraction
//!
//! This module defines the output port (interface) for Paladin agent execution following
//! Hexagonal Architecture principles. The `PaladinPort` trait provides a clean abstraction
//! that allows the application layer to execute Paladin agents without being coupled to
//! specific LLM providers or execution strategies.
//!
//! # Purpose
//!
//! The Paladin port enables the orchestration layer (Battalions, Commanders, etc.) to execute
//! individual Paladin agents while maintaining a clean separation between the domain logic
//! (what a Paladin is) and the execution logic (how it runs). This allows you to:
//!
//! - Execute Paladin agents with different LLM providers (OpenAI, DeepSeek, Anthropic)
//! - Switch between synchronous and streaming execution modes
//! - Test agent logic without real LLM calls
//! - Implement retry logic, caching, or other middleware consistently
//! - Track execution metadata (tokens, time, loops, stop reasons)
//! - Support autonomous planning and agent handoffs
//!
//! # Hexagonal Architecture (Ports & Adapters)
//!
//! ```text
//! ┌──────────────────────────────────────────────────────────────┐
//! │                    Application Layer                          │
//! │  ┌────────────────────────────────────────────────────────┐  │
//! │  │  Battalion Orchestration                                │  │
//! │  │  - Formation (sequential execution)                     │  │
//! │  │  - Phalanx (parallel execution)                         │  │
//! │  │  - Campaign (graph/DAG execution)                       │  │
//! │  │  - Chain of Command (hierarchical delegation)           │  │
//! │  └─────────────────────┬────────────────────────────────────┘  │
//! │                        │                                       │
//! │                        ↓                                       │
//! │  ┌────────────────────────────────────────────────────────┐  │
//! │  │  PaladinPort (trait)                                    │  │
//! │  │  - execute()                                            │  │
//! │  │  - execute_stream()                                     │  │
//! │  │  - validate()                                           │  │
//! │  └────────────────────┬───────────────────────────────────┘  │
//! └─────────────────────────┼────────────────────────────────────┘
//!                          │
//!                          ↓
//!   ┌──────────────────────────────────────────────────────────┐
//!   │  PaladinExecutionService (adapter)                        │
//!   │  - LlmPort integration                                    │
//!   │  - GarrisonPort (memory)                                  │
//!   │  - ArsenalPort (tools)                                    │
//!   │  - Autonomous planning & handoff logic                    │
//!   └──────────────────────────────────────────────────────────┘
//! ```
//!
//! # Paladin Execution Model
//!
//! A Paladin executes in a reasoning loop:
//!
//! 1. **Build Prompt**: System prompt + Garrison context + User input
//! 2. **LLM Call**: Generate response via LlmPort
//! 3. **Check Stop Conditions**: Stop words, max loops, timeout
//! 4. **Tool Execution**: If response contains tool calls, execute via Arsenal
//! 5. **Update Context**: Store results in Garrison
//! 6. **Repeat**: Loop back to step 1 until stop condition
//!
//! ## Execution Modes
//!
//! - **Standard Mode**: Fixed number of loops (e.g., `MaxLoops::Fixed(3)`)
//! - **Autonomous Mode**: Auto-planned subtasks (`MaxLoops::Auto`)
//! - **Streaming**: Real-time output chunks via `execute_stream()`
//! - **Batch**: Collect full output via `execute()`
//!
//! # Common Use Cases
//!
//! ## 1. Execute Paladin Agent
//!
//! ```ignore
//! use paladin_ports::output::paladin_port::{
//!     PaladinPort, PaladinResult, StopReason
//! };
//! use paladin_core::platform::container::paladin::Paladin;
//! use std::sync::Arc;
//!
//! async fn run_agent(
//!     paladin_port: Arc<dyn PaladinPort>,
//!     paladin: &Paladin,
//! ) -> Result<String, Box<dyn std::error::Error>> {
//!     // Validate configuration
//!     paladin_port.validate(paladin)?;
//!
//!     // Execute agent
//!     let result = paladin_port
//!         .execute(paladin, "Analyze the attached data and summarize findings")
//!         .await?;
//!
//!     println!("Output: {}", result.output);
//!     println!("Tokens: {}", result.usage.total_tokens);
//!     println!("Time: {}ms", result.execution_time_ms);
//!     println!("Loops: {}", result.loop_count);
//!     println!("Stop reason: {:?}", result.stop_reason);
//!
//!     if result.stop_reason.is_successful() {
//!         Ok(result.output)
//!     } else {
//!         Err(format!("Execution failed: {:?}", result.stop_reason).into())
//!     }
//! }
//! ```
//!
//! ## 2. Streaming Execution for Real-Time UI
//!
//! ```ignore
//! use paladin_ports::output::paladin_port::{
//!     PaladinPort, PaladinStreamChunk
//! };
//! use paladin_core::platform::container::paladin::Paladin;
//! use std::sync::Arc;
//!
//! async fn stream_agent_output(
//!     paladin_port: Arc<dyn PaladinPort>,
//!     paladin: &Paladin,
//! ) {
//!     let mut stream = paladin_port
//!         .execute_stream(paladin, "Write a detailed report")
//!         .await
//!         .unwrap();
//!
//!     // Stream chunks as they arrive
//!     while let Some(chunk_result) = stream.recv().await {
//!         match chunk_result {
//!             Ok(chunk) => {
//!                 print!("{}", chunk.text); // Print incrementally
//!                 std::io::Write::flush(&mut std::io::stdout()).unwrap();
//!
//!                 if chunk.is_final {
//!                     println!("\n[Execution complete]");
//!                     break;
//!                 }
//!             }
//!             Err(e) => {
//!                 eprintln!("Error: {}", e);
//!                 break;
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! ## 3. Check Autonomous Planning Metadata
//!
//! ```ignore
//! use paladin_ports::output::paladin_port::PaladinResult;
//!
//! fn analyze_execution(result: &PaladinResult) {
//!     // Check if autonomous planning was used
//!     if result.has_plan() {
//!         let plan = result.plan.as_ref().unwrap();
//!         println!("Task was decomposed into {} subtasks:", plan.subtask_count());
//!         for (i, subtask) in plan.subtasks.iter().enumerate() {
//!             println!(
//!                 "  {}. {} -> {}",
//!                 i + 1,
//!                 subtask.description,
//!                 subtask.actual_result.as_ref().unwrap_or(&"Pending".to_string())
//!             );
//!         }
//!     }
//!
//!     // Check if agent handoffs occurred
//!     if result.has_handoffs() {
//!         println!("Agent delegated {} tasks:", result.handoff_count());
//!         for handoff in &result.handoff_history {
//!             println!(
//!                 "  {} → {}: {}",
//!                 handoff.from_agent, handoff.to_agent, handoff.task
//!             );
//!         }
//!     }
//! }
//! ```
//!
//! ## 4. Retry on Failure
//!
//! ```ignore
//! use paladin_ports::output::paladin_port::{
//!     PaladinPort, PaladinResult, StopReason
//! };
//! use paladin_core::platform::container::paladin_error::PaladinError;
//! use paladin_core::platform::container::transience::Transience;
//! use std::sync::Arc;
//! use std::time::Duration;
//! use tokio::time::sleep;
//!
//! async fn execute_with_retry(
//!     paladin_port: Arc<dyn PaladinPort>,
//!     paladin: &paladin_core::platform::container::paladin::Paladin,
//!     input: &str,
//!     max_retries: u32,
//! ) -> Result<PaladinResult, PaladinError> {
//!     let mut attempts = 0;
//!     let mut backoff = Duration::from_millis(100);
//!
//!     loop {
//!         match paladin_port.execute(paladin, input).await {
//!             Ok(result) if result.stop_reason.is_successful() => return Ok(result),
//!             Ok(result) if result.stop_reason == StopReason::Timeout && attempts < max_retries => {
//!                 sleep(backoff).await;
//!                 backoff *= 2;
//!                 attempts += 1;
//!             }
//!             Ok(result) => return Ok(result), // Accept partial results after retries
//!             Err(e) if attempts >= max_retries => return Err(e),
//!             Err(e) if e.transience() == Transience::Transient => {
//!                 sleep(backoff).await;
//!                 backoff *= 2;
//!                 attempts += 1;
//!             }
//!             Err(e) => return Err(e), // Non-retryable error
//!         }
//!     }
//! }
//! ```
//!
//! # Error Handling
//!
//! PaladinPort methods return `PaladinError` which includes:
//!
//! | Error | Retryable? | Recovery Strategy |
//! |-------|------------|-------------------|
//! | ConfigurationError | No | Fix Paladin configuration (system prompt, model, etc.) |
//! | ExecutionError | Maybe | Check error message, retry if transient |
//! | Timeout | Yes | Increase timeout or reduce max_loops |
//! | LlmFailure | Per `transience()` | Retry with exponential backoff when `Transient`; fix credentials or the request when `Permanent` |
//! | StopWordDetected | No | This is success, check stop word in result |
//!
//! ## Stop Reasons
//!
//! The `StopReason` enum indicates why execution terminated:
//!
//! - `Completed`: Natural completion (success)
//! - `StopWord(String)`: Configured stop word detected (success)
//! - `MaxLoops`: Loop limit reached (partial success)
//! - `Timeout`: Execution time limit exceeded (partial success)
//!
//! Use `StopReason::is_successful()` to check if the result is acceptable.
//!
//! # Thread Safety
//!
//! PaladinPort is `Send + Sync`, allowing safe use across async task boundaries.
//! This is critical for Battalion orchestration where multiple Paladins may execute
//! concurrently (Phalanx pattern).
//!
//! # Implementation Notes
//!
//! ## Adapter Implementation Checklist
//!
//! When implementing a Paladin adapter:
//!
//! 1. **Validation**: Implement `validate()` to check system prompt, model, max_loops, timeout
//! 2. **Reasoning Loop**: Build prompt, call LLM, check stop conditions, repeat
//! 3. **Garrison Integration**: Fetch conversation history, store results
//! 4. **Arsenal Integration**: Detect tool calls in LLM response, execute tools
//! 5. **Stop Word Detection**: Check output for configured stop words
//! 6. **Timeout Handling**: Enforce timeout configuration
//! 7. **Token Counting**: Track prompt + completion tokens for cost estimation
//! 8. **Execution Timing**: Measure total execution time
//! 9. **Streaming Support**: Yield chunks incrementally for `execute_stream()`
//! 10. **Autonomous Planning**: Support `MaxLoops::Auto` for task decomposition
//! 11. **Handoff Support**: Track agent-to-agent delegation
//! 12. **Error Mapping**: Map LLM provider errors to `PaladinError`
//!
//! ## Performance Considerations
//!
//! - **Garrison Caching**: Cache Garrison context for multiple executions
//! - **Prompt Optimization**: Minimize prompt size to reduce token usage
//! - **Streaming for Long Tasks**: Use `execute_stream()` for tasks > 30s
//! - **Concurrent Execution**: Execute multiple Paladins in parallel (Phalanx)
//! - **Tool Call Batching**: Batch multiple tool calls when possible
//! - **Timeout Configuration**: Set reasonable timeouts (30-300s typical)
//!
//! ## Testing Strategy
//!
//! ```ignore
//! use paladin_ports::output::paladin_port::{
//!     PaladinPort, PaladinResult, PaladinStream, StopReason
//! };
//! use paladin_core::platform::container::paladin_error::PaladinError;
//! use paladin_core::platform::container::paladin::Paladin;
//! use async_trait::async_trait;
//!
//! /// Mock Paladin port for testing
//! struct MockPaladinPort {
//!     output: String,
//!     should_fail: bool,
//! }
//!
//! #[async_trait]
//! impl PaladinPort for MockPaladinPort {
//!     async fn execute(
//!         &self,
//!         paladin: &Paladin,
//!         input: &str,
//!     ) -> Result<PaladinResult, PaladinError> {
//!         if self.should_fail {
//!             return Err(PaladinError::ExecutionError("Mock failure".into()));
//!         }
//!
//!         Ok(PaladinResult {
//!             output: self.output.clone(),
//!             usage: TokenUsage::new(100, 0),
//!             execution_time_ms: 500,
//!             loop_count: 1,
//!             stop_reason: StopReason::Completed,
//!             ..Default::default()
//!         })
//!     }
//!
//!     async fn execute_stream(
//!         &self,
//!         paladin: &Paladin,
//!         input: &str,
//!     ) -> Result<PaladinStream, PaladinError> {
//!         let (mut tx, rx) = tokio::sync::mpsc::channel(10);
//!         let output = self.output.clone();
//!
//!         tokio::spawn(async move {
//!             // Send chunks
//!             for chunk in output.split_whitespace() {
//!                 let _ = tx
//!                     .send(Ok(PaladinStreamChunk {
//!                         text: format!("{} ", chunk),
//!                         is_final: false,
//!                         metadata: None,
//!                     }))
//!                     .await;
//!             }
//!
//!             // Send final chunk
//!             let _ = tx
//!                 .send(Ok(PaladinStreamChunk {
//!                     text: String::new(),
//!                     is_final: true,
//!                     metadata: None,
//!                 }))
//!                 .await;
//!         });
//!
//!         Ok(rx)
//!     }
//!
//!     fn validate(&self, paladin: &Paladin) -> Result<(), PaladinError> {
//!         if paladin.system_prompt.is_empty() {
//!             Err(PaladinError::ConfigurationError(
//!                 "System prompt cannot be empty".into(),
//!             ))
//!         } else {
//!             Ok(())
//!         }
//!     }
//! }
//! ```
//!
//! # Common Pitfalls
//!
//! 1. **Not Calling validate()**: Always validate before execute() to catch config errors early
//! 2. **Ignoring Stop Reason**: Check `stop_reason` to determine if output is complete
//! 3. **Token Counting**: Don't forget to include both prompt and completion tokens
//! 4. **Streaming Cleanup**: Ensure stream channel is properly closed on error
//! 5. **Timeout Too Short**: Allow enough time for LLM calls and tool executions
//! 6. **Missing Tool Support**: If Arsenal is configured, handle tool calls in loop
//! 7. **No Garrison Context**: Include conversation history for context-aware responses
//! 8. **Blocking Execution**: All operations must be async to avoid blocking
//!
//! # Related Modules
//!
//! - [`paladin_core::platform::container::paladin`] - Paladin domain entity
//! - `paladin_battalion::paladin` - Paladin execution service (adapter)
//! - [`paladin_ports::output::llm_port`](crate::output::llm_port) - LLM provider integration
//! - [`paladin_ports::output::garrison_port`](crate::output::garrison_port) - Conversation memory
//! - [`paladin_ports::output::arsenal_port`](crate::output::arsenal_port) - Tool execution
//! - `paladin_battalion::battalion` - Multi-agent orchestration

use std::collections::BTreeMap;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use paladin_core::platform::container::cost::Cost;
use paladin_core::platform::container::heartbeat::HeartbeatHandle;
use paladin_core::platform::container::herald::ExecutionMetadata;
use paladin_core::platform::container::paladin::Paladin;
use paladin_core::platform::container::paladin_error::PaladinError;
use paladin_core::platform::container::run_scope::RunScope;
use paladin_core::platform::container::token_usage::TokenUsage;

// Re-export pure domain result types from core
pub use paladin_core::platform::container::execution_result::{PaladinResult, StopReason};

/// Streaming chunk from Paladin execution
///
/// Represents a single chunk of output during streaming execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaladinStreamChunk {
    /// The text chunk
    pub text: String,

    /// Whether this is the final chunk
    pub is_final: bool,

    /// Optional metadata for this chunk
    pub metadata: Option<ChunkMetadata>,
}

/// Metadata for a streaming chunk
///
/// As of v0.10.0 this struct is `#[non_exhaustive]` and gained the additive
/// `usage` field (D-18), mirroring [`crate::output::llm_port::StreamingResponse`]
/// (D-13): `#[non_exhaustive]` blocks full struct-literal AND
/// functional-update (`..Default::default()`) construction alike from
/// another crate, so construct it through [`ChunkMetadata::new`] plus the
/// chainable `with_*` builders -- the `Default` impl below exists only to
/// satisfy `clippy::new_without_default`, not as a cross-crate escape hatch.
/// This is a one-way decision: marking it now keeps the *next* field free.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChunkMetadata {
    /// Tokens in this chunk
    pub tokens: Option<u32>,

    /// Current loop iteration
    pub loop_count: Option<u32>,

    /// Token usage reported by the provider's terminal stream chunk (D-18),
    /// populated only on the [`PaladinStreamChunk`] whose `is_final` is
    /// `true`. `None` on every other chunk, and `None` on the final chunk
    /// itself when the provider's stream ended without reporting usage
    /// (D-17) -- never a locally-computed estimate.
    #[serde(default)]
    pub usage: Option<TokenUsage>,

    /// Cost of the terminal call, populated only on the final chunk when the
    /// model had a configured price (D-09/D-10). `None` on every other
    /// chunk, for an unpriced model, and when the terminal chunk reported no
    /// usage at all (D-00c -- never a fabricated zero).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<Cost>,

    /// The agent loop's own [`ExecutionMetadata`] for this run, populated
    /// only on the final chunk (D-12) -- the streamed-completion producer
    /// builds it from `execution_id`, timing, `model_used`, usage and cost,
    /// then hands it to `Herald::finalize_stream`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution: Option<ExecutionMetadata>,

    /// The `paladin.*` visibility keys the streamed call stamped on its terminal chunk
    /// (Phase 50, ADR-0061 (h), owner reading R-1), populated only on the final chunk -- the
    /// streamed counterpart of [`PaladinResult::run_metadata`].
    ///
    /// The execution service merges the provider stream's terminal-chunk metadata by the same
    /// rule as a buffered run (`paladin.params_omitted` and `paladin.unprofiled_model` as a
    /// de-duplicated union, every other key as the last value; keys without the `paladin.`
    /// prefix are never copied). Unlike [`PaladinResult`], a stream chunk has no dedicated
    /// serving-provider field, so a fallback chain's `paladin.served_by` is carried here too.
    /// Empty when the call adjusted nothing, and absent from the serialised JSON in that case.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub run_metadata: BTreeMap<String, String>,
}

impl ChunkMetadata {
    /// Construct empty chunk metadata: no token hint, no loop count, no
    /// usage, no cost, no execution metadata. Chain the `with_*` builders to
    /// set any of them.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use paladin_ports::output::paladin_port::ChunkMetadata;
    ///
    /// let metadata = ChunkMetadata::new();
    /// assert!(metadata.tokens.is_none());
    /// assert!(metadata.loop_count.is_none());
    /// assert!(metadata.usage.is_none());
    /// assert!(metadata.cost.is_none());
    /// assert!(metadata.execution.is_none());
    /// assert!(metadata.run_metadata.is_empty());
    /// ```
    pub fn new() -> Self {
        Self {
            tokens: None,
            loop_count: None,
            usage: None,
            cost: None,
            execution: None,
            run_metadata: BTreeMap::new(),
        }
    }

    /// Chainable: set the per-chunk token-size hint.
    pub fn with_tokens(mut self, tokens: u32) -> Self {
        self.tokens = Some(tokens);
        self
    }

    /// Chainable: set the current loop iteration.
    pub fn with_loop_count(mut self, loop_count: u32) -> Self {
        self.loop_count = Some(loop_count);
        self
    }

    /// Chainable: attach the provider's terminal-chunk usage (D-18).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use paladin_core::platform::container::token_usage::TokenUsage;
    /// use paladin_ports::output::paladin_port::ChunkMetadata;
    ///
    /// let metadata = ChunkMetadata::new().with_usage(TokenUsage::new(11, 7));
    /// assert_eq!(metadata.usage, Some(TokenUsage::new(11, 7)));
    /// ```
    pub fn with_usage(mut self, usage: TokenUsage) -> Self {
        self.usage = Some(usage);
        self
    }

    /// Chainable: attach a priced cost to this chunk (D-09/D-10).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    /// use paladin_ports::output::paladin_port::ChunkMetadata;
    ///
    /// let cost = Cost::new(22_500_000, CurrencyCode::new("USD").unwrap());
    /// let metadata = ChunkMetadata::new().with_cost(cost.clone());
    /// assert_eq!(metadata.cost, Some(cost));
    /// ```
    pub fn with_cost(mut self, cost: Cost) -> Self {
        self.cost = Some(cost);
        self
    }

    /// Chainable: attach the run's [`ExecutionMetadata`] to this chunk
    /// (D-12), built by the streamed-completion producer.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use chrono::Utc;
    /// use paladin_core::platform::container::herald::ExecutionMetadata;
    /// use paladin_core::platform::container::token_usage::TokenUsage;
    /// use paladin_ports::output::paladin_port::ChunkMetadata;
    /// use uuid::Uuid;
    ///
    /// let execution = ExecutionMetadata::builder()
    ///     .execution_id(Uuid::new_v4())
    ///     .start_time(Utc::now())
    ///     .model_used("gpt-4o-mini".to_string())
    ///     .token_usage(TokenUsage::new(1_000, 2_000))
    ///     .build()
    ///     .expect("valid metadata");
    ///
    /// let metadata = ChunkMetadata::new().with_execution(execution);
    /// assert!(metadata.execution.is_some());
    /// ```
    pub fn with_execution(mut self, execution: ExecutionMetadata) -> Self {
        self.execution = Some(execution);
        self
    }

    /// Chainable: attach the run's `paladin.*` visibility keys to this chunk (Phase 50,
    /// ADR-0061 (h)), merged by the streamed-completion producer.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::collections::BTreeMap;
    ///
    /// use paladin_ports::output::paladin_port::ChunkMetadata;
    ///
    /// let keys = BTreeMap::from([("paladin.params_omitted".to_string(), "temperature".to_string())]);
    /// let metadata = ChunkMetadata::new().with_run_metadata(keys.clone());
    /// assert_eq!(metadata.run_metadata, keys);
    /// ```
    #[must_use]
    pub fn with_run_metadata(mut self, run_metadata: BTreeMap<String, String>) -> Self {
        self.run_metadata = run_metadata;
        self
    }
}

// `#[non_exhaustive]` blocks cross-crate struct-literal AND
// functional-update (`..Default::default()`) construction alike, so this
// `Default` impl is not the "escape hatch" X-10.3 option (a) exists to
// avoid -- it exists only to satisfy `clippy::new_without_default` for a
// zero-argument constructor. `ChunkMetadata::new()` remains the documented,
// doc-tested way to build one.
impl Default for ChunkMetadata {
    fn default() -> Self {
        Self::new()
    }
}

/// Type alias for Paladin streaming receiver
///
/// Receives chunks of output as they are generated.
pub type PaladinStream = mpsc::Receiver<Result<PaladinStreamChunk, PaladinError>>;

/// Port abstraction for Paladin execution
///
/// This trait defines the interface that any Paladin execution implementation
/// must satisfy. It follows the hexagonal architecture pattern, allowing the
/// core domain to remain independent of execution details.
///
/// # Capabilities
///
/// - **Synchronous Execution**: Execute and collect full output (`execute()`)
/// - **Streaming Execution**: Stream output chunks in real-time (`execute_stream()`)
/// - **Configuration Validation**: Verify Paladin configuration before execution (`validate()`)
/// - **Stop Condition Handling**: Detect stop words, max loops, timeouts
/// - **Metadata Tracking**: Return execution stats (tokens, time, loops, stop reason)
/// - **Autonomous Planning**: Support auto-planned task decomposition
/// - **Agent Handoffs**: Track delegation to specialist agents
///
/// # Requirements
///
/// Implementations must:
/// - Be `Send + Sync` for safe concurrent use across async tasks
/// - Integrate with LlmPort for LLM provider calls
/// - Integrate with GarrisonPort for conversation memory (optional)
/// - Integrate with ArsenalPort for tool execution (optional)
/// - Enforce timeout configuration
/// - Track token usage for cost estimation
/// - Measure execution time
/// - Handle errors gracefully with detailed error context
///
/// # Examples
///
/// ## Basic Implementation Pattern
///
/// ```ignore
/// use async_trait::async_trait;
/// use paladin_ports::output::paladin_port::{
///     PaladinPort, PaladinResult, PaladinStream, StopReason
/// };
/// use paladin_core::platform::container::paladin::Paladin;
/// use paladin_core::platform::container::paladin_error::PaladinError;
/// use paladin_ports::output::llm_port::LlmPort;
/// use std::sync::Arc;
///
/// struct MyPaladinExecutor {
///     llm_port: Arc<dyn LlmPort>,
/// }
///
/// #[async_trait]
/// impl PaladinPort for MyPaladinExecutor {
///     async fn execute(
///         &self,
///         paladin: &Paladin,
///         input: &str,
///     ) -> Result<PaladinResult, PaladinError> {
///         // 1. Validate configuration
///         self.validate(paladin)?;
///
///         // 2. Build prompt (system + user input)
///         let prompt = format!("{}\n\nUser: {}", paladin.system_prompt, input);
///
///         // 3. Execute reasoning loop
///         let mut output = String::new();
///         let mut loop_count = 0;
///         let start_time = std::time::Instant::now();
///
///         while loop_count < paladin.max_loops {
///             // Call LLM
///             let response = self.llm_port.generate(&prompt).await?;
///             output.push_str(&response.content);
///             loop_count += 1;
///
///             // Check stop conditions
///             if response.content.contains(&paladin.stop_words[0]) {
///                 break;
///             }
///         }
///
///         // 4. Return result
///         Ok(PaladinResult {
///             output,
///             usage: TokenUsage::new(500, 0), // Track actual usage
///             execution_time_ms: start_time.elapsed().as_millis() as u64,
///             loop_count,
///             stop_reason: StopReason::Completed,
///             ..Default::default()
///         })
///     }
///
///     async fn execute_stream(
///         &self,
///         paladin: &Paladin,
///         input: &str,
///     ) -> Result<PaladinStream, PaladinError> {
///         // Streaming implementation (simplified)
///         let (_tx, rx) = tokio::sync::mpsc::channel(10);
///         Ok(rx)
///     }
///
///     fn validate(&self, paladin: &Paladin) -> Result<(), PaladinError> {
///         if paladin.system_prompt.is_empty() {
///             return Err(PaladinError::ConfigurationError(
///                 "System prompt is required".into()
///             ));
///         }
///         if paladin.max_loops == 0 {
///             return Err(PaladinError::ConfigurationError(
///                 "Max loops must be > 0".into()
///             ));
///         }
///         Ok(())
///     }
/// }
/// ```
///
/// # Implementation Notes
///
/// ## Reasoning Loop Pattern
///
/// The core execution pattern is a reasoning loop:
///
/// ```ignore
/// loop {
///     // 1. Build prompt with context
///     let prompt = build_prompt(system_prompt, garrison_context, user_input);
///
///     // 2. Call LLM
///     let response = llm_port.generate(&prompt).await?;
///
///     // 3. Check stop words
///     for stop_word in &paladin.stop_words {
///         if response.content.contains(stop_word) {
///             return Ok(PaladinResult { stop_reason: StopReason::StopWord(stop_word.clone()), ... });
///         }
///     }
///
///     // 4. Execute tool calls (if Arsenal configured)
///     if let Some(tool_call) = extract_tool_call(&response) {
///         let tool_result = arsenal_port.execute(&tool_call).await?;
///         garrison_port.store(&tool_result).await?;
///     }
///
///     // 5. Update garrison
///     garrison_port.store_message(&response).await?;
///
///     // 6. Check loop limit
///     loop_count += 1;
///     if loop_count >= paladin.max_loops {
///         return Ok(PaladinResult { stop_reason: StopReason::MaxLoops, ... });
///     }
///
///     // 7. Check timeout
///     if start_time.elapsed() > timeout {
///         return Ok(PaladinResult { stop_reason: StopReason::Timeout, ... });
///     }
/// }
/// ```
///
/// ## Streaming Implementation
///
/// For `execute_stream()`, yield chunks as they arrive:
///
/// ```ignore
/// async fn execute_stream(&self, paladin: &Paladin, input: &str) -> Result<PaladinStream, PaladinError> {
///     let (tx, rx) = tokio::sync::mpsc::channel(100);
///
///     let llm_port = self.llm_port.clone();
///     let paladin = paladin.clone();
///     let input = input.to_string();
///
///     tokio::spawn(async move {
///         // Execute reasoning loop, sending chunks
///         match llm_port.generate_stream(&prompt).await {
///             Ok(mut stream) => {
///                 while let Some(chunk) = stream.recv().await {
///                     let _ = tx.send(Ok(PaladinStreamChunk {
///                         text: chunk.content,
///                         is_final: false,
///                         metadata: Some(
///                             ChunkMetadata::new()
///                                 .with_tokens(chunk.tokens)
///                                 .with_loop_count(current_loop),
///                         ),
///                     })).await;
///                 }
///
///                 // Send final chunk
///                 let _ = tx.send(Ok(PaladinStreamChunk {
///                     text: String::new(),
///                     is_final: true,
///                     metadata: None,
///                 })).await;
///             }
///             Err(e) => {
///                 let _ = tx.send(Err(PaladinError::from(e))).await;
///             }
///         }
///     });
///
///     Ok(rx)
/// }
/// ```
///
/// # Performance Tips
///
/// 1. **Cache Garrison Context**: Fetch conversation history once per execution
/// 2. **Batch Tool Calls**: Execute multiple tool calls concurrently when possible
/// 3. **Streaming for Long Tasks**: Use `execute_stream()` for tasks > 30 seconds
/// 4. **Timeout Configuration**: Set reasonable timeouts (30-300s) based on task complexity
/// 5. **Prompt Optimization**: Keep system prompts concise to reduce token usage
/// 6. **LLM Provider Choice**: Use faster models (GPT-4o-mini, DeepSeek) for simpler tasks
///
/// # `ExecutionMiddleware` applies automatically through this port (Phase 26, D-05)
///
/// When a `WarEngine` dispatches a `NodeSpec::Paladin` node, it calls
/// [`PaladinPort::execute_observed`] on whatever implementor it was
/// constructed with. The facade's `PaladinExecutionService` (its
/// `PaladinPort` implementor) carries its own ordered
/// `ExecutionMiddleware` chain (`paladin::application::services::paladin::middleware`)
/// and applies that chain unchanged on every call this trait's methods
/// receive -- inside the node's own execution, once per model call and once
/// per tool/handoff dispatch. **The engine holds no middleware registry of
/// its own**: there is exactly one `Arc<dyn PaladinPort>` per `WarEngine`,
/// and whatever middleware that port's own execution service carries is
/// what every Paladin node dispatched through it observes. This is the
/// other half of the two-layer contract `paladin-battalion`'s
/// `NodeInterceptor` documents: the interceptor brackets the whole node
/// once per Aegis attempt; the middleware chain sits inside it.
#[async_trait]
pub trait PaladinPort: Send + Sync {
    /// Execute a Paladin with the given input
    ///
    /// Runs the Paladin's reasoning loop until completion, timeout, or stop word detection.
    /// This method collects the full output and returns it along with execution metadata.
    ///
    /// # Arguments
    ///
    /// * `paladin` - The Paladin entity to execute
    /// * `input` - The user input/task to process
    ///
    /// # Returns
    ///
    /// Returns a `PaladinResult` containing:
    /// - `output`: The generated text response
    /// - `usage`: Full `TokenUsage` split (prompt, completion, and any
    ///   cache/reasoning sub-counts the provider reported)
    /// - `execution_time_ms`: Total execution time in milliseconds
    /// - `loop_count`: Number of reasoning loops executed
    /// - `stop_reason`: Why execution terminated
    /// - `plan`: Optional task plan (for autonomous mode)
    /// - `handoff_history`: Optional delegation records
    ///
    /// # Errors
    ///
    /// - `PaladinError::ConfigurationError` - Invalid Paladin configuration
    /// - `PaladinError::ExecutionError` - Error during execution
    /// - `PaladinError::Timeout` - Execution exceeded timeout
    /// - `PaladinError::LlmFailure` - an LLM provider failure carrying its typed
    ///   transience, status and provider
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use paladin_ports::output::paladin_port::PaladinPort;
    /// use std::sync::Arc;
    ///
    /// async fn run_paladin(
    ///     port: Arc<dyn PaladinPort>,
    ///     paladin: &paladin_core::platform::container::paladin::Paladin,
    /// ) {
    ///     let result = port
    ///         .execute(paladin, "Analyze sales data and provide insights")
    ///         .await
    ///         .unwrap();
    ///
    ///     println!("Output: {}", result.output);
    ///     println!("Used {} tokens in {}ms", result.usage.total_tokens, result.execution_time_ms);
    ///
    ///     if !result.stop_reason.is_successful() {
    ///         eprintln!("Warning: Execution stopped due to: {:?}", result.stop_reason);
    ///     }
    /// }
    /// ```
    async fn execute(&self, paladin: &Paladin, input: &str) -> Result<PaladinResult, PaladinError>;

    /// Execute a Paladin while reporting progress on `heartbeat` (Doc 04
    /// FT-FR-09, D-19; plan 25-09).
    ///
    /// The superstep engine calls THIS method -- never `execute` directly --
    /// for every `NodeSpec::Paladin` dispatch, passing the attempt's
    /// [`HeartbeatHandle`]. An implementation that can observe its own
    /// progress beats the handle at each progress event: every completed
    /// LLM call, every streamed chunk, every Armament invocation.
    /// `PaladinExecutionService` does exactly that. Each beat resets the
    /// node's `TimeoutPolicy::idle_timeout` timer, which is how the engine
    /// distinguishes a node that is merely slow (still beating) from one
    /// that has stalled (silent past the idle window).
    ///
    /// # The default is correct, not a placeholder (X-10.4)
    ///
    /// This is a DEFAULTED method on a pre-existing public trait, and its
    /// default body delegates to [`PaladinPort::execute`] and beats nothing.
    /// That default is a *correct* claim, not a stub: a port that does not
    /// report progress genuinely claims none, so an `idle_timeout` over such
    /// a port degrades to a per-attempt wall clock -- it fires `idle_timeout`
    /// after the attempt starts whether or not work is happening -- rather
    /// than to no bound at all. A port author who wants an `idle_timeout` to
    /// mean "no progress" rather than "no time" overrides this method.
    /// Existing implementors compile unchanged (no new required method is
    /// added to any published trait this phase).
    ///
    /// # Examples
    ///
    /// ```
    /// use async_trait::async_trait;
    /// use paladin_core::platform::container::heartbeat::HeartbeatHandle;
    /// use paladin_core::platform::container::paladin::Paladin;
    /// use paladin_core::platform::container::paladin_error::PaladinError;
    /// use paladin_ports::output::paladin_port::{PaladinPort, PaladinResult, PaladinStream};
    ///
    /// struct ObservingPort;
    ///
    /// #[async_trait]
    /// impl PaladinPort for ObservingPort {
    ///     async fn execute(&self, _p: &Paladin, input: &str) -> Result<PaladinResult, PaladinError> {
    ///         Ok(PaladinResult { output: input.to_string(), ..Default::default() })
    ///     }
    ///
    ///     // Override to report progress; the default would report none.
    ///     async fn execute_observed(
    ///         &self,
    ///         paladin: &Paladin,
    ///         input: &str,
    ///         heartbeat: &HeartbeatHandle,
    ///     ) -> Result<PaladinResult, PaladinError> {
    ///         heartbeat.beat(); // e.g. after each LLM call completes
    ///         self.execute(paladin, input).await
    ///     }
    ///
    ///     async fn execute_stream(&self, _p: &Paladin, _i: &str) -> Result<PaladinStream, PaladinError> {
    ///         unimplemented!()
    ///     }
    ///
    ///     fn validate(&self, _p: &Paladin) -> Result<(), PaladinError> {
    ///         Ok(())
    ///     }
    /// }
    /// ```
    async fn execute_observed(
        &self,
        paladin: &Paladin,
        input: &str,
        _heartbeat: &HeartbeatHandle,
    ) -> Result<PaladinResult, PaladinError> {
        self.execute(paladin, input).await
    }

    /// Execute a Paladin under a host-issued [`RunScope`] (Doc 05 RT-04,
    /// D-21).
    ///
    /// The superstep engine calls THIS method -- never `execute_observed`
    /// directly -- for every `NodeSpec::Paladin` dispatch, passing a
    /// `RunScope` carrying whatever grant the engine was configured with
    /// (`WarEngine::with_vault`'s `base` namespace, if any). An
    /// implementation that understands scoped capabilities (e.g. a Vault
    /// grant) overrides this method to act on `scope`; one that does not is
    /// never asked to.
    ///
    /// # The default is correct, not a placeholder (X-10.4, D-21)
    ///
    /// This is a second DEFAULTED method on this pre-existing public trait
    /// (the Phase 25 `execute_observed` default is the first), and its
    /// default body delegates to [`PaladinPort::execute_observed`],
    /// discarding `scope` entirely. That default is a *correct* claim, not
    /// a stub: an implementor that does not override this method genuinely
    /// has no scoped capability to offer, so ignoring the grant it was
    /// handed is exactly right -- it never fabricates access to a resource
    /// it does not understand. Overriding `execute_scoped` is how an
    /// implementor opts INTO scoped capabilities; every existing
    /// implementor compiles unchanged and behaves exactly as before (no new
    /// required method is added to any published trait this phase).
    ///
    /// `PaladinExecutionService`'s own inherent `execute_scoped` method (not
    /// this trait method) is where a real Vault grant is resolved and
    /// enforced -- see its rustdoc for the resolution order and the
    /// "no grant means denied, never root" rule.
    ///
    /// # Examples
    ///
    /// ```
    /// use async_trait::async_trait;
    /// use paladin_core::platform::container::heartbeat::HeartbeatHandle;
    /// use paladin_core::platform::container::paladin::Paladin;
    /// use paladin_core::platform::container::paladin_error::PaladinError;
    /// use paladin_core::platform::container::run_scope::RunScope;
    /// use paladin_ports::output::paladin_port::{PaladinPort, PaladinResult, PaladinStream};
    ///
    /// struct PlainPort;
    ///
    /// #[async_trait]
    /// impl PaladinPort for PlainPort {
    ///     async fn execute(&self, _p: &Paladin, input: &str) -> Result<PaladinResult, PaladinError> {
    ///         Ok(PaladinResult { output: input.to_string(), ..Default::default() })
    ///     }
    ///
    ///     // Never overrides `execute_scoped` -- it claims no scoped
    ///     // capability, which is true: whatever grant the engine hands it
    ///     // is silently ignored, never fabricated into access.
    ///
    ///     async fn execute_stream(&self, _p: &Paladin, _i: &str) -> Result<PaladinStream, PaladinError> {
    ///         unimplemented!()
    ///     }
    ///
    ///     fn validate(&self, _p: &Paladin) -> Result<(), PaladinError> {
    ///         Ok(())
    ///     }
    /// }
    /// ```
    async fn execute_scoped(
        &self,
        paladin: &Paladin,
        input: &str,
        heartbeat: &HeartbeatHandle,
        _scope: &RunScope,
    ) -> Result<PaladinResult, PaladinError> {
        self.execute_observed(paladin, input, heartbeat).await
    }

    /// Execute a Paladin with streaming output
    ///
    /// Similar to `execute()` but returns a stream of chunks as they are generated.
    /// This is useful for real-time user interfaces, long-running tasks, or when you
    /// want to display progress incrementally.
    ///
    /// # Arguments
    ///
    /// * `paladin` - The Paladin entity to execute
    /// * `input` - The user input/task to process
    ///
    /// # Returns
    ///
    /// Returns a `PaladinStream` (mpsc::Receiver) that yields `PaladinStreamChunk` results.
    /// Each chunk contains:
    /// - `text`: Incremental text output
    /// - `is_final`: Whether this is the last chunk
    /// - `metadata`: Optional chunk metadata (tokens, loop count)
    ///
    /// # Errors
    ///
    /// Errors are delivered through the stream as `Err(PaladinError)`. Same error
    /// variants as `execute()`.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use paladin_ports::output::paladin_port::{
    ///     PaladinPort, PaladinStreamChunk
    /// };
    /// use std::sync::Arc;
    ///
    /// async fn stream_paladin(
    ///     port: Arc<dyn PaladinPort>,
    ///     paladin: &paladin_core::platform::container::paladin::Paladin,
    /// ) {
    ///     let mut stream = port
    ///         .execute_stream(paladin, "Write a detailed report on market trends")
    ///         .await
    ///         .unwrap();
    ///
    ///     let mut full_output = String::new();
    ///
    ///     while let Some(chunk_result) = stream.recv().await {
    ///         match chunk_result {
    ///             Ok(chunk) => {
    ///                 print!("{}", chunk.text); // Display incrementally
    ///                 full_output.push_str(&chunk.text);
    ///
    ///                 if chunk.is_final {
    ///                     println!("\n[Complete]");
    ///                     break;
    ///                 }
    ///             }
    ///             Err(e) => {
    ///                 eprintln!("Stream error: {}", e);
    ///                 break;
    ///             }
    ///         }
    ///     }
    /// }
    /// ```
    ///
    /// # Implementation Note
    ///
    /// The stream should be closed (drop sender) when execution completes or encounters
    /// an error. Ensure proper cleanup to avoid resource leaks.
    async fn execute_stream(
        &self,
        paladin: &Paladin,
        input: &str,
    ) -> Result<PaladinStream, PaladinError>;

    /// Validate a Paladin's configuration
    ///
    /// Checks that the Paladin is properly configured before execution.
    /// This should be called before `execute()` or `execute_stream()` to catch
    /// configuration errors early.
    ///
    /// # Arguments
    ///
    /// * `paladin` - The Paladin entity to validate
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if valid, or `PaladinError::ConfigurationError` with specific details.
    ///
    /// # Validation Checks
    ///
    /// Implementations should validate:
    /// - System prompt is not empty
    /// - Max loops > 0
    /// - Timeout > 0 (if configured)
    /// - Model name is valid
    /// - Temperature in range [0, 2]
    /// - Stop words are not empty (if configured)
    ///
    /// # Errors
    ///
    /// - `PaladinError::ConfigurationError` - Invalid configuration with specific details
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use paladin_ports::output::paladin_port::PaladinPort;
    /// use paladin_core::platform::container::paladin::Paladin;
    /// use std::sync::Arc;
    ///
    /// async fn validate_before_execution(
    ///     port: Arc<dyn PaladinPort>,
    ///     paladin: &Paladin,
    /// ) {
    ///     // Validate first
    ///     match port.validate(paladin) {
    ///         Ok(_) => println!("Configuration valid, proceeding..."),
    ///         Err(e) => {
    ///             eprintln!("Invalid configuration: {}", e);
    ///             return;
    ///         }
    ///     }
    ///
    ///     // Safe to execute
    ///     let result = port.execute(paladin, "Task input").await.unwrap();
    /// }
    /// ```
    fn validate(&self, paladin: &Paladin) -> Result<(), PaladinError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plan 25-09, D-19 / X-10.4: `execute_observed` is a DEFAULTED method
    /// whose default body delegates to `execute` and beats nothing. A port
    /// that never overrides it produces exactly what `execute` produces,
    /// and the handle records zero beats -- the default correctly claims
    /// no progress, so an `idle_timeout` over such a port degrades to a
    /// per-attempt wall clock rather than to no bound at all.
    #[tokio::test]
    async fn execute_observed_defaults_to_execute() {
        use paladin_core::platform::container::heartbeat::HeartbeatHandle;
        use paladin_core::platform::container::paladin::PaladinData;

        struct ExecuteOnlyPort;

        #[async_trait]
        impl PaladinPort for ExecuteOnlyPort {
            async fn execute(
                &self,
                _paladin: &Paladin,
                input: &str,
            ) -> Result<PaladinResult, PaladinError> {
                Ok(PaladinResult {
                    output: format!("echo:{input}"),
                    usage: TokenUsage::new(7, 0),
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

        let port = ExecuteOnlyPort;
        let paladin: Paladin =
            paladin_core::base::entity::Entity::new(PaladinData::default(), Some("p".to_string()));
        let heartbeat = HeartbeatHandle::new();

        let direct = port.execute(&paladin, "hi").await.unwrap();
        let observed = port
            .execute_observed(&paladin, "hi", &heartbeat)
            .await
            .unwrap();

        assert_eq!(observed.output, direct.output);
        assert_eq!(observed.usage, direct.usage);
        assert_eq!(observed.loop_count, direct.loop_count);
        assert_eq!(observed.stop_reason, direct.stop_reason);
        assert_eq!(heartbeat.beats(), 0, "the default body emits no beat");
    }

    /// Plan 26-13, D-21/X-10.4: `execute_scoped` is a SECOND defaulted
    /// method whose default body delegates to `execute_observed`, ignoring
    /// `scope` entirely -- a port that never overrides it produces exactly
    /// what `execute_observed` produces for the same input, whatever
    /// `RunScope` it is handed.
    #[tokio::test]
    async fn paladin_port_execute_scoped_default_delegates() {
        use paladin_core::platform::container::paladin::PaladinData;
        use paladin_core::platform::container::run_scope::RunScope;
        use paladin_core::platform::container::vault::Namespace;

        struct ExecuteOnlyPort;

        #[async_trait]
        impl PaladinPort for ExecuteOnlyPort {
            async fn execute(
                &self,
                _paladin: &Paladin,
                input: &str,
            ) -> Result<PaladinResult, PaladinError> {
                Ok(PaladinResult {
                    output: format!("echo:{input}"),
                    usage: TokenUsage::new(3, 0),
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

        let port = ExecuteOnlyPort;
        let paladin: Paladin =
            paladin_core::base::entity::Entity::new(PaladinData::default(), Some("p".to_string()));
        let heartbeat = HeartbeatHandle::new();

        let observed = port
            .execute_observed(&paladin, "hi", &heartbeat)
            .await
            .unwrap();

        let scope =
            RunScope::default().with_vault_namespace(Namespace::parse("user/alice").unwrap());
        let scoped = port
            .execute_scoped(&paladin, "hi", &heartbeat, &scope)
            .await
            .unwrap();

        assert_eq!(scoped.output, observed.output);
        assert_eq!(scoped.usage, observed.usage);
        assert_eq!(scoped.loop_count, observed.loop_count);
        assert_eq!(scoped.stop_reason, observed.stop_reason);
    }

    #[test]
    fn test_paladin_result_creation() {
        let result = PaladinResult {
            output: "Test output".to_string(),
            usage: TokenUsage::new(100, 0),
            cost: None,
            execution_time_ms: 500,
            loop_count: 2,
            stop_reason: StopReason::Completed,
            plan: None,
            handoff_history: Vec::new(),
            served_by: None,
            run_metadata: std::collections::BTreeMap::new(),
        };

        assert_eq!(result.output, "Test output");
        assert_eq!(result.usage.total_tokens, 100);
        assert_eq!(result.loop_count, 2);
        assert!(!result.has_plan());
        assert!(!result.has_handoffs());
    }

    #[test]
    fn test_stop_reason_is_successful() {
        assert!(StopReason::Completed.is_successful());
        assert!(StopReason::StopWord("DONE".to_string()).is_successful());
        assert!(!StopReason::MaxLoops.is_successful());
        assert!(!StopReason::Timeout.is_successful());
    }

    #[test]
    fn test_stop_reason_is_limit() {
        assert!(StopReason::MaxLoops.is_limit());
        assert!(StopReason::Timeout.is_limit());
        assert!(!StopReason::Completed.is_limit());
        assert!(!StopReason::StopWord("DONE".to_string()).is_limit());
    }

    #[test]
    fn test_stop_reason_equality() {
        assert_eq!(StopReason::Completed, StopReason::Completed);
        assert_eq!(StopReason::MaxLoops, StopReason::MaxLoops);
        assert_eq!(
            StopReason::StopWord("STOP".to_string()),
            StopReason::StopWord("STOP".to_string())
        );
        assert_ne!(StopReason::Completed, StopReason::MaxLoops);
    }

    #[test]
    fn test_paladin_stream_chunk() {
        let chunk = PaladinStreamChunk {
            text: "Hello ".to_string(),
            is_final: false,
            metadata: Some(ChunkMetadata::new().with_tokens(2).with_loop_count(1)),
        };

        assert_eq!(chunk.text, "Hello ");
        assert!(!chunk.is_final);
        assert!(chunk.metadata.is_some());
    }

    #[test]
    fn test_chunk_metadata() {
        let metadata = ChunkMetadata::new().with_tokens(10).with_loop_count(3);

        assert_eq!(metadata.tokens, Some(10));
        assert_eq!(metadata.loop_count, Some(3));
        assert!(metadata.usage.is_none());
    }

    #[test]
    fn test_chunk_metadata_with_usage_carries_the_terminal_chunk_figure() {
        let metadata = ChunkMetadata::new().with_usage(TokenUsage::new(11, 7));

        assert_eq!(metadata.usage, Some(TokenUsage::new(11, 7)));
        assert!(metadata.tokens.is_none());
    }

    /// Phase 50, owner reading R-1 (option-b): the final chunk of a streamed run carries the
    /// run's `paladin.*` visibility keys on `ChunkMetadata.run_metadata`, the streamed
    /// counterpart of `PaladinResult.run_metadata`.
    #[test]
    fn test_chunk_metadata_with_run_metadata_carries_the_visibility_keys() {
        let keys: std::collections::BTreeMap<String, String> = [(
            "paladin.params_omitted".to_string(),
            "temperature".to_string(),
        )]
        .into_iter()
        .collect();
        let metadata = ChunkMetadata::new().with_run_metadata(keys.clone());

        assert_eq!(metadata.run_metadata, keys);
        assert!(ChunkMetadata::new().run_metadata.is_empty());
    }

    /// An empty `run_metadata` is absent from the serialised chunk metadata, and a document
    /// without the key deserialises with an empty map.
    #[test]
    fn test_chunk_metadata_run_metadata_is_absent_when_empty_and_defaults_on_read() {
        let json = serde_json::to_value(ChunkMetadata::new()).unwrap();
        assert!(!json.as_object().unwrap().contains_key("run_metadata"));

        let back: ChunkMetadata = serde_json::from_value(json).unwrap();
        assert!(back.run_metadata.is_empty());

        let with = ChunkMetadata::new().with_run_metadata(
            [("paladin.served_model".to_string(), "m2".to_string())]
                .into_iter()
                .collect(),
        );
        let json = serde_json::to_value(&with).unwrap();
        assert_eq!(json["run_metadata"]["paladin.served_model"], "m2");
        let back: ChunkMetadata = serde_json::from_value(json).unwrap();
        assert_eq!(back.run_metadata, with.run_metadata);
    }

    #[test]
    fn test_paladin_result_serialization() {
        let result = PaladinResult {
            output: "Test".to_string(),
            usage: TokenUsage::new(50, 0),
            cost: None,
            execution_time_ms: 250,
            loop_count: 1,
            stop_reason: StopReason::Completed,
            plan: None,
            handoff_history: Vec::new(),
            served_by: None,
            run_metadata: std::collections::BTreeMap::new(),
        };

        let json = serde_json::to_string(&result).expect("Failed to serialize");
        let deserialized: PaladinResult =
            serde_json::from_str(&json).expect("Failed to deserialize");

        assert_eq!(result.output, deserialized.output);
        assert_eq!(result.usage, deserialized.usage);
        assert_eq!(result.stop_reason, deserialized.stop_reason);
    }

    #[test]
    fn test_paladin_result_default_values() {
        let result = PaladinResult::default();

        assert_eq!(result.output, "");
        assert_eq!(result.usage, TokenUsage::default());
        assert_eq!(result.execution_time_ms, 0);
        assert_eq!(result.loop_count, 0);
        assert_eq!(result.stop_reason, StopReason::Completed);
        assert!(result.plan.is_none());
        assert!(result.handoff_history.is_empty());
        assert!(!result.has_plan());
        assert!(!result.has_handoffs());
    }

    #[test]
    fn test_paladin_result_with_plan_metadata() {
        use paladin_core::platform::container::planning::{Subtask, TaskPlan};

        let mut plan = TaskPlan::new("Test task".to_string(), 5);
        plan.add_subtask(Subtask::new(
            "st-1".to_string(),
            "First subtask".to_string(),
            "Expected output".to_string(),
        ))
        .expect("Failed to add subtask");

        let result = PaladinResult {
            output: "Task completed".to_string(),
            usage: TokenUsage::new(200, 0),
            cost: None,
            execution_time_ms: 1000,
            loop_count: 3,
            stop_reason: StopReason::Completed,
            plan: Some(plan.clone()),
            handoff_history: Vec::new(),
            served_by: None,
            run_metadata: std::collections::BTreeMap::new(),
        };

        assert!(result.has_plan());
        assert_eq!(result.plan.as_ref().unwrap().original_task, "Test task");
        assert_eq!(result.plan.as_ref().unwrap().subtask_count(), 1);
        assert!(!result.has_handoffs());
    }

    #[test]
    fn test_paladin_result_with_handoff_history() {
        use paladin_core::platform::container::handoff::HandoffRecord;

        let mut record1 = HandoffRecord::new(
            "Coordinator".to_string(),
            "RustExpert".to_string(),
            "Debug Rust code".to_string(),
            1,
        );
        record1.set_result("Code debugged successfully".to_string());

        let record2 = HandoffRecord::new(
            "RustExpert".to_string(),
            "TestExpert".to_string(),
            "Write unit tests".to_string(),
            2,
        );

        let result = PaladinResult {
            output: "All tasks completed".to_string(),
            usage: TokenUsage::new(500, 0),
            cost: None,
            execution_time_ms: 3000,
            loop_count: 5,
            stop_reason: StopReason::Completed,
            plan: None,
            handoff_history: vec![record1, record2],
            served_by: None,
            run_metadata: std::collections::BTreeMap::new(),
        };

        assert!(!result.has_plan());
        assert!(result.has_handoffs());
        assert_eq!(result.handoff_count(), 2);
        assert_eq!(result.handoff_history[0].from_agent, "Coordinator");
        assert_eq!(result.handoff_history[0].to_agent, "RustExpert");
        assert_eq!(
            result.handoff_history[0].result.as_ref().unwrap(),
            "Code debugged successfully"
        );
        assert_eq!(result.handoff_history[1].depth, 2);
    }

    #[test]
    fn test_paladin_result_serialization_with_new_fields() {
        use paladin_core::platform::container::handoff::HandoffRecord;
        use paladin_core::platform::container::planning::{Subtask, TaskPlan};

        let mut plan = TaskPlan::new("Complex task".to_string(), 3);
        plan.add_subtask(Subtask::new(
            "st-1".to_string(),
            "Step 1".to_string(),
            "Output 1".to_string(),
        ))
        .expect("Failed to add subtask");

        let record = HandoffRecord::new(
            "Agent1".to_string(),
            "Agent2".to_string(),
            "Subtask".to_string(),
            1,
        );

        let result = PaladinResult {
            output: "Final output".to_string(),
            usage: TokenUsage::new(300, 0),
            cost: None,
            execution_time_ms: 2000,
            loop_count: 4,
            stop_reason: StopReason::Completed,
            plan: Some(plan),
            handoff_history: vec![record],
            served_by: None,
            run_metadata: std::collections::BTreeMap::new(),
        };

        // Serialize
        let json = serde_json::to_string(&result).expect("Failed to serialize");
        assert!(json.contains("\"plan\""));
        assert!(json.contains("\"handoff_history\""));
        assert!(json.contains("Complex task"));
        assert!(json.contains("Agent1"));

        // Deserialize
        let deserialized: PaladinResult =
            serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(deserialized.output, "Final output");
        assert!(deserialized.has_plan());
        assert!(deserialized.has_handoffs());
        assert_eq!(deserialized.handoff_count(), 1);
    }

    /// D-25: a `PaladinResult` JSON document persisted before this phase --
    /// carrying the retired `token_count` key and no `usage` key at all --
    /// deserialises with `usage == TokenUsage::default()`, never with the
    /// retired key's value mapped forward into `usage.total_tokens`.
    #[test]
    fn test_paladin_result_deserialization_backward_compatibility() {
        // Old JSON format without plan and handoff_history fields
        let old_json = r#"{
            "output": "Old result",
            "token_count": 150,
            "execution_time_ms": 800,
            "loop_count": 2,
            "stop_reason": "Completed"
        }"#;

        // Should deserialize successfully with default values for new fields
        let result: PaladinResult =
            serde_json::from_str(old_json).expect("Failed to deserialize old format");

        assert_eq!(result.output, "Old result");
        assert_eq!(result.usage, TokenUsage::default());
        assert_eq!(result.execution_time_ms, 800);
        assert_eq!(result.loop_count, 2);
        assert_eq!(result.stop_reason, StopReason::Completed);

        // New fields should have default values
        assert!(result.plan.is_none());
        assert!(result.handoff_history.is_empty());
        assert!(!result.has_plan());
        assert!(!result.has_handoffs());
    }

    #[test]
    fn test_paladin_result_new_constructor() {
        let result = PaladinResult::new(
            "Constructor test".to_string(),
            TokenUsage::new(250, 0),
            1500,
            3,
            StopReason::MaxLoops,
        );

        assert_eq!(result.output, "Constructor test");
        assert_eq!(result.usage.total_tokens, 250);
        assert_eq!(result.execution_time_ms, 1500);
        assert_eq!(result.loop_count, 3);
        assert_eq!(result.stop_reason, StopReason::MaxLoops);
        assert!(result.plan.is_none());
        assert!(result.handoff_history.is_empty());
    }
}
