//! Top-level application [`Settings`] struct and all per-domain
//! `get_*_config()` accessor methods.

use crate::config::agent_runtime::AgentRuntimeConfig;
use crate::config::env_utils::{EnvLookup, EnvOverridable, process_env};
use crate::config::redaction::RedactedSecret;
use crate::config::trace::TraceConfig;
use crate::config::treasurer::TreasurerConfig;
#[cfg(feature = "s3-storage")]
use crate::infrastructure::adapters::file_storage::minio::MinioConfig;
use config::{Config, ConfigError, Environment, File, FileFormat};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
#[cfg(feature = "s3-storage")]
use std::time::Duration;

#[cfg(feature = "notifications")]
use super::NotificationConfig;
use super::{
    AgentDefinition, AgentTimeoutsConfig, ArsenalConfig, CitadelConfig, FileStorageConfig,
    GarrisonSettings, HeraldConfig, LlmConfig, MemoryExtractionConfig, MessageServiceSettings,
    QueueConfig, RagConfig, SanctumAdapterType, SanctumConfig, SchedulerConfig, ServerConfig,
    SourceConfig, VisionConfig, WebHttpConfig, WebServerConfig,
};

/// Top-level application configuration struct.
///
/// Load from YAML/TOML config files and environment variable overrides via
/// [`Settings::new`] or [`Settings::load_from_file`].
///
/// `Debug` prints `llm_api_key` as `<redacted>` (DF-07); the nested `ApiKeyConfig`,
/// `QueueConfig` and `FileStorageConfig` redact their own secrets. URL-shaped fields are printed
/// as written (an operator-embedded userinfo would show), so prefer a summary over `{:?}` in logs.
///
/// `Serialize` omits every credential field (WR-09): `llm_api_key`, and the secrets of the nested
/// `ApiKeyConfig`, `QueueConfig` and `FileStorageConfig`. Loading is unchanged, so a serialised
/// `Settings` cannot be read back to the same values; take the secrets from their source.
#[allow(missing_docs)]
#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    pub llm_type: String,
    pub llm_url: String,
    #[serde(skip_serializing)]
    pub llm_api_key: String,
    pub server: ServerConfig,
    pub sources: Vec<SourceConfig>,
    pub max_file_size: u64,
    pub message_service: Option<MessageServiceSettings>,
    pub queue: Option<QueueConfig>,
    pub file_storage: Option<FileStorageConfig>,
    /// The `notifications:` block. `None` is the default and is not an opt-in;
    /// [`Settings::get_notification_config`] resolves it. A block with `enabled: true` is an
    /// explicit opt-in.
    #[cfg(feature = "notifications")]
    pub notifications: Option<NotificationConfig>,
    pub garrison: Option<GarrisonSettings>,
    pub sanctum: Option<SanctumConfig>,
    pub rag: Option<RagConfig>,
    pub memory_extraction: Option<MemoryExtractionConfig>,
    pub arsenal: Option<ArsenalConfig>,
    pub citadel: Option<CitadelConfig>,
    pub llm: Option<LlmConfig>,
    pub herald: Option<HeraldConfig>,
    pub vision: Option<VisionConfig>,
    pub scheduler: Option<SchedulerConfig>,
    /// Agents to load into the HTTP service host (`paladin-server`). Defaults to empty
    /// when the `agents:` key is absent, so non-server configs are unaffected.
    #[serde(default)]
    pub agents: Vec<AgentDefinition>,
    /// Execution timeout policy for the HTTP service host (`default`/`max` seconds).
    #[serde(default)]
    pub timeouts: Option<AgentTimeoutsConfig>,
    /// Cross-cutting HTTP layer config for the service host (CORS, body limit, rate limit).
    #[serde(default)]
    pub http: Option<WebHttpConfig>,
    /// Agent runtime execution middleware configuration (X-09, D-10). Every
    /// section defaults to inert, so an absent `agent_runtime:` key
    /// resolves to [`AgentRuntimeConfig::default()`] and boots with
    /// identical behavior to a v0.9 configuration.
    #[serde(default)]
    pub agent_runtime: AgentRuntimeConfig,
    /// Runtime trace pipeline configuration (X-09, D-36). Every field
    /// defaults to today's behavior, so an absent `trace:` key resolves to
    /// [`TraceConfig::default()`] and boots identically to a v0.9
    /// configuration.
    #[serde(default)]
    pub trace: TraceConfig,
    /// Web-server-scoped configuration for concerns outside core HTTP
    /// bind/port settings -- currently the developer inspector UI's
    /// Mermaid source (D-26, D-36, X-09). An absent `web_server:` key
    /// resolves to [`WebServerConfig::default()`].
    #[serde(default)]
    pub web_server: WebServerConfig,
    /// Operator-configured per-model price table (PRICE-01, D-07). Every field defaults to
    /// inert (empty table, `"USD"`), so an absent `treasurer:` key resolves to
    /// [`TreasurerConfig::default()`] and boots with identical behavior to a config file with
    /// no `treasurer:` section.
    #[serde(default)]
    pub treasurer: TreasurerConfig,
}

// Hand-written so `llm_api_key` is redacted (DF-07). One `.field` per struct field, in
// declaration order; `settings_debug_names_every_serialized_field` fails if a serialised field
// is ever missing here.
impl std::fmt::Debug for Settings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("Settings");
        s.field("llm_type", &self.llm_type);
        s.field("llm_url", &self.llm_url);
        s.field("llm_api_key", &RedactedSecret(&self.llm_api_key));
        s.field("server", &self.server);
        s.field("sources", &self.sources);
        s.field("max_file_size", &self.max_file_size);
        s.field("message_service", &self.message_service);
        s.field("queue", &self.queue);
        s.field("file_storage", &self.file_storage);
        #[cfg(feature = "notifications")]
        s.field("notifications", &self.notifications);
        s.field("garrison", &self.garrison);
        s.field("sanctum", &self.sanctum);
        s.field("rag", &self.rag);
        s.field("memory_extraction", &self.memory_extraction);
        s.field("arsenal", &self.arsenal);
        s.field("citadel", &self.citadel);
        s.field("llm", &self.llm);
        s.field("herald", &self.herald);
        s.field("vision", &self.vision);
        s.field("scheduler", &self.scheduler);
        s.field("agents", &self.agents);
        s.field("timeouts", &self.timeouts);
        s.field("http", &self.http);
        s.field("agent_runtime", &self.agent_runtime);
        s.field("trace", &self.trace);
        s.field("web_server", &self.web_server);
        s.field("treasurer", &self.treasurer);
        s.finish()
    }
}

/// The variables among `vars` that [`Settings::new`] reads: those named `APP_*`, in any letter case.
///
/// A name that is not valid Unicode is skipped, and a variable without the prefix is dropped
/// with its value unread, the rules the `config` crate applies. An `APP_*` value that is not
/// valid Unicode is refused, not skipped, so no override is lost in silence. The error is built
/// from the name alone and leaves the value out, because the value can be a credential.
fn app_vars_from(
    vars: impl IntoIterator<Item = (OsString, OsString)>,
) -> Result<config::Map<String, String>, ConfigError> {
    let mut app_vars = config::Map::new();
    for (name, value) in vars {
        let Ok(name) = name.into_string() else {
            continue;
        };
        if !name.to_ascii_lowercase().starts_with("app_") {
            continue;
        }
        let Ok(value) = value.into_string() else {
            return Err(ConfigError::Message(format!(
                "environment variable {name:?} is not valid Unicode"
            )));
        };
        app_vars.insert(name, value);
    }
    Ok(app_vars)
}

impl Settings {
    /// Load settings from config files and `APP_*` environment variables.
    ///
    /// Reads `config.*` relative to the process working directory and every `APP_*` variable
    /// from the process environment; `APP_ENV` layers an optional `config.<APP_ENV>.*` file on
    /// top. Equivalent to [`Settings::new_with`] with the stem `"config"` and those variables
    /// collected into a map.
    ///
    /// The `APP_` prefix matches in any letter case. A variable without it is never judged, so a
    /// value that is not valid Unicode there has no effect. A variable whose name is not valid
    /// Unicode is skipped.
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] when an `APP_*` variable holds a value that is not valid
    /// Unicode; the error names the variable and never its value. Otherwise fails as
    /// [`Settings::new_with`] does.
    pub fn new() -> Result<Self, ConfigError> {
        let app_vars = app_vars_from(std::env::vars_os())?;
        Self::new_with("config", &app_vars)
    }

    /// Load settings from the config file `config_stem` and the `APP_*` variables in `env`.
    ///
    /// The injected counterpart of [`Settings::new`]: it reads no process environment and no
    /// working directory of its own, so a test (or an embedder) fully controls both inputs.
    ///
    /// - `config_stem` names the required config file without its extension (`"config"` finds
    ///   `config.yml`, `config.toml`, ... next to the working directory; an absolute stem such as
    ///   `/etc/paladin/config` does not depend on it). When `env` holds `APP_ENV`, the optional
    ///   `<config_stem>.<APP_ENV>.*` file is layered on top.
    /// - `env` is the full variable map, not a lookup, because the `config` crate must enumerate
    ///   every `APP_*` name to build nested keys. Only names prefixed `APP_` take part.
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] when the required file is missing or unreadable, or when the
    /// merged values do not deserialise into [`Settings`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use paladin::config::settings::Settings;
    ///
    /// // No `APP_*` variable at all, whatever the process environment holds.
    /// let env = config::Map::new();
    /// let settings = Settings::new_with("/etc/paladin/config", &env)?;
    /// # let _ = settings;
    /// # Ok::<(), config::ConfigError>(())
    /// ```
    pub fn new_with(
        config_stem: &str,
        env: &config::Map<String, String>,
    ) -> Result<Self, ConfigError> {
        let mut builder = Config::builder()
            .add_source(File::with_name(config_stem).required(true))
            .add_source(Environment::with_prefix("APP").source(Some(env.clone())));

        if let Some(app_env) = env.get("APP_ENV") {
            builder = builder
                .add_source(File::with_name(&format!("{config_stem}.{app_env}")).required(false));
        }

        builder.build()?.try_deserialize()
    }

    /// Validates this configuration's own cross-cutting invariants.
    ///
    /// Validates [`AgentRuntimeConfig`], [`TraceConfig`], [`WebServerConfig`] (X-09) and
    /// [`TreasurerConfig`] (PRICE-01, applying `APP_TREASURER_CURRENCY` first so an invalid
    /// env override is caught here too); other domain configs perform their own validation
    /// through their individual `get_*_config()` accessors.
    ///
    /// Equivalent to [`Settings::validate_from`] with [`process_env`].
    pub fn validate(&self) -> Result<(), String> {
        self.validate_from(&process_env)
    }

    /// [`Settings::validate`] with the treasurer overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::validate`] when `env` is [`process_env`].
    pub fn validate_from(&self, env: EnvLookup<'_>) -> Result<(), String> {
        self.agent_runtime.validate()?;
        self.trace.validate()?;
        self.web_server.validate()?;
        self.get_treasurer_config_from(env).validate_from(env)?;
        Ok(())
    }

    /// Load settings from a file at the given path.
    ///
    /// Files with `.yml` or `.yaml` extension are parsed as YAML; all others
    /// are assumed to be TOML.
    pub fn load_from_file(filename: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let format = if filename.ends_with(".yml") || filename.ends_with(".yaml") {
            FileFormat::Yaml
        } else {
            FileFormat::Toml
        };
        let cfg = Config::builder()
            .add_source(File::new(filename, format))
            .build()?;
        Ok(cfg.try_deserialize()?)
    }

    /// Get queue configuration with environment variable overrides.
    pub fn get_queue_config(&self) -> QueueConfig {
        self.get_queue_config_from(&process_env)
    }

    /// [`Settings::get_queue_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_queue_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_queue_config_from(&self, env: EnvLookup<'_>) -> QueueConfig {
        let mut cfg = self.queue.clone().unwrap_or_default();
        cfg.apply_env_overrides_from(env);
        cfg
    }

    /// Get file storage configuration with environment variable overrides.
    pub fn get_file_storage_config(&self) -> FileStorageConfig {
        self.get_file_storage_config_from(&process_env)
    }

    /// [`Settings::get_file_storage_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_file_storage_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_file_storage_config_from(&self, env: EnvLookup<'_>) -> FileStorageConfig {
        let mut cfg = self.file_storage.clone().unwrap_or_default();
        cfg.apply_env_overrides_from(env);
        cfg
    }

    /// Get notification configuration with environment variable overrides.
    #[cfg(feature = "notifications")]
    pub fn get_notification_config(&self) -> NotificationConfig {
        self.get_notification_config_from(&process_env)
    }

    /// [`Settings::get_notification_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_notification_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    #[cfg(feature = "notifications")]
    pub fn get_notification_config_from(&self, env: EnvLookup<'_>) -> NotificationConfig {
        let mut cfg = self.notifications.clone().unwrap_or_default();
        cfg.apply_env_overrides_from(env);
        cfg
    }

    /// Get garrison configuration with environment variable overrides.
    pub fn get_garrison_config(&self) -> GarrisonSettings {
        self.get_garrison_config_from(&process_env)
    }

    /// [`Settings::get_garrison_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_garrison_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_garrison_config_from(&self, env: EnvLookup<'_>) -> GarrisonSettings {
        let mut config = self.garrison.clone().unwrap_or_default();

        if let Some(garrison_type) = env("APP_GARRISON_TYPE") {
            config.garrison_type = garrison_type;
        }
        if let Some(path) = env("APP_GARRISON_PATH") {
            config.path = Some(path);
        }
        if let Some(v) = env("APP_GARRISON_MAX_ENTRIES")
            && let Ok(max_entries) = v.parse::<usize>()
        {
            config.max_entries = max_entries;
        }
        if let Some(v) = env("APP_GARRISON_MAX_TOKENS")
            && let Ok(max_tokens) = v.parse::<u32>()
        {
            config.max_tokens = Some(max_tokens);
        }
        if let Some(tokenizer) = env("APP_GARRISON_TOKENIZER") {
            config.tokenizer = tokenizer;
        }
        if let Some(eviction_strategy) = env("APP_GARRISON_EVICTION_STRATEGY") {
            config.eviction_strategy = eviction_strategy;
        }
        if let Some(v) = env("APP_GARRISON_PRESERVE_RECENT_COUNT")
            && let Ok(preserve_recent) = v.parse::<usize>()
        {
            config.preserve_recent_count = preserve_recent;
        }

        config
    }

    /// Get sanctum configuration with environment variable overrides.
    pub fn get_sanctum_config(&self) -> SanctumConfig {
        self.get_sanctum_config_from(&process_env)
    }

    /// [`Settings::get_sanctum_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_sanctum_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_sanctum_config_from(&self, env: EnvLookup<'_>) -> SanctumConfig {
        let mut config = self.sanctum.clone().unwrap_or_default();

        if let Some(v) = env("APP_SANCTUM_ENABLED")
            && let Ok(enabled) = v.parse::<bool>()
        {
            config.enabled = enabled;
        }
        if let Some(adapter_type) = env("APP_SANCTUM_ADAPTER_TYPE") {
            match adapter_type.to_lowercase().as_str() {
                "in_memory" => config.adapter_type = SanctumAdapterType::InMemory,
                "qdrant" => config.adapter_type = SanctumAdapterType::Qdrant,
                _ => {
                    log::warn!(
                        "Invalid APP_SANCTUM_ADAPTER_TYPE '{}', using default",
                        adapter_type
                    );
                }
            }
        }
        if let Some(url) = env("APP_SANCTUM_QDRANT_URL") {
            let mut qdrant = config.qdrant.unwrap_or_default();
            qdrant.url = url;
            config.qdrant = Some(qdrant);
        }
        if let Some(collection) = env("APP_SANCTUM_QDRANT_COLLECTION_NAME") {
            let mut qdrant = config.qdrant.unwrap_or_default();
            qdrant.collection_name = collection;
            config.qdrant = Some(qdrant);
        }
        if let Some(v) = env("APP_SANCTUM_QDRANT_VECTOR_DIMENSION")
            && let Ok(dimension) = v.parse::<usize>()
        {
            let mut qdrant = config.qdrant.unwrap_or_default();
            qdrant.vector_dimension = dimension;
            config.qdrant = Some(qdrant);
        }

        config
    }

    /// Get citadel configuration with environment variable overrides.
    pub fn get_citadel_config(&self) -> CitadelConfig {
        self.get_citadel_config_from(&process_env)
    }

    /// [`Settings::get_citadel_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_citadel_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_citadel_config_from(&self, env: EnvLookup<'_>) -> CitadelConfig {
        let mut cfg = self.citadel.clone().unwrap_or_default();
        cfg.apply_env_overrides_from(env);
        cfg
    }

    /// Get herald configuration with environment variable overrides.
    pub fn get_herald_config(&self) -> HeraldConfig {
        self.get_herald_config_from(&process_env)
    }

    /// [`Settings::get_herald_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_herald_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_herald_config_from(&self, env: EnvLookup<'_>) -> HeraldConfig {
        let mut cfg = self.herald.clone().unwrap_or_default();
        cfg.apply_env_overrides_from(env);
        cfg
    }

    /// Get treasurer (pricing) configuration with environment variable overrides.
    pub fn get_treasurer_config(&self) -> TreasurerConfig {
        self.get_treasurer_config_from(&process_env)
    }

    /// [`Settings::get_treasurer_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_treasurer_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_treasurer_config_from(&self, env: EnvLookup<'_>) -> TreasurerConfig {
        let mut cfg = self.treasurer.clone();
        cfg.apply_env_overrides_from(env);
        cfg
    }

    /// Get trace configuration with environment variable overrides.
    ///
    /// Applies the `PALADIN_TRACE_*` variables (MIGRATION.md section 9.5) to a copy of the
    /// `trace` section and leaves `self` unchanged.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin::config::settings::Settings;
    ///
    /// let settings = Settings::default();
    /// let trace = settings.get_trace_config();
    /// // `otel.headers` is config-file only (no environment variable), so it is empty here
    /// // whatever the environment holds.
    /// assert!(trace.otel.headers.is_empty());
    /// ```
    pub fn get_trace_config(&self) -> TraceConfig {
        self.get_trace_config_from(&process_env)
    }

    /// [`Settings::get_trace_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_trace_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_trace_config_from(&self, env: EnvLookup<'_>) -> TraceConfig {
        let mut cfg = self.trace.clone();
        cfg.apply_env_overrides_from(env);
        cfg
    }

    /// Get agent runtime configuration with environment variable overrides.
    ///
    /// Applies the `APP_AGENT_RUNTIME_<SECTION>_<FIELD>` variables (MIGRATION.md section 9.5) to
    /// a copy of the `agent_runtime` section and leaves `self` unchanged.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin::config::settings::Settings;
    ///
    /// let settings = Settings::default();
    /// let agent_runtime = settings.get_agent_runtime_config();
    /// // `guardrail.rules` is config-file only (no environment variable), so it is empty here
    /// // whatever the environment holds.
    /// assert!(agent_runtime.guardrail.rules.is_empty());
    /// ```
    pub fn get_agent_runtime_config(&self) -> AgentRuntimeConfig {
        self.get_agent_runtime_config_from(&process_env)
    }

    /// [`Settings::get_agent_runtime_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_agent_runtime_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_agent_runtime_config_from(&self, env: EnvLookup<'_>) -> AgentRuntimeConfig {
        let mut cfg = self.agent_runtime.clone();
        cfg.apply_env_overrides_from(env);
        cfg
    }

    /// Get web server configuration with environment variable overrides.
    ///
    /// Applies the `APP_WEB_SERVER_*` variables (MIGRATION.md section 9.5) to a copy of the
    /// `web_server` section and leaves `self` unchanged.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin::config::settings::Settings;
    ///
    /// let settings = Settings::default();
    /// let before = settings.web_server.clone();
    /// let _overlaid = settings.get_web_server_config();
    /// // The accessor works on a copy: the section on `settings` is unchanged.
    /// assert_eq!(settings.web_server, before);
    /// ```
    pub fn get_web_server_config(&self) -> WebServerConfig {
        self.get_web_server_config_from(&process_env)
    }

    /// [`Settings::get_web_server_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_web_server_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_web_server_config_from(&self, env: EnvLookup<'_>) -> WebServerConfig {
        let mut cfg = self.web_server.clone();
        cfg.apply_env_overrides_from(env);
        cfg
    }

    /// Create a default [`Herald`](crate::core::platform::container::herald::Herald) instance
    /// from the current herald configuration.
    ///
    /// Reads `herald.default_formatter` and creates the appropriate Herald
    /// implementation.  Returns an error string if the formatter name is
    /// unrecognised.
    pub fn create_default_herald(
        &self,
    ) -> Result<std::sync::Arc<dyn crate::core::platform::container::herald::Herald>, String> {
        #[cfg(feature = "cli")]
        use crate::infrastructure::adapters::herald::TableHerald;
        use crate::infrastructure::adapters::herald::{JsonHerald, MarkdownHerald};
        use std::sync::Arc;

        let config = self.get_herald_config();

        match config.default_formatter.as_str() {
            "json" => {
                let json_config =
                    crate::infrastructure::adapters::herald::json_herald::JsonHeraldConfig {
                        pretty: config.json.pretty,
                        include_metadata: config.json.include_metadata,
                    };
                let herald = JsonHerald::with_config(json_config);
                Ok(Arc::new(herald))
            }
            "markdown" => {
                let markdown_config =
                    crate::infrastructure::adapters::herald::markdown_herald::MarkdownHeraldConfig {
                        include_colors: config.markdown.include_colors,
                        heading_level: config.markdown.heading_level,
                    };
                let herald = MarkdownHerald::with_config(markdown_config);
                Ok(Arc::new(herald))
            }
            #[cfg(feature = "cli")]
            "table" => {
                let table_config =
                    crate::infrastructure::adapters::herald::table_herald::TableHeraldConfig {
                        max_column_width: config.table.max_column_width,
                        border_style: config.table.border_style.clone(),
                    };
                let herald = TableHerald::new(table_config);
                Ok(Arc::new(herald))
            }
            other => {
                #[cfg(feature = "cli")]
                let valid_options = "json, markdown, table";
                #[cfg(not(feature = "cli"))]
                let valid_options = "json, markdown";
                Err(format!(
                    "Unknown formatter '{}'. Valid options: {}",
                    other, valid_options
                ))
            }
        }
    }

    /// Get vision configuration with environment variable overrides.
    pub fn get_vision_config(&self) -> VisionConfig {
        self.get_vision_config_from(&process_env)
    }

    /// [`Settings::get_vision_config`] with the overlay read through `env` instead of the
    /// process environment.
    ///
    /// The result equals [`Settings::get_vision_config`] when `env` is [`process_env`]. `self` is
    /// left unchanged.
    pub fn get_vision_config_from(&self, env: EnvLookup<'_>) -> VisionConfig {
        let mut config = self.vision.clone().unwrap_or_default();

        if let Some(v) = env("APP_VISION_RETRY_MAX_RETRIES")
            && let Ok(max_retries) = v.parse::<u32>()
        {
            config.retry.max_retries = max_retries;
        }
        if let Some(v) = env("APP_VISION_RETRY_INITIAL_BACKOFF_MS")
            && let Ok(initial_backoff) = v.parse::<u64>()
        {
            config.retry.initial_backoff_ms = initial_backoff;
        }
        if let Some(v) = env("APP_VISION_RETRY_BACKOFF_MULTIPLIER")
            && let Ok(backoff_multiplier) = v.parse::<f64>()
        {
            config.retry.backoff_multiplier = backoff_multiplier;
        }
        if let Some(v) = env("APP_VISION_OPENAI_MAX_TOKENS")
            && let Ok(max_tokens) = v.parse::<usize>()
        {
            config.openai.max_tokens = max_tokens;
        }
        if let Some(v) = env("APP_VISION_ANTHROPIC_MAX_TOKENS")
            && let Ok(max_tokens) = v.parse::<usize>()
        {
            config.anthropic.max_tokens = max_tokens;
        }

        config
    }

    /// Convert the file-storage config to a [`MinioConfig`].
    #[cfg(feature = "s3-storage")]
    pub fn to_minio_config(&self) -> MinioConfig {
        let fs_config = self.get_file_storage_config();

        MinioConfig {
            endpoint: fs_config.minio_endpoint,
            access_key: fs_config.minio_access_key,
            secret_key: fs_config.minio_secret_key,
            bucket: fs_config.minio_bucket,
            region: fs_config.minio_region,
            secure: fs_config.minio_secure.unwrap_or(false),
            path_style: fs_config.minio_path_style.unwrap_or(true),
            connection_timeout: Duration::from_secs(fs_config.connection_timeout.unwrap_or(30)),
            request_timeout: Duration::from_secs(fs_config.request_timeout.unwrap_or(300)),
            max_idle_conns: fs_config.max_idle_conns.unwrap_or(10),
            max_retries: fs_config.max_idle_conns.unwrap_or(3),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            llm_type: "openai".to_string(),
            llm_url: "https://api.openai.com/v1".to_string(),
            llm_api_key: "".to_string(),
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 8080,
            },
            sources: Vec::new(),
            max_file_size: 10 * 1024 * 1024, // 10MB
            message_service: Some(MessageServiceSettings {
                max_queue_size: Some(10000),
                default_ttl_seconds: Some(3600),
                enable_persistence: Some(false),
                worker_threads: Some(4),
                retry_attempts: Some(3),
                retry_delay_ms: Some(1000),
            }),
            queue: Some(QueueConfig::default()),
            file_storage: Some(FileStorageConfig::default()),
            // A default is not an opt-in (D-22); the getter still resolves to the
            // default notification config.
            #[cfg(feature = "notifications")]
            notifications: None,
            garrison: Some(GarrisonSettings::default()),
            sanctum: Some(SanctumConfig::default()),
            rag: Some(RagConfig::default()),
            memory_extraction: Some(MemoryExtractionConfig::default()),
            arsenal: Some(ArsenalConfig::default()),
            citadel: Some(CitadelConfig::default()),
            llm: Some(LlmConfig::default()),
            herald: Some(HeraldConfig::default()),
            vision: Some(VisionConfig::default()),
            scheduler: Some(SchedulerConfig::default()),
            agents: Vec::new(),
            timeouts: Some(AgentTimeoutsConfig::default()),
            http: Some(WebHttpConfig::default()),
            agent_runtime: AgentRuntimeConfig::default(),
            trace: TraceConfig::default(),
            web_server: WebServerConfig::default(),
            treasurer: TreasurerConfig::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ApiKeyConfig, WebHttpConfig};
    use paladin_core::platform::container::user::UserRole;

    const LLM_KEY: &str = "test-key-not-a-secret-df07-llm-api-key";
    const API_KEY: &str = "test-key-not-a-secret-df07-api-key";
    const REDIS_PASSWORD: &str = "test-key-not-a-secret-df07-redis-password";
    const MINIO_ACCESS: &str = "test-key-not-a-secret-df07-minio-access-key";
    const MINIO_SECRET: &str = "test-key-not-a-secret-df07-minio-secret-key";

    /// A `Settings` with the five root-reachable credentials set to fake sentinels.
    fn settings_with_every_root_credential() -> Settings {
        let mut http = WebHttpConfig::default();
        http.auth.api_keys.push(ApiKeyConfig {
            key: API_KEY.to_string(),
            name: "df07-probe".to_string(),
            role: UserRole::User,
            tenant: "Acme-Prod".to_string(),
        });
        Settings {
            llm_api_key: LLM_KEY.to_string(),
            http: Some(http),
            queue: Some(QueueConfig {
                redis_password: Some(REDIS_PASSWORD.to_string()),
                ..QueueConfig::default()
            }),
            file_storage: Some(FileStorageConfig {
                minio_access_key: MINIO_ACCESS.to_string(),
                minio_secret_key: MINIO_SECRET.to_string(),
                ..FileStorageConfig::default()
            }),
            ..Settings::default()
        }
    }

    #[test]
    fn settings_debug_redacts_every_credential_it_reaches() {
        let settings = settings_with_every_root_credential();

        // Non-vacuous: every sentinel really sits in the config we format.
        assert_eq!(settings.llm_api_key, LLM_KEY);
        assert_eq!(
            settings
                .http
                .as_ref()
                .map(|h| h.auth.api_keys[0].key.as_str()),
            Some(API_KEY)
        );
        assert_eq!(
            settings
                .queue
                .as_ref()
                .and_then(|q| q.redis_password.as_deref()),
            Some(REDIS_PASSWORD)
        );
        assert_eq!(
            settings
                .file_storage
                .as_ref()
                .map(|f| f.minio_access_key.as_str()),
            Some(MINIO_ACCESS)
        );
        assert_eq!(
            settings
                .file_storage
                .as_ref()
                .map(|f| f.minio_secret_key.as_str()),
            Some(MINIO_SECRET)
        );

        let text = format!("{settings:?}");
        // Name the leaking field, never the ~6 KB rendered text.
        for (field, value) in [
            ("llm_api_key", LLM_KEY),
            ("http.auth.api_keys[].key", API_KEY),
            ("queue.redis_password", REDIS_PASSWORD),
            ("file_storage.minio_access_key", MINIO_ACCESS),
            ("file_storage.minio_secret_key", MINIO_SECRET),
        ] {
            assert!(!text.contains(value), "Settings Debug leaked {field}");
        }
        assert!(
            text.contains("llm_api_key: <redacted>"),
            "llm_api_key marker missing"
        );
    }

    /// WR-09 (56-REVIEW): serialising a loaded `Settings` must never write a credential.
    #[test]
    fn settings_serialisation_omits_every_credential_it_reaches() {
        let settings = settings_with_every_root_credential();
        assert_eq!(settings.llm_api_key, LLM_KEY);

        let json = serde_json::to_string(&settings).expect("Settings serialises");
        // Name the leaking field, never the rendered JSON.
        for (field, value) in [
            ("llm_api_key", LLM_KEY),
            ("http.auth.api_keys[].key", API_KEY),
            ("queue.redis_password", REDIS_PASSWORD),
            ("file_storage.minio_access_key", MINIO_ACCESS),
            ("file_storage.minio_secret_key", MINIO_SECRET),
        ] {
            assert!(!json.contains(value), "serialised Settings carries {field}");
        }

        // Non-vacuous: the neighbouring non-secret fields are still written.
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
        assert_eq!(value["llm_type"], "openai");
        assert_eq!(value["queue"]["redis_host"], "localhost");
        assert_eq!(value["file_storage"]["minio_bucket"], "paladin-files");
        assert_eq!(value["http"]["auth"]["api_keys"][0]["name"], "df07-probe");
    }

    /// WR-09 (56-REVIEW): the SMTP password reachable through `Settings` is never serialised.
    #[cfg(feature = "notifications")]
    #[test]
    fn settings_serialisation_omits_the_smtp_password() {
        const SMTP_PASSWORD: &str = "test-key-not-a-secret-wr09-smtp-password";
        let email = crate::infrastructure::adapters::notifications::EmailAdapterConfig {
            password: SMTP_PASSWORD.to_string(),
            ..Default::default()
        };
        let settings = Settings {
            notifications: Some(NotificationConfig {
                email: Some(email),
                ..NotificationConfig::default()
            }),
            ..Settings::default()
        };
        // Non-vacuous: the sentinel really sits in the struct we serialise.
        assert_eq!(
            settings
                .notifications
                .as_ref()
                .and_then(|n| n.email.as_ref())
                .map(|e| e.password.as_str()),
            Some(SMTP_PASSWORD)
        );

        let json = serde_json::to_string(&settings).expect("Settings serialises");
        assert!(
            !json.contains(SMTP_PASSWORD),
            "serialised Settings carries notifications.email.password"
        );
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
        assert!(
            value["notifications"]["email"]["smtp_host"].is_string(),
            "the neighbouring smtp_host field is still written"
        );
    }

    #[test]
    fn settings_debug_names_every_serialized_field() {
        let value = serde_json::to_value(Settings::default()).expect("Settings serialises");
        let object = value.as_object().expect("Settings serialises as an object");
        assert!(!object.is_empty(), "no serialised fields to compare");
        // Pretty Debug puts each top-level field on its own line at four spaces of
        // indent, so nested field names cannot satisfy this by accident.
        let text = format!("{:#?}", Settings::default());
        for key in object.keys() {
            assert!(
                text.contains(&format!("\n    {key}: ")),
                "Settings Debug does not name the serialised field `{key}`"
            );
        }
    }

    /// Writes a minimal valid config at `<dir>/<stem>.yml` with the given `server.port`.
    fn write_minimal_config(dir: &std::path::Path, file_name: &str, port: u16) {
        let yaml = format!(
            "llm_type: openai\nllm_url: http://localhost\nllm_api_key: \"\"\n\
             server:\n  host: 127.0.0.1\n  port: {port}\nsources: []\nmax_file_size: 1\n"
        );
        std::fs::write(dir.join(file_name), yaml).expect("write config");
    }

    /// `new_with` reads `APP_*` from the injected map only, and an `APP_ENV` entry in that map
    /// layers `<stem>.<name>.*` exactly as `Settings::new()` does with the process variable.
    #[test]
    fn new_with_layers_app_env_and_app_overrides_from_the_injected_map() {
        let dir = tempfile::tempdir().expect("temp dir");
        write_minimal_config(dir.path(), "base.yml", 1111);
        write_minimal_config(dir.path(), "base.staging.yml", 2222);
        let stem = dir.path().join("base");
        let stem = stem.to_str().expect("UTF-8 path");

        let empty = config::Map::new();
        assert_eq!(Settings::new_with(stem, &empty).unwrap().server.port, 1111);

        let staging = config::Map::from([("APP_ENV".to_string(), "staging".to_string())]);
        assert_eq!(
            Settings::new_with(stem, &staging).unwrap().server.port,
            2222
        );

        // The prefix has no separator, so a flat top-level key is what an `APP_*` variable reaches.
        let overridden = config::Map::from([("APP_LLM_TYPE".to_string(), "deepseek".to_string())]);
        assert_eq!(
            Settings::new_with(stem, &overridden).unwrap().llm_type,
            "deepseek"
        );
        assert_eq!(Settings::new_with(stem, &empty).unwrap().llm_type, "openai");
    }

    /// `head`, then a byte that is not valid UTF-8, then `tail`.
    #[cfg(unix)]
    fn non_unicode(head: &str, tail: &str) -> OsString {
        use std::os::unix::ffi::OsStringExt;

        let mut bytes = head.as_bytes().to_vec();
        bytes.push(0xFF);
        bytes.extend_from_slice(tail.as_bytes());
        OsString::from_vec(bytes)
    }

    /// CR-01: a non-Unicode `APP_*` value is refused by name, and no part of it is in the error.
    #[cfg(unix)]
    #[test]
    fn app_vars_from_names_a_non_unicode_app_variable_and_never_its_value() {
        const HEAD: &str = "test-key-not-a-secret-cr01-head";
        const TAIL: &str = "cr01-tail";

        for name in ["APP_MINIO_SECRET_KEY", "app_minio_secret_key", "App_X"] {
            let err = app_vars_from([(OsString::from(name), non_unicode(HEAD, TAIL))])
                .expect_err("a non-Unicode APP_* value must be refused");
            assert_eq!(
                err.to_string(),
                format!("environment variable \"{name}\" is not valid Unicode")
            );
            for text in [err.to_string(), format!("{err:?}")] {
                assert!(text.contains(name), "{name} is not in the error");
                assert!(!text.contains(HEAD), "value head in the error for {name}");
                assert!(!text.contains(TAIL), "value tail in the error for {name}");
            }
        }

        // A control character in a name must not reach a terminal raw (T-69-56).
        let name = OsString::from("APP_\u{1b}[2J\nX");
        let err = app_vars_from([(name, non_unicode(HEAD, TAIL))])
            .expect_err("a non-Unicode APP_* value must be refused");
        for text in [err.to_string(), format!("{err:?}")] {
            assert!(
                !text.contains('\u{1b}'),
                "raw escape character in the error"
            );
            assert!(!text.contains('\n'), "raw line break in the error");
            assert!(!text.contains(HEAD), "value head in the error");
            assert!(!text.contains(TAIL), "value tail in the error");
        }
    }

    /// Variables without the `APP_` prefix are dropped unjudged, and a name that is not valid
    /// Unicode is skipped even when it starts with the prefix.
    #[cfg(unix)]
    #[test]
    fn app_vars_from_ignores_everything_without_the_prefix() {
        let unprefixed = ["OPENAI_API_KEY", "APP", "APPLE_KEY", "MYAPP_KEY"]
            .map(|name| (OsString::from(name), non_unicode("bad", "value")));
        let bad_name = (non_unicode("APP_", ""), OsString::from("value"));
        let good = (OsString::from("APP_LLM_TYPE"), OsString::from("deepseek"));

        let app_vars = app_vars_from(unprefixed.into_iter().chain([bad_name, good]))
            .expect("none of the bad variables is judged");

        assert_eq!(
            app_vars,
            config::Map::from([("APP_LLM_TYPE".to_string(), "deepseek".to_string())])
        );
    }

    /// Unicode values and the names' own letter case reach the map exactly as they went in.
    #[test]
    fn app_vars_from_passes_unicode_values_through_unchanged() {
        let pairs = [
            ("APP_LLM_URL", ""),
            ("app_llm_type", "d\u{e9}j\u{e0} vu \u{f1}"),
            ("APP_ENV", "  staging  "),
        ];

        let app_vars =
            app_vars_from(pairs.map(|(name, value)| (OsString::from(name), OsString::from(value))))
                .expect("every value is Unicode");

        assert_eq!(
            app_vars,
            config::Map::from(pairs.map(|(name, value)| (name.to_string(), value.to_string())))
        );
    }

    /// A lookup over an in-memory map: no process-environment read, no mutation.
    fn lookup_over<'a>(
        map: &'a std::collections::HashMap<&'static str, &'static str>,
    ) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| map.get(name).map(|v| (*v).to_string())
    }

    /// `get_garrison_config_from` reads only the injected lookup: a mapped variable overlays the
    /// default, an empty map yields the default, and unparseable numbers leave the field alone.
    #[test]
    fn get_garrison_config_from_reads_only_the_injected_lookup() {
        let settings = Settings::default();
        let default = settings.get_garrison_config_from(&|_: &str| None);
        assert_eq!(
            format!("{default:?}"),
            format!("{:?}", GarrisonSettings::default())
        );

        let map = std::collections::HashMap::from([
            ("APP_GARRISON_MAX_ENTRIES", "42"),
            ("APP_GARRISON_TYPE", "sqlite"),
            ("APP_GARRISON_PATH", "/tmp/injected-garrison.db"),
            ("APP_GARRISON_MAX_TOKENS", "not-a-number"),
        ]);
        let lookup = lookup_over(&map);
        let cfg = settings.get_garrison_config_from(&lookup);
        assert_eq!(cfg.max_entries, 42);
        assert_eq!(cfg.garrison_type, "sqlite");
        assert_eq!(cfg.path.as_deref(), Some("/tmp/injected-garrison.db"));
        assert_eq!(
            cfg.max_tokens, default.max_tokens,
            "unparseable value must not apply"
        );
    }

    /// `get_sanctum_config_from` reads only the injected lookup, including the lazily created
    /// qdrant section.
    #[test]
    fn get_sanctum_config_from_reads_only_the_injected_lookup() {
        let settings = Settings::default();
        let default = settings.get_sanctum_config_from(&|_: &str| None);
        assert_eq!(
            format!("{default:?}"),
            format!("{:?}", SanctumConfig::default())
        );

        let map = std::collections::HashMap::from([
            ("APP_SANCTUM_ENABLED", "true"),
            ("APP_SANCTUM_ADAPTER_TYPE", "QDRANT"),
            ("APP_SANCTUM_QDRANT_URL", "http://qdrant.invalid:6334"),
            ("APP_SANCTUM_QDRANT_VECTOR_DIMENSION", "384"),
        ]);
        let lookup = lookup_over(&map);
        let cfg = settings.get_sanctum_config_from(&lookup);
        assert!(cfg.enabled);
        assert_eq!(cfg.adapter_type, SanctumAdapterType::Qdrant);
        let qdrant = cfg.qdrant.expect("qdrant section created by the overlay");
        assert_eq!(qdrant.url, "http://qdrant.invalid:6334");
        assert_eq!(qdrant.vector_dimension, 384);
    }

    /// `get_vision_config_from` reads only the injected lookup.
    #[test]
    fn get_vision_config_from_reads_only_the_injected_lookup() {
        let settings = Settings::default();
        let default = settings.get_vision_config_from(&|_: &str| None);
        assert_eq!(
            format!("{default:?}"),
            format!("{:?}", VisionConfig::default())
        );

        let map = std::collections::HashMap::from([
            ("APP_VISION_RETRY_MAX_RETRIES", "7"),
            ("APP_VISION_RETRY_BACKOFF_MULTIPLIER", "2.5"),
            ("APP_VISION_OPENAI_MAX_TOKENS", "1.5"),
        ]);
        let lookup = lookup_over(&map);
        let cfg = settings.get_vision_config_from(&lookup);
        assert_eq!(cfg.retry.max_retries, 7);
        assert_eq!(cfg.retry.backoff_multiplier, 2.5);
        assert_eq!(
            cfg.openai.max_tokens, default.openai.max_tokens,
            "a fractional value for an integer must not apply"
        );
    }

    /// The process-reading getter is the `_from` getter fed `process_env` (T-69-01): with a name
    /// set in neither, both agree. The garrison getter is the one this plan reads directly.
    #[test]
    fn process_getters_delegate_to_the_from_getters_with_process_env() {
        let settings = Settings::default();
        assert_eq!(
            format!("{:?}", settings.get_garrison_config()),
            format!("{:?}", settings.get_garrison_config_from(&process_env))
        );
        assert_eq!(
            format!("{:?}", settings.get_sanctum_config()),
            format!("{:?}", settings.get_sanctum_config_from(&process_env))
        );
        assert_eq!(
            format!("{:?}", settings.get_vision_config()),
            format!("{:?}", settings.get_vision_config_from(&process_env))
        );
    }

    /// DF-26: the section accessors return an overlaid COPY and never mutate `self`.
    ///
    /// The overlay itself is proven through the getters that read the injected lookup
    /// (garrison, sanctum, vision above; trace and agent_runtime since plan 69-07; web_server
    /// since plan 69-08).
    #[test]
    fn section_wrappers_return_an_overlaid_copy_and_leave_settings_untouched() {
        let map = std::collections::HashMap::from([
            ("PALADIN_TRACE_PERSIST", "true"),
            ("APP_AGENT_RUNTIME_TOKEN_BUDGET_ENABLED", "true"),
            (
                "APP_WEB_SERVER_DEV_UI_MERMAID_URL",
                "/static/mermaid.esm.min.mjs",
            ),
        ]);
        let lookup = lookup_over(&map);
        let settings = Settings::default();
        let trace = settings.get_trace_config_from(&lookup);
        assert!(trace.persist, "PALADIN_TRACE_PERSIST was not overlaid");
        let agent_runtime = settings.get_agent_runtime_config_from(&lookup);
        assert!(
            agent_runtime.token_budget.enabled,
            "APP_AGENT_RUNTIME_TOKEN_BUDGET_ENABLED was not overlaid"
        );
        let web_server = settings.get_web_server_config_from(&lookup);
        assert_eq!(
            web_server.dev_ui.mermaid_url, "/static/mermaid.esm.min.mjs",
            "APP_WEB_SERVER_DEV_UI_MERMAID_URL was not overlaid"
        );

        let defaults = Settings::default();
        assert_eq!(settings.trace, defaults.trace);
        assert_eq!(settings.agent_runtime, defaults.agent_runtime);
        assert_eq!(settings.web_server, defaults.web_server);
    }

    /// Carried from 69-10: `Settings::validate_from` threads the injected lookup into the
    /// treasurer's cadence check, so a `url_env` variable is judged through the lookup and never
    /// through the process. The variable name is unique to this test, so the process cannot hold it.
    #[test]
    fn validate_from_judges_the_cadence_url_env_through_the_injected_lookup() {
        const URL_VAR: &str = "PALADIN_TEST_SETTINGS_VALIDATE_FROM_CADENCE_URL";
        let mut settings = Settings::default();
        settings.treasurer.cadence.backend = crate::config::treasurer::CadenceBackend::Redis {
            url_env: URL_VAR.to_string(),
        };

        // Variable present only in the injected lookup: valid, and the value is never echoed.
        let set = |name: &str| (name == URL_VAR).then(|| "unused-redis-url".to_string());
        assert_eq!(settings.validate_from(&set), Ok(()));

        // Variable absent from the lookup: refused, naming the variable and nothing else.
        let err = settings
            .validate_from(&|_: &str| None)
            .expect_err("an unset url_env must be refused through the injected lookup");
        assert!(err.contains(URL_VAR), "{err}");
        assert!(!err.contains("unused-redis-url"), "{err}");
    }
}
