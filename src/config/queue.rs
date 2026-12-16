//! Configuration for the Redis queue system.

use crate::config::env_utils::{EnvLookup, EnvOverridable, read_env_from};
use crate::config::redaction::RedactedSecret;
use serde::{Deserialize, Serialize};

/// Configuration for Redis queue
///
/// `Debug` prints `redis_password` as `<redacted>` (DF-07), and `Serialize` omits it (WR-09).
#[derive(Clone, Serialize, Deserialize)]
pub struct QueueConfig {
    pub redis_host: String,
    pub redis_port: u16,
    #[serde(skip_serializing)]
    pub redis_password: Option<String>,
    pub redis_db: u8,
    pub connection_timeout: Option<u64>,
    pub key_prefix: Option<String>,
    pub max_retries: Option<u32>,
    pub enable_priority_queues: Option<bool>,
}

impl std::fmt::Debug for QueueConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QueueConfig")
            .field("redis_host", &self.redis_host)
            .field("redis_port", &self.redis_port)
            .field(
                "redis_password",
                &self.redis_password.as_deref().map(RedactedSecret),
            )
            .field("redis_db", &self.redis_db)
            .field("connection_timeout", &self.connection_timeout)
            .field("key_prefix", &self.key_prefix)
            .field("max_retries", &self.max_retries)
            .field("enable_priority_queues", &self.enable_priority_queues)
            .finish()
    }
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self {
            redis_host: "localhost".to_string(),
            redis_port: 6379,
            redis_password: None,
            redis_db: 0,
            connection_timeout: Some(30),
            key_prefix: Some("paladin:queue".to_string()),
            max_retries: Some(3),
            enable_priority_queues: Some(true),
        }
    }
}

impl EnvOverridable for QueueConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = env("APP_REDIS_HOST") {
            self.redis_host = v;
        }
        if let Some(p) = read_env_from::<u16>(env, "APP_REDIS_PORT") {
            self.redis_port = p;
        }
        if let Some(v) = env("APP_REDIS_PASSWORD") {
            self.redis_password = Some(v);
        }
        if let Some(d) = read_env_from::<u8>(env, "APP_REDIS_DB") {
            self.redis_db = d;
        }
        if let Some(t) = read_env_from::<u64>(env, "APP_REDIS_CONNECTION_TIMEOUT") {
            self.connection_timeout = Some(t);
        }
        if let Some(v) = env("APP_REDIS_KEY_PREFIX") {
            self.key_prefix = Some(v);
        }
        if let Some(r) = read_env_from::<u32>(env, "APP_REDIS_MAX_RETRIES") {
            self.max_retries = Some(r);
        }
        if let Some(b) = read_env_from::<bool>(env, "APP_REDIS_ENABLE_PRIORITY_QUEUES") {
            self.enable_priority_queues = Some(b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Applies the overlay to `config` through a lookup over `vars` only.
    fn overlay(config: &mut QueueConfig, vars: &[(&str, &str)]) {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        config.apply_env_overrides_from(&|name: &str| map.get(name).cloned());
    }

    #[test]
    fn every_queue_variable_is_applied_from_the_injected_lookup() {
        let mut config = QueueConfig::default();
        overlay(
            &mut config,
            &[
                ("APP_REDIS_HOST", "redis.example.test"),
                ("APP_REDIS_PORT", "6380"),
                ("APP_REDIS_PASSWORD", "inert-test-value"),
                ("APP_REDIS_DB", "2"),
                ("APP_REDIS_CONNECTION_TIMEOUT", "45"),
                ("APP_REDIS_KEY_PREFIX", "custom:queue"),
                ("APP_REDIS_MAX_RETRIES", "5"),
                ("APP_REDIS_ENABLE_PRIORITY_QUEUES", "false"),
            ],
        );

        assert_eq!(config.redis_host, "redis.example.test");
        assert_eq!(config.redis_port, 6380);
        assert_eq!(config.redis_password.as_deref(), Some("inert-test-value"));
        assert_eq!(config.redis_db, 2);
        assert_eq!(config.connection_timeout, Some(45));
        assert_eq!(config.key_prefix.as_deref(), Some("custom:queue"));
        assert_eq!(config.max_retries, Some(5));
        assert_eq!(config.enable_priority_queues, Some(false));
    }

    #[test]
    fn an_empty_lookup_leaves_the_defaults() {
        let mut config = QueueConfig::default();
        overlay(&mut config, &[]);

        assert_eq!(config.redis_host, "localhost");
        assert_eq!(config.redis_port, 6379);
        assert_eq!(config.redis_password, None);
        assert_eq!(config.redis_db, 0);
        assert_eq!(config.key_prefix.as_deref(), Some("paladin:queue"));
    }

    #[test]
    fn unparseable_values_are_ignored() {
        let mut config = QueueConfig::default();
        overlay(
            &mut config,
            &[
                ("APP_REDIS_PORT", "70000"),
                ("APP_REDIS_DB", "300"),
                ("APP_REDIS_ENABLE_PRIORITY_QUEUES", "maybe"),
            ],
        );

        assert_eq!(config.redis_port, 6379);
        assert_eq!(config.redis_db, 0);
        assert_eq!(config.enable_priority_queues, Some(true));
    }

    /// A password read from the lookup stays redacted in `Debug` (T-69-24).
    #[test]
    fn password_from_the_lookup_stays_redacted_in_debug() {
        let mut config = QueueConfig::default();
        overlay(&mut config, &[("APP_REDIS_PASSWORD", "inert-test-value")]);

        assert_eq!(config.redis_password.as_deref(), Some("inert-test-value"));
        assert!(!format!("{config:?}").contains("inert-test-value"));
    }

    #[test]
    fn test_queue_config_compatibility() {
        let config = QueueConfig::default();
        assert_eq!(config.redis_host, "localhost");
        assert_eq!(config.redis_port, 6379);
        assert_eq!(config.redis_db, 0);
    }

    #[test]
    fn queue_config_debug_redacts_the_redis_password() {
        let sentinel = "test-key-not-a-secret-df07-redis-password";
        let config = QueueConfig {
            redis_password: Some(sentinel.to_string()),
            ..QueueConfig::default()
        };
        // Non-vacuous: the field really holds the sentinel.
        assert_eq!(config.redis_password.as_deref(), Some(sentinel));
        let text = format!("{config:?}");
        assert!(
            !text.contains(sentinel),
            "QueueConfig Debug leaked the redis password"
        );
        assert!(
            text.contains("redis_password: Some(<redacted>)"),
            "no marker in: {text}"
        );
        assert!(
            text.contains("redis_host: \"localhost\""),
            "host missing: {text}"
        );

        let unset = format!("{:?}", QueueConfig::default());
        assert!(
            unset.contains("redis_password: None"),
            "None not shown: {unset}"
        );
    }

    /// WR-09 (56-REVIEW): serialising a `QueueConfig` must not write the password.
    #[test]
    fn queue_config_serialisation_omits_the_redis_password() {
        let sentinel = "test-key-not-a-secret-df07-redis-password";
        let config = QueueConfig {
            redis_password: Some(sentinel.to_string()),
            ..QueueConfig::default()
        };
        assert_eq!(config.redis_password.as_deref(), Some(sentinel));
        let value = serde_json::to_value(&config).expect("QueueConfig serialises");
        let object = value.as_object().expect("serialises as an object");
        assert!(
            !object.contains_key("redis_password"),
            "QueueConfig serialised `redis_password`"
        );
        assert!(
            !value.to_string().contains(sentinel),
            "QueueConfig serialisation carries the password value"
        );
        // Non-vacuous: the other fields are still written.
        assert_eq!(object["redis_host"], "localhost");
    }
}
