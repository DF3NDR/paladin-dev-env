/*
Trigger Container

A Trigger is a container that represents a request to execute an Action in response to an Event.
Triggers are created by Listener services when they detect Events that match their criteria.

The Trigger acts as a bridge between Events and Actions, containing:
- The Event that caused the trigger
- The Action to be executed
- Trigger-specific configuration and metadata
- Condition matching and filtering logic

This container is the base for more complex Trigger types that can be built in the
Application Layer for specific use cases.
*/

use crate::base::component::action::{Action, ActionStatus};
use crate::base::component::event::Event;
use crate::base::entity::message::MessagePriority;
use chrono::{DateTime, Datelike, Timelike, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Trigger execution status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TriggerStatus {
    /// Trigger has been created and is ready to be processed
    #[default]
    Pending,
    /// Trigger is being processed
    Processing,
    /// Trigger has been successfully processed (action executed)
    Completed,
    /// Trigger processing failed
    Failed,
    /// Trigger was cancelled
    Cancelled,
    /// Trigger was skipped due to conditions not being met
    Skipped,
    /// Trigger expired before processing
    Expired,
}

/// Why a [`TriggerCondition`] cannot be evaluated.
///
/// Payload conditions and cooldowns are declared on [`TriggerCondition`] but not implemented.
/// A trigger carrying either is refused rather than silently matching every event: a condition
/// that is not evaluated would otherwise behave as "always true". The messages name the feature
/// only; they never echo a JSONPath expression or a payload value.
///
/// # Examples
///
/// ```
/// use paladin_core::platform::container::trigger::TriggerConditionError;
///
/// let message = TriggerConditionError::CooldownUnsupported.to_string();
/// assert!(message.contains("not implemented"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TriggerConditionError {
    /// `payload_conditions` is non-empty; JSONPath payload matching is not implemented.
    #[error(
        "payload conditions are not implemented: a trigger carrying them is refused rather than \
         matching every event"
    )]
    PayloadConditionsUnsupported,
    /// `time_conditions.cooldown_seconds` is set; cooldown tracking is not implemented.
    #[error(
        "time_conditions.cooldown_seconds is not implemented: no last-execution tracking exists"
    )]
    CooldownUnsupported,
}

/// Trigger condition for determining when to fire
///
/// Payload conditions and cooldowns are not implemented. Call [`TriggerCondition::validate`] to
/// learn whether a condition can be evaluated; a [`Trigger`] whose condition fails validation
/// never matches an event and never starts processing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerCondition {
    /// Event type pattern to match (supports wildcards)
    pub event_type_pattern: String,
    /// Source pattern to match
    pub source_pattern: Option<String>,
    /// Payload conditions (JSONPath expressions). Not implemented: must be empty, see
    /// [`TriggerCondition::validate`].
    pub payload_conditions: Vec<String>,
    /// Minimum priority level to trigger
    pub min_priority: Option<MessagePriority>,
    /// Time-based conditions
    pub time_conditions: Option<TimeCondition>,
}

impl TriggerCondition {
    /// Check that every part of this condition can actually be evaluated.
    ///
    /// Payload conditions (JSONPath) and cooldowns are not implemented, so a condition that sets
    /// either is refused. The payload check runs first: a condition carrying both reports
    /// [`TriggerConditionError::PayloadConditionsUnsupported`]. Any `Some` cooldown is refused,
    /// `Some(0)` included; `None` and an empty `payload_conditions` are accepted.
    ///
    /// # Errors
    ///
    /// Returns [`TriggerConditionError::PayloadConditionsUnsupported`] when `payload_conditions`
    /// is non-empty, or [`TriggerConditionError::CooldownUnsupported`] when
    /// `time_conditions.cooldown_seconds` is set.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_core::platform::container::trigger::{
    ///     TimeCondition, TriggerCondition, TriggerConditionError,
    /// };
    ///
    /// let condition = TriggerCondition {
    ///     event_type_pattern: "*".to_string(),
    ///     source_pattern: None,
    ///     payload_conditions: vec![],
    ///     min_priority: None,
    ///     time_conditions: Some(TimeCondition {
    ///         active_hours: None,
    ///         active_days: None,
    ///         cooldown_seconds: Some(300),
    ///     }),
    /// };
    /// assert_eq!(
    ///     condition.validate(),
    ///     Err(TriggerConditionError::CooldownUnsupported)
    /// );
    /// ```
    pub fn validate(&self) -> Result<(), TriggerConditionError> {
        if !self.payload_conditions.is_empty() {
            return Err(TriggerConditionError::PayloadConditionsUnsupported);
        }
        if self
            .time_conditions
            .as_ref()
            .is_some_and(|time| time.cooldown_seconds.is_some())
        {
            return Err(TriggerConditionError::CooldownUnsupported);
        }
        Ok(())
    }
}

/// Time-based trigger conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeCondition {
    /// Only trigger during these hours (24-hour format)
    pub active_hours: Option<(u8, u8)>,
    /// Days of week to be active (0 = Sunday)
    pub active_days: Option<Vec<u8>>,
    /// Cooldown period in seconds between triggers. Not implemented: must be `None`, see
    /// [`TriggerCondition::validate`].
    pub cooldown_seconds: Option<u64>,
}

/// Trigger configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerConfig {
    /// Maximum number of retries if action fails
    pub max_retries: u32,
    /// Timeout for action execution in seconds
    pub timeout_seconds: u64,
    /// Whether to preserve the trigger after completion
    pub preserve_after_completion: bool,
    /// Time-to-live for the trigger in seconds
    pub ttl_seconds: u64,
    /// Priority for trigger processing
    pub processing_priority: MessagePriority,
}

impl Default for TriggerConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            timeout_seconds: 300, // 5 minutes
            preserve_after_completion: true,
            ttl_seconds: 3600, // 1 hour
            processing_priority: MessagePriority::Normal,
        }
    }
}

/// Main Trigger container
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trigger {
    /// Unique identifier for the trigger
    pub id: Uuid,
    /// Human-readable name
    pub name: String,
    /// Description of what this trigger does
    pub description: String,
    /// Source listener service that created this trigger
    pub source: String,
    /// Target service that will process the trigger
    pub target: String,
    /// The event that caused this trigger
    pub triggering_event: Event,
    /// The action to be executed
    pub action: Action,
    /// Trigger condition that was matched
    pub condition: TriggerCondition,
    /// Configuration for trigger processing
    pub config: TriggerConfig,
    /// Current processing status
    pub status: TriggerStatus,
    /// When the trigger was created
    pub created_at: DateTime<Utc>,
    /// When the trigger was last updated
    pub updated_at: DateTime<Utc>,
    /// When the trigger was processed
    pub processed_at: Option<DateTime<Utc>>,
    /// Number of processing attempts
    pub attempt_count: u32,
    /// Processing worker identifier
    pub worker_id: Option<String>,
    /// Additional trigger-specific metadata
    pub metadata: HashMap<String, serde_json::Value>,
    /// Correlation chain for tracking related triggers
    pub correlation_chain: Vec<Uuid>,
}

impl Trigger {
    /// Create a new trigger
    pub fn new(
        name: String,
        description: String,
        source: String,
        target: String,
        triggering_event: Event,
        action: Action,
        condition: TriggerCondition,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            description,
            source,
            target,
            triggering_event,
            action,
            condition,
            config: TriggerConfig::default(),
            status: TriggerStatus::Pending,
            created_at: now,
            updated_at: now,
            processed_at: None,
            attempt_count: 0,
            worker_id: None,
            metadata: HashMap::new(),
            correlation_chain: Vec::new(),
        }
    }

    /// Create a trigger with custom configuration
    #[allow(clippy::too_many_arguments)]
    pub fn with_config(
        name: String,
        description: String,
        source: String,
        target: String,
        triggering_event: Event,
        action: Action,
        condition: TriggerCondition,
        config: TriggerConfig,
    ) -> Self {
        let mut trigger = Self::new(
            name,
            description,
            source,
            target,
            triggering_event,
            action,
            condition,
        );
        trigger.config = config;
        trigger
    }

    /// Check if the trigger matches the given event.
    ///
    /// Fails closed: a trigger whose condition fails [`TriggerCondition::validate`] (a payload
    /// condition or a cooldown, neither of which is implemented) matches no event, however it was
    /// built (constructor, struct literal, `serde` or later mutation).
    pub fn matches_event(&self, event: &Event) -> bool {
        // An unevaluated condition must never act as "always true".
        if self.condition.validate().is_err() {
            return false;
        }

        // Check event type pattern
        if !self.matches_pattern(&self.condition.event_type_pattern, &event.event_type) {
            return false;
        }

        // Check source pattern
        if let Some(source_pattern) = &self.condition.source_pattern
            && !self.matches_pattern(source_pattern, &event.source)
        {
            return false;
        }

        // Check time conditions
        if let Some(time_cond) = &self.condition.time_conditions
            && !self.matches_time_condition(time_cond)
        {
            return false;
        }

        true
    }

    /// Check if a string matches a pattern (supports simple wildcards)
    fn matches_pattern(&self, pattern: &str, value: &str) -> bool {
        if pattern == "*" {
            return true;
        }

        if pattern.contains('*') {
            // Simple wildcard matching
            let parts: Vec<&str> = pattern.split('*').collect();
            if parts.len() == 2 {
                let prefix = parts[0];
                let suffix = parts[1];
                return value.starts_with(prefix) && value.ends_with(suffix);
            }
        }

        pattern == value
    }

    /// Check if current time matches time conditions
    fn matches_time_condition(&self, time_cond: &TimeCondition) -> bool {
        let now = Utc::now();

        // Check active hours
        if let Some((start_hour, end_hour)) = time_cond.active_hours {
            let current_hour = now.hour() as u8;
            if current_hour < start_hour || current_hour > end_hour {
                return false;
            }
        }

        // Check active days
        if let Some(active_days) = &time_cond.active_days {
            let current_day = now.weekday().num_days_from_sunday() as u8;
            if !active_days.contains(&current_day) {
                return false;
            }
        }

        true
    }

    /// Check if the trigger can be processed
    pub fn can_process(&self) -> bool {
        match self.status {
            TriggerStatus::Pending => !self.is_expired(),
            _ => false,
        }
    }

    /// Check if the trigger has expired
    pub fn is_expired(&self) -> bool {
        let age_seconds = Utc::now().timestamp() - self.created_at.timestamp();
        age_seconds > self.config.ttl_seconds as i64
    }

    /// Check if retry attempts are exhausted
    pub fn is_retry_exhausted(&self) -> bool {
        self.attempt_count > self.config.max_retries
    }

    /// Start processing the trigger.
    ///
    /// # Errors
    ///
    /// Returns `Err` with the text of the [`TriggerConditionError`] when the condition fails
    /// [`TriggerCondition::validate`] (a payload condition or a cooldown, neither implemented);
    /// the trigger's state is left untouched. Also returns `Err` when the trigger cannot be
    /// processed in its current status or has expired.
    pub fn start_processing(&mut self, worker_id: String) -> Result<(), String> {
        if let Err(e) = self.condition.validate() {
            return Err(e.to_string());
        }

        if !self.can_process() {
            return Err(format!(
                "Trigger cannot be processed, current status: {:?}",
                self.status
            ));
        }

        if self.is_expired() {
            self.status = TriggerStatus::Expired;
            return Err("Trigger has expired".to_string());
        }

        self.status = TriggerStatus::Processing;
        self.worker_id = Some(worker_id);
        self.attempt_count += 1;
        self.updated_at = Utc::now();

        // Start the underlying action
        self.action.start_execution();

        Ok(())
    }

    /// Complete processing successfully
    pub fn complete_processing(&mut self, result_data: Option<serde_json::Value>) {
        self.status = TriggerStatus::Completed;
        self.processed_at = Some(Utc::now());
        self.updated_at = Utc::now();
        self.worker_id = None;

        // Complete the underlying action
        let action_result = crate::base::component::action::ActionResult {
            success: true,
            duration_ms: self.processing_duration_ms(),
            data: result_data,
            error: None,
            metadata: self.metadata.clone(),
        };

        self.action.complete_execution(action_result);
    }

    /// Fail processing with an error
    pub fn fail_processing(&mut self, error: String) -> bool {
        let duration_ms = self.processing_duration_ms();
        let can_retry =
            self.action.fail_execution(error.clone(), duration_ms) && !self.is_retry_exhausted();

        if can_retry {
            self.status = TriggerStatus::Pending; // Reset to pending for retry
        } else {
            self.status = TriggerStatus::Failed;
            self.processed_at = Some(Utc::now());
        }

        self.updated_at = Utc::now();
        self.worker_id = None;

        can_retry
    }

    /// Cancel the trigger
    pub fn cancel(&mut self) {
        self.status = TriggerStatus::Cancelled;
        self.updated_at = Utc::now();
        self.worker_id = None;
        self.action.cancel();
    }

    /// Skip the trigger (conditions not met after initial match)
    pub fn skip(&mut self, reason: String) {
        self.status = TriggerStatus::Skipped;
        self.updated_at = Utc::now();
        self.add_metadata("skip_reason".to_string(), serde_json::Value::String(reason));
    }

    /// Get processing duration in milliseconds
    fn processing_duration_ms(&self) -> u64 {
        if let Some(processed_at) = self.processed_at {
            let duration = processed_at.timestamp_millis() - self.created_at.timestamp_millis();
            duration.max(0) as u64
        } else {
            0
        }
    }

    /// Add metadata
    pub fn add_metadata(&mut self, key: String, value: serde_json::Value) {
        self.metadata.insert(key, value);
        self.updated_at = Utc::now();
    }

    /// Get metadata
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }

    /// Add to correlation chain
    pub fn add_correlation(&mut self, correlation_id: Uuid) {
        if !self.correlation_chain.contains(&correlation_id) {
            self.correlation_chain.push(correlation_id);
            self.updated_at = Utc::now();
        }
    }

    /// Create a summary for monitoring
    pub fn summary(&self) -> TriggerSummary {
        TriggerSummary {
            id: self.id,
            name: self.name.clone(),
            source: self.source.clone(),
            target: self.target.clone(),
            status: self.status.clone(),
            event_type: self.triggering_event.event_type.clone(),
            event_source: self.triggering_event.source.clone(),
            action_name: self.action.name.clone(),
            action_status: self.action.status.clone(),
            attempt_count: self.attempt_count,
            age_seconds: Utc::now().timestamp() - self.created_at.timestamp(),
            processing_duration_ms: if self.status == TriggerStatus::Processing {
                Some(self.processing_duration_ms())
            } else {
                None
            },
        }
    }
}

/// Configuration for an event listener.
///
/// Plain config struct with `Default` impl and no port references.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListenerConfig {
    /// Whether the listener is active
    pub enabled: bool,
    /// Maximum number of triggers to create per time window
    pub max_triggers_per_window: usize,
    /// Time window duration in seconds
    pub time_window_seconds: u64,
    /// Default trigger configuration
    pub default_trigger_config: TriggerConfig,
    /// Batch processing settings
    pub batch_size: usize,
    /// Processing timeout in seconds
    pub processing_timeout_seconds: u64,
}

impl Default for ListenerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_triggers_per_window: 1000,
            time_window_seconds: 60,
            default_trigger_config: TriggerConfig::default(),
            batch_size: 10,
            processing_timeout_seconds: 30,
        }
    }
}

/// Runtime statistics for an event listener.
///
/// Plain data type with `Serialize`/`Deserialize` — suitable for core container layer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListenerStats {
    /// Listener name
    pub name: String,
    /// Whether the listener is currently enabled
    pub enabled: bool,
    /// Total events processed
    pub events_processed: u64,
    /// Total triggers created
    pub triggers_created: u64,
    /// Triggers successfully completed
    pub triggers_completed: u64,
    /// Triggers that failed
    pub triggers_failed: u64,
    /// Average event-to-trigger processing time
    pub average_processing_time_ms: Option<u64>,
    /// Timestamp of the last processed event
    pub last_event_processed: Option<DateTime<Utc>>,
    /// Timestamp of the last created trigger
    pub last_trigger_created: Option<DateTime<Utc>>,
}

/// Summary information for trigger monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerSummary {
    pub id: Uuid,
    pub name: String,
    pub source: String,
    pub target: String,
    pub status: TriggerStatus,
    pub event_type: String,
    pub event_source: String,
    pub action_name: String,
    pub action_status: ActionStatus,
    pub attempt_count: u32,
    pub age_seconds: i64,
    pub processing_duration_ms: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_trigger_creation() {
        let event = Event::new(
            "test_event".to_string(),
            json!({"test": "data"}),
            "test_source".to_string(),
        );

        let action = Action::new(
            "Test Action".to_string(),
            "Test action".to_string(),
            "test_source".to_string(),
            "test_service".to_string(),
        );

        let condition = TriggerCondition {
            event_type_pattern: "test_*".to_string(),
            source_pattern: None,
            payload_conditions: vec![],
            min_priority: None,
            time_conditions: None,
        };

        let trigger = Trigger::new(
            "Test Trigger".to_string(),
            "Test trigger".to_string(),
            "listener_service".to_string(),
            "action_service".to_string(),
            event,
            action,
            condition,
        );

        assert_eq!(trigger.name, "Test Trigger");
        assert_eq!(trigger.status, TriggerStatus::Pending);
        assert!(trigger.can_process());
    }

    #[test]
    fn test_trigger_event_matching() {
        let event = Event::new(
            "user_created".to_string(),
            json!({"user_id": "123"}),
            "user_service".to_string(),
        );

        let action = Action::default();

        let condition = TriggerCondition {
            event_type_pattern: "user_*".to_string(),
            source_pattern: Some("user_service".to_string()),
            payload_conditions: vec![],
            min_priority: None,
            time_conditions: None,
        };

        let trigger = Trigger::new(
            "User Event Trigger".to_string(),
            "Triggers on user events".to_string(),
            "listener".to_string(),
            "processor".to_string(),
            event.clone(),
            action,
            condition,
        );

        // Should match the same event
        assert!(trigger.matches_event(&event));

        // Should not match different event type
        let different_event = Event::new(
            "order_created".to_string(),
            json!({}),
            "user_service".to_string(),
        );
        assert!(!trigger.matches_event(&different_event));
    }

    #[test]
    fn test_trigger_processing_lifecycle() {
        let event = Event::default();
        let action = Action::default();
        let condition = TriggerCondition {
            event_type_pattern: "*".to_string(),
            source_pattern: None,
            payload_conditions: vec![],
            min_priority: None,
            time_conditions: None,
        };

        let mut trigger = Trigger::new(
            "Test".to_string(),
            "Test".to_string(),
            "listener".to_string(),
            "processor".to_string(),
            event,
            action,
            condition,
        );

        // Start processing
        assert!(trigger.start_processing("worker-1".to_string()).is_ok());
        assert_eq!(trigger.status, TriggerStatus::Processing);
        assert_eq!(trigger.attempt_count, 1);

        // Complete processing
        trigger.complete_processing(Some(json!({"result": "success"})));
        assert_eq!(trigger.status, TriggerStatus::Completed);
        assert!(trigger.processed_at.is_some());
    }

    #[test]
    fn test_trigger_pattern_matching() {
        let event = Event::default();
        let action = Action::default();
        let condition = TriggerCondition {
            event_type_pattern: "*".to_string(),
            source_pattern: None,
            payload_conditions: vec![],
            min_priority: None,
            time_conditions: None,
        };

        let trigger = Trigger::new(
            "Test".to_string(),
            "Test".to_string(),
            "listener".to_string(),
            "processor".to_string(),
            event,
            action,
            condition,
        );

        // Test wildcard matching
        assert!(trigger.matches_pattern("*", "anything"));
        assert!(trigger.matches_pattern("user_*", "user_created"));
        assert!(trigger.matches_pattern("*_event", "test_event"));
        assert!(!trigger.matches_pattern("user_*", "order_created"));

        // Test exact matching
        assert!(trigger.matches_pattern("exact_match", "exact_match"));
        assert!(!trigger.matches_pattern("exact_match", "different"));
    }

    fn base_condition() -> TriggerCondition {
        TriggerCondition {
            event_type_pattern: "user_*".to_string(),
            source_pattern: None,
            payload_conditions: vec![],
            min_priority: None,
            time_conditions: None,
        }
    }

    fn time_condition(cooldown_seconds: Option<u64>) -> TimeCondition {
        TimeCondition {
            active_hours: None,
            active_days: None,
            cooldown_seconds,
        }
    }

    /// Build a trigger by struct literal (bypassing `Trigger::new`) so the
    /// fail-closed behaviour is shown not to depend on the constructor.
    fn literal_trigger(condition: TriggerCondition) -> Trigger {
        let now = Utc::now();
        Trigger {
            id: Uuid::new_v4(),
            name: "literal".to_string(),
            description: "literal".to_string(),
            source: "listener".to_string(),
            target: "processor".to_string(),
            triggering_event: Event::default(),
            action: Action::default(),
            condition,
            config: TriggerConfig::default(),
            status: TriggerStatus::Pending,
            created_at: now,
            updated_at: now,
            processed_at: None,
            attempt_count: 0,
            worker_id: None,
            metadata: HashMap::new(),
            correlation_chain: Vec::new(),
        }
    }

    fn user_event() -> Event {
        Event::new(
            "user_created".to_string(),
            json!({"user_id": "123"}),
            "user_service".to_string(),
        )
    }

    #[test]
    fn validate_ok_for_empty_payload_and_no_time_conditions() {
        assert_eq!(base_condition().validate(), Ok(()));
    }

    #[test]
    fn validate_ok_for_time_condition_without_cooldown() {
        let mut condition = base_condition();
        condition.time_conditions = Some(time_condition(None));
        assert_eq!(condition.validate(), Ok(()));
    }

    #[test]
    fn validate_refuses_payload_condition() {
        let mut condition = base_condition();
        condition.payload_conditions = vec!["$.user.id".to_string()];
        assert_eq!(
            condition.validate(),
            Err(TriggerConditionError::PayloadConditionsUnsupported)
        );
    }

    #[test]
    fn validate_refuses_cooldown() {
        let mut condition = base_condition();
        condition.time_conditions = Some(time_condition(Some(300)));
        assert_eq!(
            condition.validate(),
            Err(TriggerConditionError::CooldownUnsupported)
        );
    }

    #[test]
    fn validate_refuses_zero_cooldown() {
        let mut condition = base_condition();
        condition.time_conditions = Some(time_condition(Some(0)));
        assert_eq!(
            condition.validate(),
            Err(TriggerConditionError::CooldownUnsupported)
        );
    }

    #[test]
    fn validate_payload_wins_when_both_are_set() {
        let mut condition = base_condition();
        condition.payload_conditions = vec!["$.a".to_string()];
        condition.time_conditions = Some(time_condition(Some(60)));
        assert_eq!(
            condition.validate(),
            Err(TriggerConditionError::PayloadConditionsUnsupported)
        );
    }

    #[test]
    fn error_messages_say_not_implemented_and_echo_nothing() {
        let secret_path = "$.secret.token_value_9f3";
        let mut condition = base_condition();
        condition.payload_conditions = vec![secret_path.to_string()];
        let payload_msg = condition.validate().unwrap_err().to_string();
        assert!(payload_msg.contains("not implemented"), "{payload_msg}");
        assert!(!payload_msg.contains(secret_path), "{payload_msg}");

        let cooldown_msg = TriggerConditionError::CooldownUnsupported.to_string();
        assert!(cooldown_msg.contains("not implemented"), "{cooldown_msg}");
    }

    #[test]
    fn literal_trigger_with_payload_condition_never_matches() {
        let mut condition = base_condition();
        condition.payload_conditions = vec!["$.user_id".to_string()];
        let trigger = literal_trigger(condition);
        // The event type and source patterns match; only the condition guard stops it.
        assert!(!trigger.matches_event(&user_event()));
    }

    #[test]
    fn literal_trigger_with_cooldown_never_matches() {
        let mut condition = base_condition();
        condition.time_conditions = Some(time_condition(Some(300)));
        let trigger = literal_trigger(condition);
        assert!(!trigger.matches_event(&user_event()));
    }

    #[test]
    fn literal_trigger_with_unevaluated_condition_refuses_to_start() {
        let mut condition = base_condition();
        condition.payload_conditions = vec!["$.user_id".to_string()];
        let mut trigger = literal_trigger(condition);
        let err = trigger
            .start_processing("worker-1".to_string())
            .unwrap_err();
        assert!(err.contains("not implemented"), "{err}");
        // State is untouched by the refusal.
        assert_eq!(trigger.status, TriggerStatus::Pending);
        assert_eq!(trigger.attempt_count, 0);
        assert!(trigger.worker_id.is_none());
    }

    #[test]
    fn deserialised_trigger_with_cooldown_never_matches_or_starts() {
        let mut condition = base_condition();
        condition.time_conditions = Some(time_condition(Some(60)));
        let original = literal_trigger(condition);
        let wire = serde_json::to_string(&original).unwrap();
        // The cooldown arrives as plain data in the serialised form.
        assert!(wire.contains("\"cooldown_seconds\":60"), "{wire}");

        let mut restored: Trigger = serde_json::from_str(&wire).unwrap();
        assert!(!restored.matches_event(&user_event()));
        let err = restored
            .start_processing("worker-1".to_string())
            .unwrap_err();
        assert!(err.contains("not implemented"), "{err}");
    }

    #[test]
    fn post_build_mutation_is_caught() {
        let mut trigger = Trigger::new(
            "t".to_string(),
            "t".to_string(),
            "listener".to_string(),
            "processor".to_string(),
            user_event(),
            Action::default(),
            base_condition(),
        );
        assert!(trigger.matches_event(&user_event()));
        trigger.condition.payload_conditions.push("$.x".to_string());
        assert!(!trigger.matches_event(&user_event()));
        assert!(trigger.start_processing("w".to_string()).is_err());
    }

    #[test]
    fn valid_trigger_behaviour_is_unchanged() {
        let mut condition = base_condition();
        condition.time_conditions = Some(time_condition(None));
        let mut trigger = literal_trigger(condition);
        assert!(trigger.matches_event(&user_event()));
        assert!(trigger.start_processing("w".to_string()).is_ok());
        assert_eq!(trigger.status, TriggerStatus::Processing);
    }

    #[test]
    fn test_listener_config_default() {
        let config = ListenerConfig::default();
        assert!(config.enabled);
        assert_eq!(config.max_triggers_per_window, 1000);
        assert_eq!(config.time_window_seconds, 60);
        assert_eq!(config.batch_size, 10);
        assert_eq!(config.processing_timeout_seconds, 30);
    }

    #[test]
    fn test_listener_config_serde_round_trip() {
        let config = ListenerConfig::default();
        let json = serde_json::to_string(&config).unwrap();
        let restored: ListenerConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.enabled, config.enabled);
        assert_eq!(
            restored.max_triggers_per_window,
            config.max_triggers_per_window
        );
        assert_eq!(restored.batch_size, config.batch_size);
    }

    #[test]
    fn test_listener_stats_serde_round_trip() {
        let stats = ListenerStats {
            name: "test-listener".to_string(),
            enabled: true,
            events_processed: 42,
            triggers_created: 10,
            triggers_completed: 8,
            triggers_failed: 2,
            average_processing_time_ms: Some(150),
            last_event_processed: None,
            last_trigger_created: None,
        };
        let json = serde_json::to_string(&stats).unwrap();
        let restored: ListenerStats = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.name, stats.name);
        assert_eq!(restored.events_processed, stats.events_processed);
        assert_eq!(restored.triggers_completed, stats.triggers_completed);
    }
}
