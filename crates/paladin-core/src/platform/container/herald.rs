//! Herald trait for formatting Paladin execution results
//!
//! The Herald system provides a flexible, extensible mechanism for formatting
//! Paladin and Battalion execution results into multiple output formats (JSON,
//! Markdown, tables, etc.). Heralds enable consistent output formatting across
//! CLI tools, APIs, logging systems, and external integrations.
//!
//! # Examples
//!
//! ```rust,ignore
//! use paladin_core::platform::container::herald::Herald;
//! use paladin::infrastructure::adapters::herald::JsonHerald;
//!
//! let herald = JsonHerald::new();
//! let formatted = herald.format_paladin_result(&result)?;
//! println!("{}", formatted);
//! ```

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::platform::container::allowance::{AllowanceWarning, HaltReason};
use crate::platform::container::cost::Cost;

// Re-export actual domain types for Herald consumers
pub use crate::platform::container::battalion::BattalionResult;
pub use crate::platform::container::execution_result::PaladinResult;
pub use crate::platform::container::paladin_error::PaladinError;
pub use crate::platform::container::token_usage::TokenUsage;

// Re-export HeraldError for convenience
pub use super::herald_error::HeraldError;

/// Herald trait for formatting Paladin execution results
///
/// This trait defines the contract for all output formatters in the Paladin system.
/// Implementors transform execution results into specific formats (JSON, Markdown, etc.)
/// while preserving all metadata and supporting both complete and streaming output modes.
///
/// # Thread Safety
///
/// All Herald implementations must be `Send + Sync` to support async execution
/// and concurrent access across multiple threads.
///
/// # Output Modes
///
/// Heralds support two output modes:
/// - **Complete Mode**: Format entire results after execution completes
/// - **Streaming Mode**: Format output progressively as it arrives
pub trait Herald: Send + Sync {
    /// Format a complete Paladin execution result
    ///
    /// This method takes a completed `PaladinResult` and formats it according
    /// to the Herald's output format. All metadata (tokens, timing, errors) must
    /// be included in the formatted output.
    ///
    /// # Arguments
    ///
    /// * `result` - The Paladin execution result to format
    ///
    /// # Returns
    ///
    /// Returns formatted output as a `String` or a `HeraldError` if formatting fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let formatted = herald.format_paladin_result(&result)?;
    /// println!("{}", formatted);
    /// ```
    fn format_paladin_result(&self, result: &PaladinResult) -> Result<String, HeraldError>;

    /// Format a complete Battalion execution result
    ///
    /// This method formats the aggregated results from a Battalion execution,
    /// including individual Paladin outputs, execution order/parallelism, and
    /// aggregated metadata.
    ///
    /// # Arguments
    ///
    /// * `result` - The Battalion execution result to format
    ///
    /// # Returns
    ///
    /// Returns formatted output as a `String` or a `HeraldError` if formatting fails.
    fn format_battalion_result(&self, result: &BattalionResult) -> Result<String, HeraldError>;

    /// Format a streaming chunk of output
    ///
    /// This method formats partial output as it arrives during streaming execution.
    /// The formatter may buffer chunks or return formatted output immediately,
    /// depending on the format requirements.
    ///
    /// # Arguments
    ///
    /// * `chunk` - A partial output chunk from streaming execution
    ///
    /// # Returns
    ///
    /// Returns `Some(String)` with formatted output if ready, `None` if buffering,
    /// or a `HeraldError` if formatting fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// while let Some(chunk) = stream.next().await {
    ///     if let Some(formatted) = herald.format_stream_chunk(&chunk)? {
    ///         print!("{}", formatted);
    ///     }
    /// }
    /// ```
    fn format_stream_chunk(&self, chunk: &StreamChunk) -> Result<Option<String>, HeraldError>;

    /// Finalize streaming output with metadata
    ///
    /// This method is called after streaming completes to append final metadata
    /// (execution time, token counts, etc.) to the formatted output.
    ///
    /// # Arguments
    ///
    /// * `metadata` - Execution metadata from the completed stream
    ///
    /// # Returns
    ///
    /// Returns formatted metadata as a `String` or a `HeraldError` if formatting fails.
    fn finalize_stream(&self, metadata: &ExecutionMetadata) -> Result<String, HeraldError>;

    /// Format an error for display
    ///
    /// This method formats Paladin errors in a way consistent with the Herald's
    /// output format. Unlike other methods, this never returns an error - it
    /// provides a best-effort formatted representation.
    ///
    /// # Arguments
    ///
    /// * `error` - The Paladin error to format
    ///
    /// # Returns
    ///
    /// Returns formatted error as a `String`.
    fn format_error(&self, error: &PaladinError) -> String;

    /// Get the formatter name/identifier
    ///
    /// Returns a unique identifier for this formatter (e.g., "json", "markdown", "table").
    /// Used for formatter registration and selection.
    fn name(&self) -> &str;

    /// Get the formatter's MIME type
    ///
    /// Returns the MIME type for the formatted output (e.g., "application/json",
    /// "text/markdown", "text/plain"). Useful for HTTP responses and content
    /// negotiation.
    fn mime_type(&self) -> &str;
}

/// Streaming chunk of output
///
/// Represents a single chunk of output during streaming execution.
/// Each chunk has a unique ID, sequence number, timestamp, and extensible metadata
/// for tracking, debugging, and custom provider-specific information.
///
/// # Fields
///
/// * `chunk_id` - Unique identifier for this specific chunk (UUID v4)
/// * `sequence_number` - Order in the stream (0-indexed), ensures proper ordering
/// * `timestamp` - When this chunk was generated (UTC timezone)
/// * `content` - The actual content/text of this chunk
/// * `token_count` - Approximate token count in this chunk (if available from provider)
/// * `is_final` - Whether this is the last chunk in the stream (enables cleanup logic)
/// * `metadata` - Extensible HashMap for provider-specific or custom metadata
///
/// # Extensible Metadata
///
/// The `metadata` field allows adding custom information without changing the struct:
/// - Provider-specific data (model confidence, temperature, etc.)
/// - Performance metrics (generation time, API latency)
/// - Debugging information (prompt hash, request ID)
/// - Custom application data
///
/// # Examples
///
/// ## Basic Usage
///
/// ```
/// use paladin_core::platform::container::herald::StreamChunk;
/// use uuid::Uuid;
/// use chrono::Utc;
///
/// let chunk = StreamChunk::builder()
///     .chunk_id(Uuid::new_v4())
///     .sequence_number(0)
///     .timestamp(Utc::now())
///     .content("Hello, world!".to_string())
///     .is_final(false)
///     .build()
///     .unwrap();
/// ```
///
/// ## With Token Count
///
/// ```
/// use paladin_core::platform::container::herald::StreamChunk;
/// use uuid::Uuid;
/// use chrono::Utc;
///
/// let chunk = StreamChunk::builder()
///     .chunk_id(Uuid::new_v4())
///     .sequence_number(5)
///     .timestamp(Utc::now())
///     .content("Processing data...".to_string())
///     .token_count(15)
///     .is_final(false)
///     .build()
///     .unwrap();
/// ```
///
/// ## With Custom Metadata
///
/// ```
/// use paladin_core::platform::container::herald::StreamChunk;
/// use uuid::Uuid;
/// use chrono::Utc;
/// use serde_json::json;
///
/// let chunk = StreamChunk::builder()
///     .chunk_id(Uuid::new_v4())
///     .sequence_number(0)
///     .timestamp(Utc::now())
///     .content("Result: 42".to_string())
///     .token_count(5)
///     .is_final(true)
///     .add_metadata("confidence".to_string(), json!(0.95))
///     .add_metadata("model_temperature".to_string(), json!(0.7))
///     .add_metadata("response_time_ms".to_string(), json!(350))
///     .build()
///     .unwrap();
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamChunk {
    /// Unique identifier for this chunk
    pub chunk_id: Uuid,

    /// Sequence number in the stream (0-indexed)
    pub sequence_number: u64,

    /// Timestamp when chunk was generated
    pub timestamp: DateTime<Utc>,

    /// Content of this chunk
    pub content: String,

    /// Approximate token count in this chunk
    pub token_count: Option<u32>,

    /// Whether this is the final chunk in the stream
    pub is_final: bool,

    /// Extensible metadata for future fields
    #[serde(flatten)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl StreamChunk {
    /// Create a new StreamChunkBuilder
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_core::platform::container::herald::StreamChunk;
    /// use uuid::Uuid;
    /// use chrono::Utc;
    ///
    /// let chunk = StreamChunk::builder()
    ///     .chunk_id(Uuid::new_v4())
    ///     .sequence_number(0)
    ///     .timestamp(Utc::now())
    ///     .content("chunk content".to_string())
    ///     .is_final(false)
    ///     .build()
    ///     .unwrap();
    /// ```
    pub fn builder() -> StreamChunkBuilder {
        StreamChunkBuilder::default()
    }
}

/// Builder for StreamChunk
///
/// Provides a fluent interface for constructing StreamChunk instances
/// with validation.
#[derive(Default)]
pub struct StreamChunkBuilder {
    chunk_id: Option<Uuid>,
    sequence_number: Option<u64>,
    timestamp: Option<DateTime<Utc>>,
    content: Option<String>,
    token_count: Option<u32>,
    is_final: Option<bool>,
    metadata: HashMap<String, serde_json::Value>,
}

impl StreamChunkBuilder {
    /// Set the chunk ID
    pub fn chunk_id(mut self, chunk_id: Uuid) -> Self {
        self.chunk_id = Some(chunk_id);
        self
    }

    /// Set the sequence number
    pub fn sequence_number(mut self, sequence_number: u64) -> Self {
        self.sequence_number = Some(sequence_number);
        self
    }

    /// Set the timestamp
    pub fn timestamp(mut self, timestamp: DateTime<Utc>) -> Self {
        self.timestamp = Some(timestamp);
        self
    }

    /// Set the content
    pub fn content(mut self, content: String) -> Self {
        self.content = Some(content);
        self
    }

    /// Set the token count
    pub fn token_count(mut self, token_count: u32) -> Self {
        self.token_count = Some(token_count);
        self
    }

    /// Set whether this is the final chunk
    pub fn is_final(mut self, is_final: bool) -> Self {
        self.is_final = Some(is_final);
        self
    }

    /// Add a metadata entry
    pub fn add_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Build the StreamChunk
    ///
    /// # Errors
    ///
    /// Returns an error if required fields are missing
    pub fn build(self) -> Result<StreamChunk, HeraldError> {
        Ok(StreamChunk {
            chunk_id: self
                .chunk_id
                .ok_or_else(|| HeraldError::InvalidResult("chunk_id is required".to_string()))?,
            sequence_number: self.sequence_number.ok_or_else(|| {
                HeraldError::InvalidResult("sequence_number is required".to_string())
            })?,
            timestamp: self
                .timestamp
                .ok_or_else(|| HeraldError::InvalidResult("timestamp is required".to_string()))?,
            content: self
                .content
                .ok_or_else(|| HeraldError::InvalidResult("content is required".to_string()))?,
            token_count: self.token_count,
            is_final: self
                .is_final
                .ok_or_else(|| HeraldError::InvalidResult("is_final is required".to_string()))?,
            metadata: self.metadata,
        })
    }
}

/// Metadata key under which [`ExecutionMetadataBuilder::cost`] records a `Cost`'s currency code
/// inside [`ExecutionMetadata::metadata`] (D-04) — read back by
/// [`ExecutionMetadata::cost_currency`] and [`ExecutionMetadata::cost_display`].
pub const COST_CURRENCY_METADATA_KEY: &str = "cost_currency";

/// The [`ExecutionMetadata::metadata`] key under which the Treasurer's allowance warnings for a
/// run are recorded (D-18): a JSON array of [`AllowanceWarning`], present only when at least one
/// warning was won. Read back through [`ExecutionMetadata::allowance_warning_display`].
pub const ALLOWANCE_WARNING_METADATA_KEY: &str = "treasurer.allowance_warning";

/// The [`ExecutionMetadata::metadata`] key under which the Treasurer's halt reason for a run is
/// recorded (D-19): the one rendered line of [`HaltReason::herald_line`] as a JSON string, present
/// only when the run was halted by an allowance. Read back through
/// [`ExecutionMetadata::halt_reason_display`].
pub const HALT_REASON_METADATA_KEY: &str = "treasurer.halt_reason";

/// Execution metadata for streaming with complete telemetry
///
/// Tracks comprehensive execution metrics including timing, token usage,
/// costs, and errors. Provides complete observability for Paladin executions
/// with support for extensible custom metadata.
///
/// # Fields
///
/// * `execution_id` - Unique identifier for this execution (UUID v4)
/// * `start_time` - When execution started (UTC timezone)
/// * `end_time` - When execution completed (None if still running)
/// * `duration_ms` - Calculated execution duration in milliseconds
/// * `model_used` - LLM model identifier (e.g., "gpt-4o-mini", "claude-3")
/// * `token_usage` - Token consumption statistics (prompt, completion, total)
/// * `cost_estimate` - produced by the Treasurer (per-call pricing at the `LlmPort` boundary,
///   D-09); the display-edge float derived from the authoritative `Cost` nano-unit figure (D-03)
/// * `error_count` - Number of errors encountered during execution
/// * `metadata` - Extensible HashMap for custom telemetry and provider-specific data
///
/// # Telemetry Use Cases
///
/// - **Performance Monitoring**: Track execution times, identify slow operations
/// - **Cost Tracking**: Monitor token usage and estimated costs per execution
/// - **Error Analysis**: Track error frequency and patterns
/// - **Model Comparison**: Compare performance across different models
/// - **Resource Planning**: Analyze token usage patterns for capacity planning
///
/// # Examples
///
/// ## Basic Usage
///
/// ```
/// use paladin_core::platform::container::herald::ExecutionMetadata;
/// use paladin_core::platform::container::token_usage::TokenUsage;
/// use chrono::Utc;
/// use uuid::Uuid;
///
/// let metadata = ExecutionMetadata::builder()
///     .execution_id(Uuid::new_v4())
///     .start_time(Utc::now())
///     .model_used("gpt-4o-mini".to_string())
///     .token_usage(TokenUsage::new(100, 50))
///     .build()
///     .expect("Valid metadata");
/// ```
///
/// ## Complete Execution with Duration Calculation
///
/// ```
/// use paladin_core::platform::container::herald::ExecutionMetadata;
/// use paladin_core::platform::container::token_usage::TokenUsage;
/// use chrono::Utc;
/// use uuid::Uuid;
///
/// let start = Utc::now();
///
/// // ... perform execution ...
///
/// let mut metadata = ExecutionMetadata::builder()
///     .execution_id(Uuid::new_v4())
///     .start_time(start)
///     .end_time(Utc::now())
///     .model_used("gpt-4o-mini".to_string())
///     .token_usage(TokenUsage::new(250, 500))
///     .build()
///     .unwrap();
///
/// // Calculate duration from timestamps
/// metadata.calculate_duration();
/// println!("Execution took {} ms", metadata.duration_ms.unwrap());
/// ```
///
/// ## With Cost Estimation and Error Tracking
///
/// `cost_estimate` is produced by the Treasurer (per-call pricing at the `LlmPort` boundary,
/// D-09): build a real [`Cost`] and attach it through
/// [`ExecutionMetadataBuilder::cost`] rather than setting the raw float directly.
///
/// ```
/// use paladin_core::platform::container::cost::{Cost, CurrencyCode};
/// use paladin_core::platform::container::herald::ExecutionMetadata;
/// use paladin_core::platform::container::token_usage::TokenUsage;
/// use chrono::Utc;
/// use uuid::Uuid;
///
/// let cost = Cost::new(45_000_000, CurrencyCode::new("USD")?);
/// let metadata = ExecutionMetadata::builder()
///     .execution_id(Uuid::new_v4())
///     .start_time(Utc::now())
///     .end_time(Utc::now())
///     .duration_ms(2500)
///     .model_used("gpt-4o-mini".to_string())
///     .token_usage(TokenUsage::new(1000, 2000))
///     .cost(&cost)
///     .error_count(2)        // Encountered 2 retryable errors
///     .build()
///     .unwrap();
///
/// assert_eq!(metadata.cost_display().as_deref(), Some("0.0450 USD"));
/// assert_eq!(metadata.cost_currency(), Some("USD"));
/// # Ok::<(), paladin_core::platform::container::cost::CostError>(())
/// ```
///
/// ## With Custom Metadata
///
/// ```
/// use paladin_core::platform::container::herald::ExecutionMetadata;
/// use paladin_core::platform::container::token_usage::TokenUsage;
/// use chrono::Utc;
/// use uuid::Uuid;
/// use serde_json::json;
///
/// let metadata = ExecutionMetadata::builder()
///     .execution_id(Uuid::new_v4())
///     .start_time(Utc::now())
///     .model_used("gpt-4o-mini".to_string())
///     .token_usage(TokenUsage::new(150, 300))
///     .add_metadata("user_id".to_string(), json!("user_123"))
///     .add_metadata("request_source".to_string(), json!("api"))
///     .add_metadata("cache_hit".to_string(), json!(false))
///     .add_metadata("model_temperature".to_string(), json!(0.7))
///     .build()
///     .unwrap();
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionMetadata {
    /// Unique execution identifier
    pub execution_id: Uuid,
    /// Execution start timestamp
    pub start_time: DateTime<Utc>,
    /// Execution end timestamp (None if still running)
    pub end_time: Option<DateTime<Utc>>,
    /// Calculated duration in milliseconds
    pub duration_ms: Option<u64>,
    /// Model identifier used for execution
    pub model_used: String,
    /// Token usage statistics
    pub token_usage: TokenUsage,
    /// produced by the Treasurer (per-call pricing at the `LlmPort` boundary, D-09): the
    /// display-edge `f64` derived exactly once from the authoritative `Cost` nano-unit figure
    /// (D-03, `nanos as f64 / 1e9`). Set through [`ExecutionMetadataBuilder::cost`] rather than
    /// this raw field directly. `None` when the run's model had no configured price.
    pub cost_estimate: Option<f64>,
    /// Number of errors encountered during execution
    pub error_count: u32,
    /// Extensible metadata for custom fields
    #[serde(flatten)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl ExecutionMetadata {
    /// Create a new builder for ExecutionMetadata
    pub fn builder() -> ExecutionMetadataBuilder {
        ExecutionMetadataBuilder::default()
    }

    /// Calculate duration from start_time and end_time
    ///
    /// If end_time is set, calculates the duration in milliseconds
    /// and stores it in duration_ms field.
    pub fn calculate_duration(&mut self) {
        if let Some(end) = self.end_time {
            let duration = end.signed_duration_since(self.start_time);
            self.duration_ms = Some(duration.num_milliseconds() as u64);
        }
    }

    /// Get the cost estimate, produced by the Treasurer
    ///
    /// Returns the `cost_estimate` field as stored: the display-edge `f64` produced by the
    /// Treasurer (per-call pricing at the `LlmPort` boundary, D-09) through
    /// [`ExecutionMetadataBuilder::cost`]. `None` when the run's model had no configured price.
    pub fn total_cost(&self) -> Option<f64> {
        self.cost_estimate
    }

    /// The currency code this execution's cost is denominated in, if a cost was set through
    /// [`ExecutionMetadataBuilder::cost`] (stored under [`COST_CURRENCY_METADATA_KEY`] in
    /// [`ExecutionMetadata::metadata`]).
    pub fn cost_currency(&self) -> Option<&str> {
        self.metadata
            .get(COST_CURRENCY_METADATA_KEY)
            .and_then(|value| value.as_str())
    }

    /// Render the cost estimate for display (D-04): four decimals followed by the currency code
    /// when one is known (`"0.0450 USD"`), or the bare four-decimal number when it is not.
    /// `None` when no cost was ever set.
    pub fn cost_display(&self) -> Option<String> {
        let cost = self.cost_estimate?;
        Some(match self.cost_currency() {
            Some(code) => format!("{cost:.4} {code}"),
            None => format!("{cost:.4}"),
        })
    }

    /// Record the run's won allowance warnings under [`ALLOWANCE_WARNING_METADATA_KEY`] as a
    /// JSON array (D-18). Does nothing for an empty slice, so a run without a warning keeps
    /// byte-identical metadata.
    ///
    /// # Examples
    ///
    /// ```
    /// use chrono::Utc;
    /// use paladin_core::platform::container::herald::ExecutionMetadata;
    /// use paladin_core::platform::container::token_usage::TokenUsage;
    /// use uuid::Uuid;
    ///
    /// let mut metadata = ExecutionMetadata::builder()
    ///     .execution_id(Uuid::new_v4())
    ///     .start_time(Utc::now())
    ///     .model_used("gpt-4o-mini".to_string())
    ///     .token_usage(TokenUsage::new(1, 1))
    ///     .build()?;
    /// metadata.with_allowance_warnings(&[]);
    /// assert_eq!(metadata.allowance_warning_display(), None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn with_allowance_warnings(&mut self, warnings: &[AllowanceWarning]) {
        if warnings.is_empty() {
            return;
        }
        if let Ok(value) = serde_json::to_value(warnings) {
            self.metadata
                .insert(ALLOWANCE_WARNING_METADATA_KEY.to_string(), value);
        }
    }

    /// Render the run's allowance warnings for display (D-18): one
    /// [`AllowanceWarning::herald_line`] per warning, joined with `"; "`. `None` when the key is
    /// absent, the array is empty or it does not deserialize -- a herald never fails because of
    /// this line.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_core::platform::container::allowance::{
    ///     AllowanceLimitKind, AllowanceScopeKind, AllowanceWarning,
    /// };
    /// use chrono::Utc;
    /// use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    /// use paladin_core::platform::container::herald::ExecutionMetadata;
    /// use paladin_core::platform::container::token_usage::TokenUsage;
    /// use uuid::Uuid;
    ///
    /// let usd = CurrencyCode::new("USD")?;
    /// let warning = AllowanceWarning {
    ///     scope_kind: AllowanceScopeKind::Tenant,
    ///     limit_kind: AllowanceLimitKind::Lifetime,
    ///     balance: Cost::new(20_500_000_000, usd.clone()),
    ///     ceiling: Cost::new(25_000_000_000, usd),
    ///     window_start: None,
    ///     window_end: None,
    ///     warn_at: 80,
    /// };
    /// let mut metadata = ExecutionMetadata::builder()
    ///     .execution_id(Uuid::new_v4())
    ///     .start_time(Utc::now())
    ///     .model_used("gpt-4o-mini".to_string())
    ///     .token_usage(TokenUsage::new(1, 1))
    ///     .build()?;
    /// metadata.with_allowance_warnings(&[warning]);
    /// assert_eq!(
    ///     metadata.allowance_warning_display().as_deref(),
    ///     Some("\u{26A0} allowance: 82% of 25.0000 USD (tenant, lifetime cap)")
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn allowance_warning_display(&self) -> Option<String> {
        let value = self.metadata.get(ALLOWANCE_WARNING_METADATA_KEY)?;
        let warnings: Vec<AllowanceWarning> = serde_json::from_value(value.clone()).ok()?;
        if warnings.is_empty() {
            return None;
        }
        Some(
            warnings
                .iter()
                .map(AllowanceWarning::herald_line)
                .collect::<Vec<_>>()
                .join("; "),
        )
    }

    /// Record why the run was halted under [`HALT_REASON_METADATA_KEY`] as the one rendered
    /// [`HaltReason::herald_line`] (D-19). The stored value is the display line only -- the
    /// scope kind, the figures and the window end -- so no tenant id, key name or key value can
    /// reach a herald through this key (D-00g).
    ///
    /// # Examples
    ///
    /// ```
    /// use chrono::Utc;
    /// use paladin_core::platform::container::allowance::HaltReason;
    /// use paladin_core::platform::container::herald::ExecutionMetadata;
    /// use paladin_core::platform::container::token_usage::TokenUsage;
    /// use uuid::Uuid;
    ///
    /// let mut metadata = ExecutionMetadata::builder()
    ///     .execution_id(Uuid::new_v4())
    ///     .start_time(Utc::now())
    ///     .model_used("gpt-4o-mini".to_string())
    ///     .token_usage(TokenUsage::new(1, 1))
    ///     .build()?;
    /// assert_eq!(metadata.halt_reason_display(), None);
    /// metadata.with_halt_reason(&HaltReason::LedgerUnavailable);
    /// assert!(metadata.halt_reason_display().is_some());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn with_halt_reason(&mut self, reason: &HaltReason) {
        self.metadata.insert(
            HALT_REASON_METADATA_KEY.to_string(),
            serde_json::Value::String(reason.herald_line()),
        );
    }

    /// Render the run's halt reason for display (D-19): the line recorded by
    /// [`ExecutionMetadata::with_halt_reason`]. `None` when the key is absent or its value is not
    /// a string -- a herald never fails because of this line.
    ///
    /// # Examples
    ///
    /// ```
    /// use chrono::Utc;
    /// use paladin_core::platform::container::allowance::HaltReason;
    /// use paladin_core::platform::container::herald::ExecutionMetadata;
    /// use paladin_core::platform::container::token_usage::TokenUsage;
    /// use uuid::Uuid;
    ///
    /// let mut metadata = ExecutionMetadata::builder()
    ///     .execution_id(Uuid::new_v4())
    ///     .start_time(Utc::now())
    ///     .model_used("gpt-4o-mini".to_string())
    ///     .token_usage(TokenUsage::new(1, 1))
    ///     .build()?;
    /// metadata.with_halt_reason(&HaltReason::LedgerUnavailable);
    /// assert_eq!(
    ///     metadata.halt_reason_display().as_deref(),
    ///     Some("\u{26D4} halted: allowance could not be evaluated (ledger unavailable)")
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn halt_reason_display(&self) -> Option<String> {
        self.metadata
            .get(HALT_REASON_METADATA_KEY)?
            .as_str()
            .map(str::to_owned)
    }

    /// Build [`ExecutionMetadata`] from a completed run's
    /// [`TraceEvent::RunFinished`](crate::platform::container::trace::TraceEvent::RunFinished)
    /// (D-12): the engine-path producer that hands the Treasurer's per-run cost — and every
    /// other run-level figure a `TraceDispatcher` already accumulated — to
    /// [`Herald::finalize_stream`]. This is the engine's counterpart to the agent loop's own
    /// streamed-completion producer (`PaladinExecutionService::stream_execution_metadata`,
    /// 38-02): a `TraceSink` (`HeraldTraceSink`, 38-08) calls this once per engine dispatch
    /// (`start`, `resume`, `resume_with`, `fork`), covering that dispatch's own calls.
    ///
    /// Returns `None` for any [`TraceRecord`](crate::platform::container::trace::TraceRecord)
    /// whose event is not [`TraceEvent::RunFinished`](crate::platform::container::trace::TraceEvent::RunFinished) —
    /// a `HeraldTraceSink` calls this on every record it sees and only acts on `Some`.
    ///
    /// `execution_id` is parsed from the record's `run_id` (a UUID string); a fresh
    /// `Uuid::new_v4()` stands in when there is no run id or it fails to parse (a bare engine
    /// with no Platform API run wrapping it has no run identity). `end_time` is the record's own
    /// `at` timestamp; `start_time` is derived by subtracting `duration_ms` (converted to a
    /// [`chrono::Duration`] with a saturating `u64` -> `i64` conversion, so an implausibly large
    /// duration never panics). `token_usage` and, when priced, `cost` come straight from the
    /// event through [`ExecutionMetadataBuilder::cost`] — the single display-edge conversion
    /// (D-03) — so an unpriced run's `cost_estimate` stays `None`, never a fabricated zero
    /// (D-00c). `error_count` is `1` for [`RunFinishStatus::Failed`](crate::platform::container::trace::RunFinishStatus::Failed),
    /// `0` otherwise. The record's `thread_id` and the status's own serialized name are recorded
    /// under the `thread_id`/`run_status` metadata keys for callers that want them.
    ///
    /// Every field the builder requires is set from the event, so `build()` cannot fail here —
    /// this always returns `Some` for an actual `RunFinished` record.
    ///
    /// # Examples
    ///
    /// ```
    /// use chrono::Utc;
    /// use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    /// use paladin_core::platform::container::herald::ExecutionMetadata;
    /// use paladin_core::platform::container::run::RunId;
    /// use paladin_core::platform::container::token_usage::TokenUsage;
    /// use paladin_core::platform::container::trace::{RunFinishStatus, TraceEvent, TraceRecord};
    /// use paladin_core::platform::container::waypoint::ThreadId;
    ///
    /// let cost = Cost::new(22_500_000, CurrencyCode::new("USD")?);
    /// let record = TraceRecord {
    ///     thread_id: ThreadId::new("t1")?,
    ///     run_id: Some(RunId::new_v7()),
    ///     seq: 1,
    ///     at: Utc::now(),
    ///     event: TraceEvent::RunFinished {
    ///         status: RunFinishStatus::Completed,
    ///         total_supersteps: 3,
    ///         usage: TokenUsage::new(1_000, 2_000),
    ///         cost: Some(cost),
    ///         halt_reason: None,
    ///         duration_ms: 1_500,
    ///         trace_dropped_total: 0,
    ///     },
    /// };
    ///
    /// let metadata = ExecutionMetadata::from_run_finished(&record, "gpt-4o-mini")
    ///     .expect("a RunFinished record always produces metadata");
    /// assert_eq!(metadata.cost_display().as_deref(), Some("0.0225 USD"));
    /// assert_eq!(metadata.duration_ms, Some(1_500));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_run_finished(
        record: &crate::platform::container::trace::TraceRecord,
        model_used: impl Into<String>,
    ) -> Option<ExecutionMetadata> {
        use crate::platform::container::trace::{RunFinishStatus, TraceEvent};

        let TraceEvent::RunFinished {
            status,
            usage,
            cost,
            duration_ms,
            ..
        } = &record.event
        else {
            return None;
        };

        let execution_id = record
            .run_id
            .as_ref()
            .and_then(|run_id| Uuid::parse_str(run_id.as_str()).ok())
            .unwrap_or_else(Uuid::new_v4);

        let elapsed =
            chrono::Duration::milliseconds(i64::try_from(*duration_ms).unwrap_or(i64::MAX));
        let start_time = record.at - elapsed;

        let error_count = if *status == RunFinishStatus::Failed {
            1
        } else {
            0
        };

        let run_status = serde_json::to_value(status)
            .ok()
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_default();

        let mut builder = ExecutionMetadata::builder()
            .execution_id(execution_id)
            .start_time(start_time)
            .end_time(record.at)
            .duration_ms(*duration_ms)
            .model_used(model_used.into())
            .token_usage(usage.clone())
            .error_count(error_count)
            .add_metadata(
                "thread_id".to_string(),
                serde_json::Value::String(record.thread_id.as_str().to_string()),
            )
            .add_metadata(
                "run_status".to_string(),
                serde_json::Value::String(run_status),
            );

        if let Some(cost) = cost {
            builder = builder.cost(cost);
        }

        builder.build().ok()
    }
}

/// Builder for ExecutionMetadata
#[derive(Default)]
pub struct ExecutionMetadataBuilder {
    execution_id: Option<Uuid>,
    start_time: Option<DateTime<Utc>>,
    end_time: Option<DateTime<Utc>>,
    duration_ms: Option<u64>,
    model_used: Option<String>,
    token_usage: Option<TokenUsage>,
    cost_estimate: Option<f64>,
    error_count: u32,
    metadata: HashMap<String, serde_json::Value>,
}

impl ExecutionMetadataBuilder {
    /// Set the execution ID
    pub fn execution_id(mut self, execution_id: Uuid) -> Self {
        self.execution_id = Some(execution_id);
        self
    }

    /// Set the start time
    pub fn start_time(mut self, start_time: DateTime<Utc>) -> Self {
        self.start_time = Some(start_time);
        self
    }

    /// Set the end time
    pub fn end_time(mut self, end_time: DateTime<Utc>) -> Self {
        self.end_time = Some(end_time);
        self
    }

    /// Set the duration in milliseconds
    pub fn duration_ms(mut self, duration_ms: u64) -> Self {
        self.duration_ms = Some(duration_ms);
        self
    }

    /// Set the model used
    pub fn model_used(mut self, model_used: String) -> Self {
        self.model_used = Some(model_used);
        self
    }

    /// Set the token usage
    pub fn token_usage(mut self, token_usage: TokenUsage) -> Self {
        self.token_usage = Some(token_usage);
        self
    }

    /// Set the raw cost estimate float directly — produced by the Treasurer (per-call pricing at
    /// the `LlmPort` boundary, D-09); prefer [`ExecutionMetadataBuilder::cost`], which derives
    /// this value from an authoritative [`Cost`] and also records the currency, over calling
    /// this method with a hand-computed figure.
    pub fn cost_estimate(mut self, cost_estimate: f64) -> Self {
        self.cost_estimate = Some(cost_estimate);
        self
    }

    /// Set the cost from an authoritative [`Cost`] (D-03, D-09): the one and only display-edge
    /// conversion, `nanos as f64 / 1e9`, and the currency code recorded under
    /// [`COST_CURRENCY_METADATA_KEY`] in [`ExecutionMetadata::metadata`] so
    /// [`ExecutionMetadata::cost_currency`] and [`ExecutionMetadata::cost_display`] can read it
    /// back.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    /// use paladin_core::platform::container::herald::ExecutionMetadata;
    /// use paladin_core::platform::container::token_usage::TokenUsage;
    /// use chrono::Utc;
    /// use uuid::Uuid;
    ///
    /// let cost = Cost::new(45_000_000, CurrencyCode::new("USD")?);
    /// let metadata = ExecutionMetadata::builder()
    ///     .execution_id(Uuid::new_v4())
    ///     .start_time(Utc::now())
    ///     .model_used("gpt-4o-mini".to_string())
    ///     .token_usage(TokenUsage::new(1_000, 2_000))
    ///     .cost(&cost)
    ///     .build()?;
    ///
    /// assert_eq!(metadata.cost_display().as_deref(), Some("0.0450 USD"));
    /// assert_eq!(metadata.cost_currency(), Some("USD"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn cost(mut self, cost: &Cost) -> Self {
        self.cost_estimate = Some(cost.nanos() as f64 / 1e9);
        self.metadata.insert(
            COST_CURRENCY_METADATA_KEY.to_string(),
            serde_json::Value::String(cost.currency().to_string()),
        );
        self
    }

    /// Set the error count
    pub fn error_count(mut self, error_count: u32) -> Self {
        self.error_count = error_count;
        self
    }

    /// Add a metadata entry
    pub fn add_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Build the ExecutionMetadata
    ///
    /// Returns an error if required fields are missing.
    pub fn build(self) -> Result<ExecutionMetadata, HeraldError> {
        Ok(ExecutionMetadata {
            execution_id: self.execution_id.ok_or_else(|| {
                HeraldError::InvalidResult("execution_id is required".to_string())
            })?,
            start_time: self
                .start_time
                .ok_or_else(|| HeraldError::InvalidResult("start_time is required".to_string()))?,
            end_time: self.end_time,
            duration_ms: self.duration_ms,
            model_used: self
                .model_used
                .ok_or_else(|| HeraldError::InvalidResult("model_used is required".to_string()))?,
            token_usage: self
                .token_usage
                .ok_or_else(|| HeraldError::InvalidResult("token_usage is required".to_string()))?,
            cost_estimate: self.cost_estimate,
            error_count: self.error_count,
            metadata: self.metadata,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_allowance_warning(
        balance: i64,
        scope: crate::platform::container::allowance::AllowanceScopeKind,
        limit: crate::platform::container::allowance::AllowanceLimitKind,
    ) -> AllowanceWarning {
        use chrono::TimeZone;
        let usd = crate::platform::container::cost::CurrencyCode::new("USD").unwrap();
        let windowed = limit == crate::platform::container::allowance::AllowanceLimitKind::Window;
        AllowanceWarning {
            scope_kind: scope,
            limit_kind: limit,
            balance: Cost::new(balance, usd.clone()),
            ceiling: Cost::new(25_000_000_000, usd),
            window_start: windowed
                .then(|| Utc.with_ymd_and_hms(2026, 10, 2, 0, 0, 0).single())
                .flatten(),
            window_end: windowed
                .then(|| Utc.with_ymd_and_hms(2026, 10, 3, 0, 0, 0).single())
                .flatten(),
            warn_at: 80,
        }
    }

    fn bare_metadata() -> ExecutionMetadata {
        ExecutionMetadata::builder()
            .execution_id(Uuid::new_v4())
            .start_time(Utc::now())
            .model_used("gpt-4o-mini".to_string())
            .token_usage(crate::platform::container::token_usage::TokenUsage::new(
                1, 1,
            ))
            .build()
            .unwrap()
    }

    #[test]
    fn allowance_warning_display_is_none_without_the_key() {
        assert_eq!(bare_metadata().allowance_warning_display(), None);
    }

    #[test]
    fn with_allowance_warnings_ignores_an_empty_slice() {
        let mut metadata = bare_metadata();
        metadata.with_allowance_warnings(&[]);
        assert!(
            !metadata
                .metadata
                .contains_key(ALLOWANCE_WARNING_METADATA_KEY)
        );
    }

    #[test]
    fn allowance_warning_display_joins_two_lines() {
        use crate::platform::container::allowance::{AllowanceLimitKind, AllowanceScopeKind};
        let mut metadata = bare_metadata();
        metadata.with_allowance_warnings(&[
            sample_allowance_warning(
                20_500_000_000,
                AllowanceScopeKind::ApiKey,
                AllowanceLimitKind::Window,
            ),
            sample_allowance_warning(
                21_000_000_000,
                AllowanceScopeKind::Tenant,
                AllowanceLimitKind::Lifetime,
            ),
        ]);
        let display = metadata.allowance_warning_display().unwrap();
        assert_eq!(
            display,
            "\u{26A0} allowance: 82% of 25.0000 USD (api_key, window resets 2026-10-03T00:00:00Z); \
             \u{26A0} allowance: 84% of 25.0000 USD (tenant, lifetime cap)"
        );
    }

    #[test]
    fn allowance_warning_display_is_none_for_an_undeserializable_value() {
        let mut metadata = bare_metadata();
        metadata.metadata.insert(
            ALLOWANCE_WARNING_METADATA_KEY.to_string(),
            serde_json::json!("not an array"),
        );
        assert_eq!(metadata.allowance_warning_display(), None);
        metadata.metadata.insert(
            ALLOWANCE_WARNING_METADATA_KEY.to_string(),
            serde_json::json!([]),
        );
        assert_eq!(metadata.allowance_warning_display(), None);
    }

    #[test]
    fn halt_reason_display_is_none_without_the_key() {
        assert_eq!(bare_metadata().halt_reason_display(), None);
    }

    #[test]
    fn with_halt_reason_records_one_line_under_the_key() {
        let mut metadata = bare_metadata();
        metadata.with_halt_reason(
            &crate::platform::container::allowance::HaltReason::LedgerUnavailable,
        );
        assert_eq!(
            metadata.halt_reason_display().as_deref(),
            Some("\u{26D4} halted: allowance could not be evaluated (ledger unavailable)")
        );
        assert!(metadata.metadata.contains_key(HALT_REASON_METADATA_KEY));
    }

    #[test]
    fn halt_reason_display_is_none_for_a_non_string_value() {
        let mut metadata = bare_metadata();
        metadata
            .metadata
            .insert(HALT_REASON_METADATA_KEY.to_string(), serde_json::json!(7));
        assert_eq!(metadata.halt_reason_display(), None);
    }

    // Mock Herald implementation for testing
    struct MockHerald;

    impl Herald for MockHerald {
        fn format_paladin_result(&self, result: &PaladinResult) -> Result<String, HeraldError> {
            Ok(format!("MOCK: {}", result.output))
        }

        fn format_battalion_result(&self, result: &BattalionResult) -> Result<String, HeraldError> {
            Ok(format!("MOCK BATTALION: {}", result.battalion_name))
        }

        fn format_stream_chunk(&self, chunk: &StreamChunk) -> Result<Option<String>, HeraldError> {
            if chunk.is_final {
                Ok(Some(chunk.content.clone()))
            } else {
                Ok(None)
            }
        }

        fn finalize_stream(&self, metadata: &ExecutionMetadata) -> Result<String, HeraldError> {
            Ok(format!(
                "Execution time: {}ms",
                metadata.duration_ms.unwrap_or(0)
            ))
        }

        fn format_error(&self, error: &PaladinError) -> String {
            format!("ERROR: {}", error)
        }

        fn name(&self) -> &str {
            "mock"
        }

        fn mime_type(&self) -> &str {
            "text/plain"
        }
    }

    #[test]
    fn test_herald_trait_object() {
        let herald: Box<dyn Herald> = Box::new(MockHerald);
        assert_eq!(herald.name(), "mock");
        assert_eq!(herald.mime_type(), "text/plain");
    }

    #[test]
    fn test_format_paladin_result() {
        use crate::platform::container::execution_result::StopReason;
        let herald = MockHerald;
        let result = PaladinResult {
            output: "Test output".to_string(),
            usage: crate::platform::container::token_usage::TokenUsage::new(100, 0),
            execution_time_ms: 1500,
            loop_count: 1,
            stop_reason: StopReason::Completed,
            ..Default::default()
        };

        let formatted = herald.format_paladin_result(&result).unwrap();
        assert_eq!(formatted, "MOCK: Test output");
    }

    #[test]
    fn test_format_battalion_result() {
        use crate::platform::container::battalion::{BattalionStatus, BattalionStrategy};
        use chrono::Utc;
        use uuid::Uuid;
        let herald = MockHerald;
        let result = BattalionResult {
            battalion_id: Uuid::new_v4(),
            battalion_name: "TestBattalion".to_string(),
            started_at: Utc::now(),
            completed_at: Utc::now(),
            final_output: "Combined output".to_string(),
            paladin_results: vec![],
            status: BattalionStatus::Completed,
            strategy_used: BattalionStrategy::Formation,
            strategy_selection_reasoning: None,
            strategy_selection_time_ms: 0,
            per_paladin_times: std::collections::HashMap::new(),
            per_paladin_tokens: std::collections::HashMap::new(),
            total_tokens: 0,
            paladin_success_count: 0,
            paladin_failure_count: 0,
            node_errors: Vec::new(),
        };

        let formatted = herald.format_battalion_result(&result).unwrap();
        assert_eq!(formatted, "MOCK BATTALION: TestBattalion");
    }

    #[test]
    fn test_format_stream_chunk() {
        let herald = MockHerald;
        let chunk = StreamChunk::builder()
            .chunk_id(Uuid::new_v4())
            .sequence_number(0)
            .timestamp(Utc::now())
            .content("partial output".to_string())
            .is_final(false)
            .build()
            .unwrap();

        let result = herald.format_stream_chunk(&chunk).unwrap();
        assert!(result.is_none());

        let final_chunk = StreamChunk::builder()
            .chunk_id(Uuid::new_v4())
            .sequence_number(1)
            .timestamp(Utc::now())
            .content("final output".to_string())
            .is_final(true)
            .build()
            .unwrap();

        let result = herald.format_stream_chunk(&final_chunk).unwrap();
        assert_eq!(result, Some("final output".to_string()));
    }

    #[test]
    fn test_finalize_stream() {
        let herald = MockHerald;
        let metadata = ExecutionMetadata::builder()
            .execution_id(Uuid::new_v4())
            .start_time(Utc::now())
            .model_used("test-model".to_string())
            .token_usage(TokenUsage::new(300, 200))
            .duration_ms(1234)
            .build()
            .unwrap();

        let formatted = herald.finalize_stream(&metadata).unwrap();
        assert_eq!(formatted, "Execution time: 1234ms");
    }

    #[test]
    fn test_format_error() {
        let herald = MockHerald;
        let error = PaladinError::ExecutionError("Something went wrong".to_string());

        let formatted = herald.format_error(&error);
        assert!(formatted.contains("ERROR"));
        assert!(formatted.contains("Something went wrong"));
    }

    #[test]
    fn test_herald_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<MockHerald>();
    }

    mod from_run_finished_tests {
        use super::*;
        use crate::platform::container::cost::{Cost, CurrencyCode};
        use crate::platform::container::run::RunId;
        use crate::platform::container::trace::{RunFinishStatus, TraceEvent, TraceRecord};
        use crate::platform::container::waypoint::{NodeId, NodeOutcomeKind, ThreadId};

        fn thread_id() -> ThreadId {
            ThreadId::new("t-from-run-finished").unwrap()
        }

        fn run_finished_record(
            status: RunFinishStatus,
            usage: TokenUsage,
            cost: Option<Cost>,
            duration_ms: u64,
        ) -> TraceRecord {
            TraceRecord {
                thread_id: thread_id(),
                run_id: Some(RunId::new_v7()),
                seq: 1,
                at: Utc::now(),
                event: TraceEvent::RunFinished {
                    status,
                    total_supersteps: 3,
                    usage,
                    cost,
                    duration_ms,
                    halt_reason: None,
                    trace_dropped_total: 0,
                },
            }
        }

        #[test]
        fn from_run_finished_builds_priced_metadata() {
            let cost = Cost::new(22_500_000, CurrencyCode::new("USD").unwrap());
            let record = run_finished_record(
                RunFinishStatus::Completed,
                TokenUsage::new(1_000, 2_000),
                Some(cost),
                1_500,
            );

            let metadata = ExecutionMetadata::from_run_finished(&record, "gpt-4o-mini")
                .expect("RunFinished record produces metadata");

            let run_uuid = record.run_id.as_ref().unwrap().as_str();
            assert_eq!(metadata.execution_id.to_string(), run_uuid);
            assert_eq!(metadata.end_time, Some(record.at));
            assert_eq!(
                metadata.start_time,
                record.at - chrono::Duration::milliseconds(1_500)
            );
            assert_eq!(metadata.duration_ms, Some(1_500));
            assert_eq!(metadata.model_used, "gpt-4o-mini");
            assert_eq!(metadata.cost_estimate, Some(0.0225));
            assert_eq!(metadata.cost_currency(), Some("USD"));
            assert_eq!(metadata.error_count, 0);
        }

        #[test]
        fn from_run_finished_unpriced_has_no_cost() {
            let record = run_finished_record(
                RunFinishStatus::Completed,
                TokenUsage::new(1_000, 2_000),
                None,
                1_000,
            );

            let metadata = ExecutionMetadata::from_run_finished(&record, "gpt-4o-mini")
                .expect("RunFinished record produces metadata");

            assert_eq!(metadata.cost_estimate, None);
            assert_eq!(metadata.cost_currency(), None);
        }

        #[test]
        fn from_run_finished_ignores_other_events() {
            let record = TraceRecord {
                thread_id: thread_id(),
                run_id: Some(RunId::new_v7()),
                seq: 1,
                at: Utc::now(),
                event: TraceEvent::NodeFinished {
                    superstep: 1,
                    node_id: NodeId::new("n1"),
                    attempt: 1,
                    outcome: NodeOutcomeKind::Succeeded,
                    duration_ms: 10,
                    usage: TokenUsage::default(),
                    cost: None,
                    reasoning_requested: None,
                    reasoning_effective: None,
                    cache_hit: false,
                },
            };

            assert!(ExecutionMetadata::from_run_finished(&record, "gpt-4o-mini").is_none());
        }

        #[test]
        fn from_run_finished_counts_failure() {
            let record =
                run_finished_record(RunFinishStatus::Failed, TokenUsage::default(), None, 500);

            let metadata = ExecutionMetadata::from_run_finished(&record, "gpt-4o-mini")
                .expect("RunFinished record produces metadata");

            assert_eq!(metadata.error_count, 1);
        }
    }
}
