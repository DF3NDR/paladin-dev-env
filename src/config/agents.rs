//! Configuration for agents served by the HTTP service host (Milestone 12, Epic 2).
//!
//! The top-level `agents:` key in `config.yml` is a list of [`AgentDefinition`]s. The
//! `paladin-server` binary turns each definition into a resident agent in the
//! `paladin_web::AgentRegistry` (see the facade `infrastructure::web` builder).
//!
//! Secrets (API keys) are **never** read from these definitions — they come from the
//! `llm:` provider configuration and the corresponding environment variables.

use std::collections::{HashMap, HashSet};

use paladin_core::platform::container::principal::{
    RESERVED_KEY_NAME_LITERALS, RESERVED_PRINCIPAL_LITERALS, TenantId,
};
use paladin_core::platform::container::reasoning::{ReasoningEffort, ReasoningFallback};
use paladin_core::platform::container::user::UserRole;
use serde::{Deserialize, Serialize};

use crate::config::redaction::RedactedSecret;

/// Server-wide execution timeout configuration for the HTTP service host.
///
/// Maps onto `paladin_web::TimeoutPolicy`. Absent fields fall back to the defaults
/// (300s default, 600s max).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTimeoutsConfig {
    /// Default execution timeout (seconds) when neither request nor agent specifies one.
    #[serde(default = "default_timeout_seconds")]
    pub default_seconds: u64,
    /// Maximum execution timeout (seconds); per-request/agent values are clamped to it.
    #[serde(default = "default_max_timeout_seconds")]
    pub max_seconds: u64,
}

fn default_timeout_seconds() -> u64 {
    300
}

fn default_max_timeout_seconds() -> u64 {
    600
}

impl Default for AgentTimeoutsConfig {
    fn default() -> Self {
        Self {
            default_seconds: default_timeout_seconds(),
            max_seconds: default_max_timeout_seconds(),
        }
    }
}

/// Per-client rate-limit settings for the HTTP service host (off by default).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    /// Whether the rate limiter is enabled.
    #[serde(default)]
    pub enabled: bool,
    /// Sustained requests per second allowed per client IP.
    #[serde(default = "default_rate_per_second")]
    pub per_second: u64,
    /// Burst capacity per client IP.
    #[serde(default = "default_rate_burst")]
    pub burst: u32,
}

fn default_rate_per_second() -> u64 {
    10
}

fn default_rate_burst() -> u32 {
    20
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            per_second: default_rate_per_second(),
            burst: default_rate_burst(),
        }
    }
}

/// One static API key mapped to a principal (`name` + `role` + `tenant`).
///
/// The `key` is the literal secret. The server does not expand `${VAR}` here and refuses a
/// value containing `${` at boot (FIRST-01); keep a config that holds it out of version
/// control (a Kubernetes Secret or a mounted file). Every field is checked fail-closed at
/// boot by [`AuthConfig::validate`]; nothing is trimmed, defaulted or clamped.
///
/// `Debug` prints the key as `<redacted>` (DF-07), so no log line, panic message or test failure
/// that formats this type, or a type holding it, carries the secret. `Serialize` omits the key
/// as well (WR-09), so no dump of a loaded config does either.
#[derive(Clone, Serialize, Deserialize)]
pub struct ApiKeyConfig {
    /// The secret key value presented in the `X-API-Key` header. Must be non-empty, must
    /// not contain `${` (an unexpanded placeholder; the server expands nothing here) and
    /// must be unique across `api_keys` -- a shared secret would make the key lookup
    /// resolve an arbitrary principal, and so an arbitrary tenant. Never serialised (WR-09),
    /// but still required on load.
    #[serde(skip_serializing)]
    pub key: String,
    /// The API key id: the principal id, and the `api_key_id` recorded on every run and
    /// ledger row this key submits (Phase 40, D-06). Appears in logs. Must be unique across
    /// `api_keys` and follow the same identifier rules as a tenant id: non-empty, no
    /// whitespace, printable ASCII, at most 128 bytes.
    pub name: String,
    /// The role granted to requests authenticated with this key.
    pub role: UserRole,
    /// The tenant this key's principal belongs to (required; an empty value fails boot,
    /// D-05). A plain identifier: non-empty, no whitespace, printable ASCII, at most 128
    /// bytes.
    #[serde(default)]
    pub tenant: String,
}

impl std::fmt::Debug for ApiKeyConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApiKeyConfig")
            .field("key", &RedactedSecret(&self.key))
            .field("name", &self.name)
            .field("role", &self.role)
            .field("tenant", &self.tenant)
            .finish()
    }
}

/// Opaque server-issued bearer-token settings for the agent API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BearerTokenAuthConfig {
    /// Whether to accept `Authorization: Bearer` tokens via the wired `AuthPort`.
    #[serde(default)]
    pub enabled: bool,
    /// The tenant every verified bearer principal carries (D-03). Required when `enabled`
    /// is `true`; a missing or empty value fails boot.
    #[serde(default)]
    pub tenant: Option<String>,
}

/// Authentication configuration for the agent API (maps onto `paladin_web::AgentAuthConfig`).
///
/// `enabled` defaults to **true** (secure by default); the server fails closed when auth is
/// enabled but no credential source (API keys or bearer token) is configured.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    /// Whether authentication is enforced on the agent routes.
    #[serde(default = "default_auth_enabled")]
    pub enabled: bool,
    /// Static API keys accepted via the `X-API-Key` header.
    #[serde(default)]
    pub api_keys: Vec<ApiKeyConfig>,
    /// Opaque server-issued bearer-token settings.
    #[serde(default)]
    pub bearer_token: BearerTokenAuthConfig,
}

fn default_auth_enabled() -> bool {
    true
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            enabled: default_auth_enabled(),
            api_keys: Vec::new(),
            bearer_token: BearerTokenAuthConfig::default(),
        }
    }
}

impl AuthConfig {
    /// Validate the key-to-tenant mapping fail-closed (Phase 40, TENANT-01; D-03/D-05/D-06).
    ///
    /// Never clamps, trims or rewrites a value: the first offending entry, in declaration
    /// order, is reported and the config is rejected as written. Every message names the
    /// entry -- `http.auth.api_keys[<name>]` once the name is known to be usable,
    /// `http.auth.api_keys[#<index>]` (0-based list position) before that, or
    /// `http.auth.bearer_token` -- and never a key value.
    ///
    /// Per `api_keys` entry, in order: `key` must be non-empty; `name` must be a valid
    /// identifier (the rules of [`TenantId`]); `key` must not contain `${` (an unexpanded
    /// placeholder; the server does not expand environment variables in
    /// `http.auth.api_keys`); `tenant` must be present and a valid
    /// [`TenantId`] (there is no implicit default tenant); `name` must not repeat an earlier
    /// entry's; `key` must not repeat an earlier entry's value. Then, only when
    /// `bearer_token.enabled` is `true`, `bearer_token.tenant` must be present and valid.
    ///
    /// Reserved literals (TENANT-09, Phase 53 D-13) are refused, exactly and case-sensitively:
    /// `open-access` and `unattributed` as an API key `name`, an API key `tenant` or the bearer
    /// `tenant`, and `anonymous` as an API key `name`
    /// ([`RESERVED_PRINCIPAL_LITERALS`], [`RESERVED_KEY_NAME_LITERALS`]).
    ///
    /// The API keys are validated even when `enabled` is `false`: a disabled section's keys
    /// take effect the moment auth is re-enabled, so a malformed mapping is never accepted.
    ///
    /// # Errors
    ///
    /// Returns the operator-facing message for the first failing entry.
    ///
    /// # Example
    ///
    /// ```
    /// use paladin::config::agents::AuthConfig;
    ///
    /// let mut config = AuthConfig::default();
    /// assert!(config.validate().is_ok());
    ///
    /// config.bearer_token.enabled = true; // ... with no `bearer_token.tenant`
    /// assert!(config.validate().is_err());
    /// ```
    pub fn validate(&self) -> Result<(), String> {
        let mut seen_names: HashSet<&str> = HashSet::with_capacity(self.api_keys.len());
        // key value -> name of the first entry that configured it (boot-time config, not a
        // request path: a plain `==` comparison is the right tool here, not `ct_eq`).
        let mut seen_keys: HashMap<&str, &str> = HashMap::with_capacity(self.api_keys.len());

        for (index, entry) in self.api_keys.iter().enumerate() {
            if entry.key.is_empty() {
                return Err(format!(
                    "http.auth.api_keys[#{index}]: 'key' must not be empty"
                ));
            }
            TenantId::new(entry.name.as_str()).map_err(|e| {
                format!("http.auth.api_keys[#{index}]: 'name' is not a valid API key id: {e}")
            })?;
            let name = entry.name.as_str();
            // TENANT-09, D-13: exact, case-sensitive; the key value is never interpolated.
            if RESERVED_PRINCIPAL_LITERALS.contains(&name)
                || RESERVED_KEY_NAME_LITERALS.contains(&name)
            {
                return Err(format!(
                    "http.auth.api_keys[#{index}]: 'name' is the reserved literal '{name}' -- \
                     open-access, unattributed and anonymous name the open-access and \
                     unattributed principals and cannot be configured"
                ));
            }
            // FIRST-01, D-01/D-02: any '${' marks an unexpanded placeholder -- the server
            // expands nothing in http.auth.api_keys. The message names the entry and never
            // the value or the variable.
            if entry.key.contains("${") {
                return Err(format!(
                    "http.auth.api_keys[{name}]: 'key' is an unexpanded '${{…}}' placeholder -- \
                     the server does not expand environment variables in http.auth.api_keys; \
                     set the literal key value"
                ));
            }

            if entry.tenant.is_empty() {
                return Err(format!(
                    "http.auth.api_keys[{name}]: 'tenant' is required — every API key must map \
                     to a tenant (Phase 40, TENANT-01)"
                ));
            }
            TenantId::new(entry.tenant.as_str()).map_err(|e| {
                format!("http.auth.api_keys[{name}]: 'tenant' is not a valid tenant id: {e}")
            })?;
            if RESERVED_PRINCIPAL_LITERALS.contains(&entry.tenant.as_str()) {
                return Err(format!(
                    "http.auth.api_keys[{name}]: 'tenant' is the reserved literal '{}' -- \
                     open-access and unattributed name the open-access principal and the \
                     absence of one, and cannot be a configured tenant",
                    entry.tenant
                ));
            }

            if !seen_names.insert(name) {
                return Err(format!(
                    "http.auth.api_keys[{name}]: duplicate 'name' — every API key name must be \
                     unique because it is the attribution and scope key (Phase 40, D-06)"
                ));
            }
            if let Some(first) = seen_keys.insert(entry.key.as_str(), name) {
                return Err(format!(
                    "http.auth.api_keys[{name}]: duplicate 'key' — the same secret is already \
                     configured for api key '{first}' (the value is never printed)"
                ));
            }
        }

        if self.bearer_token.enabled {
            match self.bearer_token.tenant.as_deref() {
                None | Some("") => {
                    return Err("http.auth.bearer_token: 'tenant' is required when \
                                bearer_token.enabled is true — bearer-token principals must map \
                                to a tenant (Phase 40, TENANT-01)"
                        .to_string());
                }
                Some(tenant) => {
                    TenantId::new(tenant).map_err(|e| {
                        format!("http.auth.bearer_token: 'tenant' is not a valid tenant id: {e}")
                    })?;
                    if RESERVED_PRINCIPAL_LITERALS.contains(&tenant) {
                        return Err(format!(
                            "http.auth.bearer_token: 'tenant' is the reserved literal '{tenant}' \
                             -- open-access and unattributed name the open-access principal and \
                             the absence of one, and cannot be a configured tenant"
                        ));
                    }
                }
            }
        }

        Ok(())
    }
}

/// Interactive API-docs settings (OpenAPI spec + Swagger UI).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocsConfig {
    /// Whether to serve `GET /openapi.json` and the Swagger UI at `/docs`.
    #[serde(default = "default_docs_enabled")]
    pub enabled: bool,
}

fn default_docs_enabled() -> bool {
    true
}

impl Default for DocsConfig {
    fn default() -> Self {
        Self {
            enabled: default_docs_enabled(),
        }
    }
}

/// Cross-cutting HTTP layer configuration (CORS, body limit, global timeout, rate limit, auth).
///
/// Maps onto `paladin_web::HttpLayersConfig` (+ `AgentAuthConfig`); absent fields use safe
/// defaults.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebHttpConfig {
    /// Allowed CORS origins; empty ⇒ permissive (suitable for local dev).
    #[serde(default)]
    pub cors_allow_origins: Vec<String>,
    /// Maximum request body size in bytes.
    #[serde(default = "default_body_limit_bytes")]
    pub body_limit_bytes: usize,
    /// Global request timeout (seconds) for non-streaming routes; `0` disables it.
    #[serde(default)]
    pub global_timeout_seconds: u64,
    /// Rate-limit settings.
    #[serde(default)]
    pub rate_limit: RateLimitConfig,
    /// Authentication settings (enabled by default).
    #[serde(default)]
    pub auth: AuthConfig,
    /// Interactive API-docs settings (enabled by default).
    #[serde(default)]
    pub docs: DocsConfig,
}

fn default_body_limit_bytes() -> usize {
    1024 * 1024
}

impl Default for WebHttpConfig {
    fn default() -> Self {
        Self {
            cors_allow_origins: Vec::new(),
            body_limit_bytes: default_body_limit_bytes(),
            global_timeout_seconds: 0,
            rate_limit: RateLimitConfig::default(),
            auth: AuthConfig::default(),
            docs: DocsConfig::default(),
        }
    }
}

/// Declarative definition of one agent to load into the HTTP service host.
///
/// `id`, `model`, and `system_prompt` are required; everything else is optional and
/// falls back to a provider/builder default. Optional fields use `#[serde(default)]`
/// so new fields can be added without breaking existing configs.
///
/// # Example (YAML)
///
/// ```yaml
/// agents:
///   - id: "researcher"
///     provider: "openai"      # optional; defaults to llm.default_provider
///     model: "gpt-4o-mini"
///     system_prompt: "You research topics thoroughly."
///     temperature: 0.7
///     reasoning_effort: low   # optional; see `reasoning_effort` below
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentDefinition {
    /// Unique registry id — the `{id}` path segment in `/agents/{id}/…`.
    pub id: String,

    /// LLM model identifier (e.g. `"gpt-4o-mini"`).
    pub model: String,

    /// System prompt defining the agent's behavior.
    pub system_prompt: String,

    /// Provider name (e.g. `"openai"`, `"anthropic"`, `"deepseek"`).
    ///
    /// When absent, the server falls back to `llm.default_provider`.
    #[serde(default)]
    pub provider: Option<String>,

    /// Response randomness (`0.0`–`1.0`). When absent, the builder default applies.
    #[serde(default)]
    pub temperature: Option<f32>,

    /// Maximum reasoning loops. When absent, the builder default applies.
    #[serde(default)]
    pub max_loops: Option<u32>,

    /// Tokens that signal the agent to stop processing.
    #[serde(default)]
    pub stop_words: Vec<String>,

    /// Per-agent execution timeout (seconds). When absent, the server default applies.
    #[serde(default)]
    pub timeout_seconds: Option<u64>,

    /// How hard this agent's model is asked to think (YAML key `reasoning_effort`, Phase 51,
    /// D-00e): a level (`minimal`, `low`, `medium`, `high`, `xhigh`, `max`), `off`, `auto`, or a
    /// token budget written `{budget: 2048}`. Any other spelling fails config load, naming the
    /// field.
    ///
    /// Sent on every model call this agent makes that does not carry an effort of its own, and
    /// it beats the provider-level default `llm.<provider>.reasoning_effort` (precedence: request,
    /// then agent, then provider). When absent the agent expresses nothing and builds exactly as
    /// before. When set, the host checks it against the agent's model at build time and refuses
    /// the agent with an error ending in ``(set by `agents[<id>].reasoning_effort`)`` if the
    /// model cannot honour it (see `reasoning_fallback` for substituting the nearest level).
    #[serde(default)]
    pub reasoning_effort: Option<ReasoningEffort>,

    /// What to do when the model does not offer the exact `reasoning_effort` (YAML key
    /// `reasoning_fallback`, Phase 51, D-00e): `refuse` (the default when absent),
    /// `nearest_lower` or `nearest_higher`. Applies only to the six levels; it never
    /// converts a budget, `off` or `auto`.
    #[serde(default)]
    pub reasoning_fallback: Option<ReasoningFallback>,

    /// Roles permitted to invoke this agent; empty/absent ⇒ any authenticated caller.
    #[serde(default)]
    pub allowed_roles: Vec<UserRole>,
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- Phase 56 Plan 11 (DF-07): Debug never prints an API key ---

    const DF07_API_KEY_SENTINEL: &str = "test-key-not-a-secret-df07-api-key";

    fn df07_entry() -> ApiKeyConfig {
        ApiKeyConfig {
            key: DF07_API_KEY_SENTINEL.to_string(),
            name: "df07-probe".to_string(),
            role: UserRole::User,
            tenant: "Acme-Prod".to_string(),
        }
    }

    #[test]
    fn api_key_config_debug_redacts_the_key() {
        let entry = df07_entry();
        // Non-vacuous: the field really holds the sentinel before we format it.
        assert_eq!(entry.key, DF07_API_KEY_SENTINEL);
        let text = format!("{entry:?}");
        assert!(
            !text.contains(DF07_API_KEY_SENTINEL),
            "ApiKeyConfig Debug leaked the key: {text}"
        );
        assert!(text.contains("key: <redacted>"), "no marker in: {text}");
        assert!(text.contains("df07-probe"), "name missing in: {text}");
        assert!(text.contains("Acme-Prod"), "tenant missing in: {text}");
        assert!(text.contains("User"), "role missing in: {text}");
    }

    /// WR-09 (56-REVIEW): serialising an `ApiKeyConfig` must not write its key.
    #[test]
    fn api_key_config_serialisation_omits_the_key() {
        let entry = df07_entry();
        assert_eq!(entry.key, DF07_API_KEY_SENTINEL);
        let value = serde_json::to_value(&entry).expect("ApiKeyConfig serialises");
        let object = value.as_object().expect("serialises as an object");
        assert!(!object.contains_key("key"), "ApiKeyConfig serialised `key`");
        assert!(
            !value.to_string().contains(DF07_API_KEY_SENTINEL),
            "ApiKeyConfig serialisation carries the key value"
        );
        // Non-vacuous: the other fields are still written.
        assert_eq!(object["name"], "df07-probe");
        assert_eq!(object["tenant"], "Acme-Prod");
    }

    /// WR-09 (56-REVIEW): omitting `key` on output must not loosen loading. A config
    /// without `key` still fails, so a missing secret is still a load error.
    #[test]
    fn api_key_config_still_requires_a_key_on_load() {
        let without_key = serde_json::json!({
            "name": "df07-probe",
            "role": "user",
            "tenant": "Acme-Prod",
        });
        let error = serde_json::from_value::<ApiKeyConfig>(without_key)
            .expect_err("an ApiKeyConfig without `key` must not deserialise");
        assert!(
            error.to_string().contains("missing field `key`"),
            "the load error must name the missing `key` field"
        );
        let with_key = serde_json::json!({
            "key": DF07_API_KEY_SENTINEL,
            "name": "df07-probe",
            "role": "user",
            "tenant": "Acme-Prod",
        });
        let loaded: ApiKeyConfig =
            serde_json::from_value(with_key).expect("an ApiKeyConfig with `key` deserialises");
        assert_eq!(loaded.key, DF07_API_KEY_SENTINEL);
    }

    #[test]
    fn auth_and_web_http_config_debug_redact_the_key() {
        let auth = AuthConfig {
            enabled: true,
            api_keys: vec![df07_entry()],
            bearer_token: BearerTokenAuthConfig::default(),
        };
        assert_eq!(auth.api_keys[0].key, DF07_API_KEY_SENTINEL);
        let auth_text = format!("{auth:?}");
        assert!(
            !auth_text.contains(DF07_API_KEY_SENTINEL),
            "AuthConfig Debug leaked the key: {auth_text}"
        );
        assert!(auth_text.contains("<redacted>"), "no marker: {auth_text}");

        let http = WebHttpConfig {
            auth,
            ..WebHttpConfig::default()
        };
        assert_eq!(http.auth.api_keys[0].key, DF07_API_KEY_SENTINEL);
        let http_text = format!("{http:?}");
        assert!(
            !http_text.contains(DF07_API_KEY_SENTINEL),
            "WebHttpConfig Debug leaked the key: {http_text}"
        );
        assert!(http_text.contains("<redacted>"), "no marker: {http_text}");
    }

    #[test]
    fn deserializes_full_definition() {
        let json = serde_json::json!({
            "id": "researcher",
            "model": "gpt-4o-mini",
            "system_prompt": "You research topics.",
            "provider": "openai",
            "temperature": 0.7,
            "max_loops": 5,
            "stop_words": ["STOP"]
        });
        let def: AgentDefinition = serde_json::from_value(json).expect("parses");
        assert_eq!(def.id, "researcher");
        assert_eq!(def.model, "gpt-4o-mini");
        assert_eq!(def.system_prompt, "You research topics.");
        assert_eq!(def.provider.as_deref(), Some("openai"));
        assert_eq!(def.temperature, Some(0.7));
        assert_eq!(def.max_loops, Some(5));
        assert_eq!(def.stop_words, vec!["STOP".to_string()]);
    }

    #[test]
    fn deserializes_minimal_definition_with_defaults() {
        // Only the three required fields are present.
        let json = serde_json::json!({
            "id": "summarizer",
            "model": "gpt-4o-mini",
            "system_prompt": "You summarize."
        });
        let def: AgentDefinition = serde_json::from_value(json).expect("parses");
        assert_eq!(def.id, "summarizer");
        assert!(def.provider.is_none());
        assert!(def.temperature.is_none());
        assert!(def.max_loops.is_none());
        assert!(def.stop_words.is_empty());
    }

    #[test]
    fn missing_required_field_fails() {
        // No `system_prompt` → must not deserialize.
        let json = serde_json::json!({ "id": "x", "model": "gpt-4o-mini" });
        let result: Result<AgentDefinition, _> = serde_json::from_value(json);
        assert!(result.is_err(), "missing required field must fail");
    }

    #[test]
    fn definition_parses_allowed_roles() {
        let json = serde_json::json!({
            "id": "x", "model": "gpt-4o-mini", "system_prompt": "p",
            "allowed_roles": ["admin", "user"]
        });
        let def: AgentDefinition = serde_json::from_value(json).expect("parses");
        assert_eq!(def.allowed_roles, vec![UserRole::Admin, UserRole::User]);
    }

    // --- Phase 51 (plan 51-08, D-00e): agents[].reasoning_effort / reasoning_fallback ---

    #[test]
    fn definition_parses_reasoning_effort_and_fallback() {
        let json = serde_json::json!({
            "id": "r", "model": "m", "system_prompt": "s",
            "reasoning_effort": "high",
            "reasoning_fallback": "nearest_lower"
        });
        let def: AgentDefinition = serde_json::from_value(json).expect("parses");
        assert_eq!(def.reasoning_effort, Some(ReasoningEffort::High));
        assert_eq!(
            def.reasoning_fallback,
            Some(ReasoningFallback::NearestLower)
        );
    }

    #[test]
    fn definition_parses_every_effort_spelling() {
        let cases = [
            (serde_json::json!("off"), ReasoningEffort::Off),
            (serde_json::json!("auto"), ReasoningEffort::Auto),
            (serde_json::json!("minimal"), ReasoningEffort::Minimal),
            (serde_json::json!("xhigh"), ReasoningEffort::XHigh),
            (
                serde_json::json!({ "budget": 2048 }),
                ReasoningEffort::Budget(2048),
            ),
        ];
        for (value, expected) in cases {
            let json = serde_json::json!({
                "id": "r", "model": "m", "system_prompt": "s", "reasoning_effort": value
            });
            let def: AgentDefinition = serde_json::from_value(json).expect("parses");
            assert_eq!(def.reasoning_effort, Some(expected));
        }
    }

    #[test]
    fn definition_without_the_reasoning_keys_has_both_unset() {
        let json = serde_json::json!({ "id": "r", "model": "m", "system_prompt": "s" });
        let def: AgentDefinition = serde_json::from_value(json).expect("parses");
        assert_eq!(def.reasoning_effort, None);
        assert_eq!(def.reasoning_fallback, None);
    }

    /// T-51-26: a mistyped spelling must fail the load and name the field, never read as unset.
    #[test]
    fn an_unknown_effort_spelling_fails_config_load_naming_the_field() {
        #[derive(Debug, Deserialize)]
        struct Doc {
            #[allow(dead_code)]
            agents: Vec<AgentDefinition>,
        }
        for (key, bad) in [
            ("reasoning_effort", "x_high"),
            ("reasoning_effort", "extreme"),
            ("reasoning_fallback", "nearest"),
        ] {
            let yaml = format!(
                "agents:\n  - id: r\n    model: m\n    system_prompt: s\n    {key}: {bad}\n"
            );
            let outcome = config::Config::builder()
                .add_source(config::File::from_str(&yaml, config::FileFormat::Yaml))
                .build()
                .and_then(config::Config::try_deserialize::<Doc>);
            let error = outcome.expect_err("an unknown spelling must not load");
            let text = error.to_string();
            assert!(text.contains(key), "'{key}' not named in: {text}");
            assert!(text.contains(bad), "'{bad}' not echoed in: {text}");
        }
    }

    #[test]
    fn effort_and_fallback_round_trip_through_yaml_config_load() {
        #[derive(Debug, Deserialize)]
        struct Doc {
            agents: Vec<AgentDefinition>,
        }
        let yaml = "agents:\n  - id: a\n    model: m\n    system_prompt: s\n    \
                    reasoning_effort: xhigh\n    reasoning_fallback: nearest_higher\n  \
                    - id: b\n    model: m\n    system_prompt: s\n    \
                    reasoning_effort:\n      budget: 2048\n";
        let doc: Doc = config::Config::builder()
            .add_source(config::File::from_str(yaml, config::FileFormat::Yaml))
            .build()
            .and_then(config::Config::try_deserialize)
            .expect("loads");
        assert_eq!(doc.agents[0].reasoning_effort, Some(ReasoningEffort::XHigh));
        assert_eq!(
            doc.agents[0].reasoning_fallback,
            Some(ReasoningFallback::NearestHigher)
        );
        assert_eq!(
            doc.agents[1].reasoning_effort,
            Some(ReasoningEffort::Budget(2048))
        );
        assert_eq!(doc.agents[1].reasoning_fallback, None);
    }

    #[test]
    fn auth_config_defaults_to_enabled_with_no_credentials() {
        // An empty `auth:` section ⇒ enabled, no keys, bearer token off (secure default).
        let auth: AuthConfig = serde_json::from_value(serde_json::json!({})).expect("parses");
        assert!(auth.enabled);
        assert!(auth.api_keys.is_empty());
        assert!(!auth.bearer_token.enabled);
    }

    #[test]
    fn auth_config_parses_api_keys_with_roles() {
        let json = serde_json::json!({
            "enabled": true,
            "api_keys": [
                { "key": "sk-1", "name": "ci", "role": "admin", "tenant": "platform-ops" },
                { "key": "sk-2", "name": "fe", "role": "user", "tenant": "web-app" }
            ],
            "bearer_token": { "enabled": true, "tenant": "bearer-tenant" }
        });
        let auth: AuthConfig = serde_json::from_value(json).expect("parses");
        assert_eq!(auth.api_keys.len(), 2);
        assert_eq!(auth.api_keys[0].role, UserRole::Admin);
        assert_eq!(auth.api_keys[1].role, UserRole::User);
        assert!(auth.bearer_token.enabled);
    }

    #[test]
    fn auth_config_rejects_unknown_role() {
        let json = serde_json::json!({
            "api_keys": [ { "key": "sk", "name": "x", "role": "superuser", "tenant": "t" } ]
        });
        let result: Result<AuthConfig, _> = serde_json::from_value(json);
        assert!(result.is_err(), "unknown role must fail to parse");
    }

    // --- Phase 40 (TENANT-01, D-05): api_keys[].tenant / bearer_token.tenant ---

    #[test]
    fn auth_config_parses_api_key_tenant_and_bearer_tenant() {
        let json = serde_json::json!({
            "enabled": true,
            "api_keys": [
                { "key": "sk-1", "name": "ci", "role": "admin", "tenant": "acme" }
            ],
            "bearer_token": { "enabled": true, "tenant": "acme-bearer" }
        });
        let auth: AuthConfig = serde_json::from_value(json).expect("parses");
        assert_eq!(auth.api_keys[0].tenant, "acme");
        assert_eq!(auth.bearer_token.tenant.as_deref(), Some("acme-bearer"));
    }

    #[test]
    fn api_key_without_tenant_parses_to_an_empty_tenant() {
        // serde default keeps the file parseable so `build_auth_config` can name the key
        // in its fail-closed error (D-05) -- validation happens at boot, not at parse time.
        let json = serde_json::json!({
            "api_keys": [ { "key": "sk", "name": "x", "role": "user" } ]
        });
        let auth: AuthConfig = serde_json::from_value(json).expect("parses");
        assert_eq!(auth.api_keys[0].tenant, "");
    }

    // --- Phase 40 Plan 03 (D-03/D-05/D-06): AuthConfig::validate() fails closed ---

    fn api_key(name: &str, key: &str, tenant: &str) -> ApiKeyConfig {
        ApiKeyConfig {
            key: key.to_string(),
            name: name.to_string(),
            role: UserRole::User,
            tenant: tenant.to_string(),
        }
    }

    fn auth_with_keys(api_keys: Vec<ApiKeyConfig>) -> AuthConfig {
        AuthConfig {
            enabled: true,
            api_keys,
            bearer_token: BearerTokenAuthConfig::default(),
        }
    }

    fn validation_error(cfg: &AuthConfig) -> String {
        cfg.validate()
            .expect_err("this config must fail validation")
    }

    #[test]
    fn default_auth_config_validates() {
        assert_eq!(AuthConfig::default().validate(), Ok(()));
    }

    #[test]
    fn validate_accepts_two_keys_mapped_to_the_same_tenant() {
        // D-06 adjacency: different names, same tenant -- two principals, one read scope.
        let cfg = auth_with_keys(vec![
            api_key("ci", "sk-ci", "acme"),
            api_key("web", "sk-web", "acme"),
        ]);
        assert_eq!(cfg.validate(), Ok(()));
    }

    #[test]
    fn validate_rejects_an_api_key_without_a_tenant() {
        let cfg = auth_with_keys(vec![api_key("ci", "sk-ci", "")]);
        let err = validation_error(&cfg);
        assert_eq!(
            err,
            "http.auth.api_keys[ci]: 'tenant' is required — every API key must map to a tenant \
             (Phase 40, TENANT-01)"
        );
        assert!(!err.contains("sk-ci"), "never print the key value: {err}");
    }

    #[test]
    fn validate_rejects_a_whitespace_or_non_printable_tenant() {
        // Nothing is trimmed or defaulted: a leading/trailing space is as fatal as an inner one.
        for tenant in [" ", " acme", "acme ", "ac me", "acme\t", "acmé"] {
            let cfg = auth_with_keys(vec![api_key("ci", "sk-ci", tenant)]);
            let err = validation_error(&cfg);
            assert!(
                err.starts_with("http.auth.api_keys[ci]: 'tenant' is not a valid tenant id: "),
                "tenant {tenant:?} must be rejected as invalid, got: {err}"
            );
            assert!(!err.contains("sk-ci"), "never print the key value: {err}");
        }
    }

    #[test]
    fn validate_rejects_a_duplicate_key_name() {
        let cfg = auth_with_keys(vec![
            api_key("ci", "sk-1", "acme"),
            api_key("ci", "sk-2", "globex"),
        ]);
        let err = validation_error(&cfg);
        assert!(
            err.starts_with("http.auth.api_keys[ci]: duplicate 'name'"),
            "expected the duplicate-name message, got: {err}"
        );
        assert!(
            !err.contains("sk-1") && !err.contains("sk-2"),
            "never print key values: {err}"
        );
    }

    #[test]
    fn validate_rejects_a_duplicate_key_value_without_printing_it() {
        // T-40-12 / T-40-13: a shared secret would make `lookup_api_key` resolve an arbitrary
        // principal (and tenant); it is rejected at boot and the secret itself never appears.
        let cfg = auth_with_keys(vec![
            api_key("ci", "sk-dup", "acme"),
            api_key("web", "sk-dup", "acme"),
        ]);
        let err = validation_error(&cfg);
        assert!(
            err.starts_with("http.auth.api_keys[web]: duplicate 'key'"),
            "expected the duplicate-key message naming the second entry, got: {err}"
        );
        assert!(
            err.contains("'ci'"),
            "must name the first key holding the same secret: {err}"
        );
        assert!(
            !err.contains("sk-dup"),
            "the key value must never be printed: {err}"
        );
    }

    #[test]
    fn validate_rejects_an_empty_key_value() {
        // T-40-14: an empty string must never become an accepted credential.
        let cfg = auth_with_keys(vec![
            api_key("ok", "sk-ok", "acme"),
            api_key("ci", "", "acme"),
        ]);
        assert_eq!(
            validation_error(&cfg),
            "http.auth.api_keys[#1]: 'key' must not be empty"
        );
    }

    #[test]
    fn validate_rejects_an_invalid_key_name() {
        // `name` is the API key id on every run and ledger row: same identifier rules as a tenant.
        let cfg = auth_with_keys(vec![api_key("ci runner", "sk-ci", "acme")]);
        let err = validation_error(&cfg);
        assert!(
            err.starts_with("http.auth.api_keys[#0]: 'name' is not a valid API key id: "),
            "expected the invalid-name message, got: {err}"
        );
        assert!(!err.contains("sk-ci"), "never print the key value: {err}");
    }

    #[test]
    fn validate_requires_a_bearer_tenant_when_bearer_is_enabled() {
        for tenant in [None, Some(String::new())] {
            let cfg = AuthConfig {
                enabled: true,
                api_keys: Vec::new(),
                bearer_token: BearerTokenAuthConfig {
                    enabled: true,
                    tenant,
                },
            };
            let err = validation_error(&cfg);
            assert!(
                err.starts_with(
                    "http.auth.bearer_token: 'tenant' is required when bearer_token.enabled is true"
                ),
                "expected the bearer tenant-required message, got: {err}"
            );
        }

        let cfg = AuthConfig {
            enabled: true,
            api_keys: Vec::new(),
            bearer_token: BearerTokenAuthConfig {
                enabled: true,
                tenant: Some("bearer callers".to_string()),
            },
        };
        assert!(
            validation_error(&cfg)
                .starts_with("http.auth.bearer_token: 'tenant' is not a valid tenant id: ")
        );
    }

    #[test]
    fn validate_ignores_the_bearer_tenant_when_bearer_is_disabled() {
        for tenant in [None, Some(String::new()), Some("bad tenant".to_string())] {
            let cfg = AuthConfig {
                enabled: true,
                api_keys: vec![api_key("ci", "sk-ci", "acme")],
                bearer_token: BearerTokenAuthConfig {
                    enabled: false,
                    tenant,
                },
            };
            assert_eq!(
                cfg.validate(),
                Ok(()),
                "a disabled bearer section is not validated"
            );
        }
    }

    #[test]
    fn validate_checks_api_keys_even_when_auth_is_disabled() {
        // A disabled section's keys take effect the moment auth is re-enabled, so a malformed
        // mapping is rejected regardless of `enabled`.
        let mut cfg = auth_with_keys(vec![api_key("ci", "sk-ci", "")]);
        cfg.enabled = false;
        assert!(cfg.validate().is_err());
    }

    // --- Phase 53 Plan 06 (D-13, TENANT-09): reserved principal literals ---

    fn bearer_with_tenant(tenant: &str) -> AuthConfig {
        AuthConfig {
            enabled: true,
            api_keys: Vec::new(),
            bearer_token: BearerTokenAuthConfig {
                enabled: true,
                tenant: Some(tenant.to_string()),
            },
        }
    }

    /// AC-15: each reserved literal is refused in every position it is reserved in, with a
    /// message that names the entry and never the key value.
    #[test]
    fn validate_rejects_reserved_literals_in_every_position() {
        // (config, expected message prefix)
        let mut cases: Vec<(AuthConfig, String)> = Vec::new();
        for name in ["open-access", "unattributed", "anonymous"] {
            // The reserved key is the second entry, so the index in the message is `#1`.
            cases.push((
                auth_with_keys(vec![
                    api_key("ok", "sk-ok", "acme"),
                    api_key(name, "sk-secret-value", "acme"),
                ]),
                "http.auth.api_keys[#1]: 'name'".to_string(),
            ));
        }
        for tenant in ["open-access", "unattributed"] {
            cases.push((
                auth_with_keys(vec![api_key("ci", "sk-secret-value", tenant)]),
                "http.auth.api_keys[ci]: 'tenant'".to_string(),
            ));
            cases.push((
                bearer_with_tenant(tenant),
                "http.auth.bearer_token: 'tenant'".to_string(),
            ));
        }
        for (cfg, prefix) in cases {
            let err = validation_error(&cfg);
            assert!(
                err.starts_with(&prefix),
                "expected a message starting {prefix:?}, got: {err}"
            );
            assert!(
                err.contains("reserved literal"),
                "the message says why it was refused: {err}"
            );
            assert!(
                !err.contains("sk-secret-value") && !err.contains("sk-ok"),
                "never print the key value: {err}"
            );
        }
    }

    /// AC-15: the first offending entry in declaration order is the one named, even when a
    /// later entry also offends and a bearer tenant offends too.
    #[test]
    fn validate_reports_the_first_reserved_offender() {
        let cfg = AuthConfig {
            enabled: true,
            api_keys: vec![
                api_key("fine", "sk-1", "acme"),
                api_key("unattributed", "sk-2", "acme"),
                api_key("anonymous", "sk-3", "open-access"),
            ],
            bearer_token: BearerTokenAuthConfig {
                enabled: true,
                tenant: Some("open-access".to_string()),
            },
        };
        let err = validation_error(&cfg);
        assert!(
            err.starts_with("http.auth.api_keys[#1]: 'name'") && err.contains("'unattributed'"),
            "the first offender (entry #1, name) is named: {err}"
        );

        // A reserved tenant on an earlier entry beats a reserved name on a later one.
        let cfg = auth_with_keys(vec![
            api_key("first", "sk-1", "open-access"),
            api_key("anonymous", "sk-2", "acme"),
        ]);
        let err = validation_error(&cfg);
        assert!(
            err.starts_with("http.auth.api_keys[first]: 'tenant'"),
            "{err}"
        );
    }

    /// AC-16: matching is exact and case-sensitive with no trimming or folding, so case
    /// variants are accepted; a padded literal is still rejected, by the existing
    /// `TenantId::new` whitespace rule rather than by the reserved-literal check.
    #[test]
    fn validate_accepts_case_variants_of_reserved_literals() {
        for literal in ["Open-Access", "Anonymous", "UNATTRIBUTED", "OPEN-ACCESS"] {
            let cfg = auth_with_keys(vec![api_key(literal, "sk-a", literal)]);
            assert_eq!(
                cfg.validate(),
                Ok(()),
                "{literal} is not the reserved literal"
            );
            assert_eq!(bearer_with_tenant(literal).validate(), Ok(()), "{literal}");
        }

        let err = validation_error(&auth_with_keys(vec![api_key("ci", "sk-a", " open-access")]));
        assert!(
            err.starts_with("http.auth.api_keys[ci]: 'tenant' is not a valid tenant id: "),
            "a padded literal fails the pre-existing check, not the new one: {err}"
        );

        // A disabled bearer section is still not validated, reserved tenant included.
        let cfg = AuthConfig {
            enabled: true,
            api_keys: vec![api_key("ci", "sk-ci", "acme")],
            bearer_token: BearerTokenAuthConfig {
                enabled: false,
                tenant: Some("open-access".to_string()),
            },
        };
        assert_eq!(cfg.validate(), Ok(()));
    }

    /// D-13: the core constants are the one source for the reserved set, and the key-name-only
    /// literal tracks `paladin-web`'s open-access principal id (core cannot import `paladin-web`,
    /// so the drift check lives here).
    #[test]
    fn reserved_key_name_matches_the_open_access_principal_id() {
        use paladin_core::platform::container::principal::{
            RESERVED_KEY_NAME_LITERALS, RESERVED_PRINCIPAL_LITERALS,
        };
        use paladin_core::platform::container::treasury_ledger::LedgerScope;

        assert!(
            RESERVED_KEY_NAME_LITERALS.contains(&paladin_web::agent_auth::OPEN_ACCESS_PRINCIPAL_ID)
        );
        assert!(RESERVED_PRINCIPAL_LITERALS.contains(&TenantId::OPEN_ACCESS));
        assert!(RESERVED_PRINCIPAL_LITERALS.contains(&LedgerScope::UNATTRIBUTED));
    }

    // --- Phase 54 (FIRST-01, D-01..D-03): unexpanded placeholder keys ---

    /// The message prefix every placeholder refusal starts with for the entry `name`.
    fn placeholder_prefix(name: &str) -> String {
        format!("http.auth.api_keys[{name}]: 'key' is an unexpanded")
    }

    /// Asserts a refusal names the entry and leaks neither the key value nor a variable name.
    fn assert_placeholder_refusal(err: &str, name: &str, key_value: &str) {
        assert!(
            err.starts_with(&placeholder_prefix(name)),
            "expected the placeholder refusal for {name:?}, got: {err}"
        );
        assert!(
            !err.contains(key_value),
            "the refusal must never print the key value: {err}"
        );
        assert!(
            !err.contains("SK_PLACEHOLDER_VAR"),
            "the refusal must never print the variable name: {err}"
        );
    }

    /// D-01: any `${` in a key is an unexpanded placeholder -- exact, embedded and
    /// unterminated shapes alike.
    #[test]
    fn validate_refuses_an_unexpanded_placeholder_key() {
        for key in [
            "${SK_PLACEHOLDER_VAR}",
            "pre${SK_PLACEHOLDER_VAR}post",
            "${SK_PLACEHOLDER_VAR",
        ] {
            let cfg = auth_with_keys(vec![api_key("ci-runner", key, "platform-ops")]);
            let err = validation_error(&cfg);
            assert_placeholder_refusal(&err, "ci-runner", key);
            assert!(
                err.contains("does not expand environment variables"),
                "the message says why and what to do: {err}"
            );
        }
    }

    /// D-01: a bare `$` (no `{` after it) is a legitimate key character.
    #[test]
    fn validate_accepts_a_bare_dollar_in_a_key() {
        for key in ["$SK_PLACEHOLDER_VAR", "sk-$abc"] {
            let cfg = auth_with_keys(vec![api_key("ci-runner", key, "platform-ops")]);
            assert_eq!(cfg.validate(), Ok(()), "{key} has no `${{`");
        }
    }

    /// D-02: the refusal does not depend on `enabled` -- a disabled section's keys take
    /// effect the moment auth is re-enabled.
    #[test]
    fn validate_refuses_a_placeholder_key_while_auth_is_disabled() {
        let key = "${SK_PLACEHOLDER_VAR}";
        let mut cfg = auth_with_keys(vec![api_key("ci-runner", key, "platform-ops")]);
        cfg.enabled = false;
        let err = validation_error(&cfg);
        assert_placeholder_refusal(&err, "ci-runner", key);
    }

    /// D-02: a later entry is named by its name, never by its list position.
    #[test]
    fn validate_names_a_later_entry_whose_key_is_a_placeholder() {
        let key = "${SK_PLACEHOLDER_VAR}";
        let cfg = auth_with_keys(vec![
            api_key("ci-runner", "sk-ci", "platform-ops"),
            api_key("frontend", key, "web-app"),
        ]);
        let err = validation_error(&cfg);
        assert_placeholder_refusal(&err, "frontend", key);
        assert!(!err.contains("#1"), "named by name, not by index: {err}");
    }

    /// D-02: the placeholder is reported before the tenant and duplicate-key checks.
    #[test]
    fn validate_reports_a_placeholder_key_before_tenant_and_duplicate_checks() {
        let key = "${SK_PLACEHOLDER_VAR}";

        // Two identical placeholder keys: the first entry is refused as a placeholder, not
        // as a duplicate 'key'.
        let cfg = auth_with_keys(vec![
            api_key("first", key, "acme"),
            api_key("second", key, "acme"),
        ]);
        let err = validation_error(&cfg);
        assert_placeholder_refusal(&err, "first", key);
        assert!(!err.contains("duplicate"), "not a duplicate report: {err}");

        // A placeholder key with an empty tenant: the placeholder wins over the tenant check.
        let cfg = auth_with_keys(vec![api_key("ci-runner", key, "")]);
        let err = validation_error(&cfg);
        assert_placeholder_refusal(&err, "ci-runner", key);
        assert!(
            !err.contains("'tenant' is required"),
            "not a missing-tenant report: {err}"
        );
    }

    // --- Phase 54 (FIRST-01, D-03/D-04): the shipped example never loads a placeholder ---

    /// Wrapper over the one section these tests read, so unrelated schema drift elsewhere in
    /// `config.example.yml` cannot mask the pinned behaviour (the `web_server.rs` precedent).
    #[derive(Debug, serde::Deserialize)]
    struct Example {
        #[serde(default)]
        http: WebHttpConfig,
    }

    /// D-04: the shipped `http` section keeps auth enabled, configures no key, and passes
    /// `AuthConfig::validate` with zero keys.
    #[test]
    fn shipped_example_http_auth_validates_and_configures_no_key() {
        let example: Example = config::Config::builder()
            .add_source(config::File::new(
                "config.example.yml",
                config::FileFormat::Yaml,
            ))
            .build()
            .unwrap_or_else(|e| panic!("config.example.yml should build: {e}"))
            .try_deserialize()
            .unwrap_or_else(|e| panic!("config.example.yml's http section should parse: {e}"));

        assert!(example.http.auth.enabled, "auth stays enabled by default");
        assert!(
            example.http.auth.api_keys.is_empty(),
            "the shipped example configures no API key"
        );
        assert_eq!(example.http.auth.validate(), Ok(()));
    }

    /// D-04: uncommenting the example entries without editing them fails closed -- the `key`
    /// is `""`, so the existing empty-key refusal fires, and the text holds no placeholder.
    /// The example's own text is the fixture: only the `api_keys: []` line and the commented
    /// entry lines between it and `bearer_token:` are rewritten.
    #[test]
    fn shipped_example_api_key_entries_uncommented_are_refused_as_empty() {
        let text = std::fs::read_to_string("config.example.yml")
            .unwrap_or_else(|e| panic!("config.example.yml should be readable: {e}"));

        let mut in_entries = false;
        let mut rewritten = Vec::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed == "api_keys: []" {
                in_entries = true;
                rewritten.push(line.replacen("api_keys: []", "api_keys:", 1));
            } else if in_entries && trimmed.starts_with("bearer_token:") {
                in_entries = false;
                rewritten.push(line.to_string());
            } else if in_entries
                && line.starts_with("    # ")
                && (trimmed.starts_with("# - key:")
                    || ["name:", "role:", "tenant:"]
                        .iter()
                        .any(|f| trimmed.starts_with(&format!("#   {f}"))))
            {
                // Drop only the leading `# `, keeping the entry's own indentation.
                rewritten.push(line.replacen("# ", "", 1));
            } else {
                rewritten.push(line.to_string());
            }
        }
        let rewritten = rewritten.join("\n");

        let example: Example = config::Config::builder()
            .add_source(config::File::from_str(&rewritten, config::FileFormat::Yaml))
            .build()
            .unwrap_or_else(|e| panic!("the uncommented example should build: {e}"))
            .try_deserialize()
            .unwrap_or_else(|e| panic!("the uncommented example should parse: {e}"));

        let keys = &example.http.auth.api_keys;
        assert_eq!(keys.len(), 2, "both commented example entries came back");
        assert!(
            keys.iter().all(|k| !k.key.contains("${")),
            "no example entry carries a placeholder"
        );
        let err = validation_error(&example.http.auth);
        assert!(
            err.starts_with("http.auth.api_keys[#0]: 'key' must not be empty"),
            "an unedited uncomment is refused as empty: {err}"
        );
    }
}
