//! Configuration for the notification system.

#[cfg(feature = "notifications")]
use crate::config::env_utils::{EnvLookup, EnvOverridable, read_env_from};
#[cfg(feature = "notifications")]
use crate::infrastructure::adapters::notifications::{EmailAdapterConfig, SystemAdapterConfig};
#[cfg(feature = "notifications")]
use serde::{Deserialize, Serialize};

/// Configuration for notification system
#[cfg(feature = "notifications")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfig {
    /// Enable/disable notification system
    pub enabled: bool,
    /// Email notification configuration
    pub email: Option<EmailAdapterConfig>,
    /// System notification configuration
    pub system: Option<SystemAdapterConfig>,
    /// Global notification settings
    pub max_retries: u32,
    pub retry_delay_seconds: u64,
    pub enable_delivery_tracking: bool,
    /// Rate limiting settings
    pub global_rate_limit_per_minute: Option<u32>,
}

#[cfg(feature = "notifications")]
impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            email: Some(EmailAdapterConfig::default()),
            system: Some(SystemAdapterConfig::default()),
            max_retries: 3,
            retry_delay_seconds: 60,
            enable_delivery_tracking: true,
            global_rate_limit_per_minute: Some(100),
        }
    }
}

#[cfg(feature = "notifications")]
impl EnvOverridable for NotificationConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(b) = read_env_from::<bool>(env, "APP_NOTIFICATIONS_ENABLED") {
            self.enabled = b;
        }
        if let Some(ref mut email_config) = self.email {
            if let Some(v) = env("APP_EMAIL_SMTP_HOST") {
                email_config.smtp_host = v;
            }
            if let Some(p) = read_env_from::<u16>(env, "APP_EMAIL_SMTP_PORT") {
                email_config.smtp_port = p;
            }
            if let Some(v) = env("APP_EMAIL_USERNAME") {
                email_config.username = v;
            }
            if let Some(v) = env("APP_EMAIL_PASSWORD") {
                email_config.password = v;
            }
            if let Some(v) = env("APP_EMAIL_FROM_ADDRESS") {
                email_config.from_address = v;
            }
            if let Some(v) = env("APP_EMAIL_FROM_NAME") {
                email_config.from_name = Some(v);
            }
            if let Some(b) = read_env_from::<bool>(env, "APP_EMAIL_USE_TLS") {
                email_config.use_tls = b;
            }
        }
    }
}

#[cfg(all(test, feature = "notifications"))]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Applies the overlay to `config` through a lookup over `vars` only.
    fn overlay(config: &mut NotificationConfig, vars: &[(&str, &str)]) {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        config.apply_env_overrides_from(&|name: &str| map.get(name).cloned());
    }

    #[test]
    fn default_stays_enabled() {
        assert!(NotificationConfig::default().enabled);
    }

    #[test]
    fn smtp_port_is_applied_from_the_injected_lookup() {
        let mut config = NotificationConfig::default();
        overlay(&mut config, &[("APP_EMAIL_SMTP_PORT", "2525")]);
        assert_eq!(config.email.as_ref().map(|e| e.smtp_port), Some(2525));
    }

    #[test]
    fn every_email_variable_is_applied_from_the_injected_lookup() {
        let mut config = NotificationConfig::default();
        overlay(
            &mut config,
            &[
                ("APP_NOTIFICATIONS_ENABLED", "false"),
                ("APP_EMAIL_SMTP_HOST", "smtp.example.test"),
                ("APP_EMAIL_USERNAME", "mailer"),
                ("APP_EMAIL_PASSWORD", "inert-test-value"),
                ("APP_EMAIL_FROM_ADDRESS", "ops@example.test"),
                ("APP_EMAIL_FROM_NAME", "Ops"),
                ("APP_EMAIL_USE_TLS", "false"),
            ],
        );
        assert!(!config.enabled);
        let email = config.email.expect("default carries an email block");
        assert_eq!(email.smtp_host, "smtp.example.test");
        assert_eq!(email.username, "mailer");
        assert_eq!(email.password, "inert-test-value");
        assert_eq!(email.from_address, "ops@example.test");
        assert_eq!(email.from_name.as_deref(), Some("Ops"));
        assert!(!email.use_tls);
    }

    #[test]
    fn an_empty_lookup_leaves_the_defaults() {
        let mut config = NotificationConfig::default();
        overlay(&mut config, &[]);
        let email = config.email.expect("default carries an email block");
        assert!(config.enabled);
        assert_eq!(email.smtp_port, 587);
        assert_eq!(email.smtp_host, "localhost");
        assert!(email.use_tls);
    }

    #[test]
    fn unparseable_values_are_ignored() {
        let mut config = NotificationConfig::default();
        overlay(
            &mut config,
            &[
                ("APP_NOTIFICATIONS_ENABLED", "maybe"),
                ("APP_EMAIL_SMTP_PORT", "70000"),
                ("APP_EMAIL_USE_TLS", "sometimes"),
            ],
        );
        let email = config.email.expect("default carries an email block");
        assert!(config.enabled);
        assert_eq!(email.smtp_port, 587);
        assert!(email.use_tls);
    }

    /// The password rides the existing redacting `Debug` impl (T-69-24).
    #[test]
    fn password_from_the_lookup_stays_redacted_in_debug() {
        let mut config = NotificationConfig::default();
        overlay(&mut config, &[("APP_EMAIL_PASSWORD", "inert-test-value")]);
        assert!(!format!("{config:?}").contains("inert-test-value"));
    }
}
