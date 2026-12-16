//! Configuration for a durable Waypoint storage backend (HITL-05, D-26,
//! X-09).
//!
//! Mirrors [`crate::config::waypoint_retention::WaypointRetentionConfig`]'s
//! shape field-for-field (`Default` + `validate()` + `EnvOverridable`).
//! Defaults to [`WaypointStoreBackend::Disabled`], so a v0.9 deployment
//! that never mentions this struct boots v0.10 with no waypoint backend
//! wired at all -- X-09's "new subsystems are disabled by default"
//! requirement. This default is load-bearing beyond configuration hygiene:
//! it is what makes every thread route in a later plan answer `501
//! not_implemented` (D-24) until an operator deliberately sets a backend,
//! following the same code-configured, off-by-default precedent Phase 23's
//! D-26 established.
//!
//! `Settings` (`src/config/settings.rs`, all-pub, not `#[non_exhaustive]`)
//! is never touched by this struct, following the Phase 22/23/24 precedent
//! (`EngineConfig`, `WaypointRetentionConfig`).

use serde::{Deserialize, Serialize};

use crate::config::env_utils::{EnvLookup, EnvOverridable, process_env, read_env_from};

/// Which durable Waypoint backend (if any) `paladin-server` wires (D-26).
///
/// The `postgres` variant carries the NAME of the environment variable
/// holding the connection url -- never the url itself -- so a connection
/// string (which may embed a password) never lands in a serialised config
/// payload or a `Debug`/log line of this struct. [`WaypointStoreConfig::validate`]
/// resolves the named variable at startup without ever storing its value on
/// this type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "backend", rename_all = "snake_case")]
pub enum WaypointStoreBackend {
    /// No durable Waypoint backend is wired (the default).
    Disabled,
    /// A SQLite-backed store at `path`.
    Sqlite {
        /// The SQLite database file path (or connection url, e.g.
        /// `sqlite://./data/waypoints.db`).
        path: String,
    },
    /// A Postgres-backed store, whose connection url is read at startup
    /// from the environment variable named `url_env`.
    Postgres {
        /// The NAME of the environment variable holding the Postgres
        /// connection url -- not the url itself.
        url_env: String,
    },
}

/// Configuration for a durable Waypoint storage backend (HITL-05, D-26,
/// X-09). See the module-level documentation for the disabled-by-default
/// contract and why `postgres` never carries a connection string inline.
///
/// # Examples
///
/// ```
/// use paladin::config::waypoint_store::{WaypointStoreBackend, WaypointStoreConfig};
///
/// let config = WaypointStoreConfig::default();
/// assert_eq!(config.backend, WaypointStoreBackend::Disabled);
/// assert!(config.validate().is_ok());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaypointStoreConfig {
    /// The backend to wire, if any. Defaults to
    /// [`WaypointStoreBackend::Disabled`].
    pub backend: WaypointStoreBackend,
}

// A manual impl (not #[derive(Default)]), colocated with `validate()`'s own
// checks, mirroring `WaypointRetentionConfig`'s and `EngineConfig`'s
// convention: the disabled-by-default contract is stated in code, not left
// implicit in a derive.
impl Default for WaypointStoreConfig {
    fn default() -> Self {
        Self {
            backend: WaypointStoreBackend::Disabled,
        }
    }
}

impl WaypointStoreConfig {
    /// Validates the waypoint store configuration.
    ///
    /// - [`WaypointStoreBackend::Disabled`] is always valid.
    /// - [`WaypointStoreBackend::Sqlite`] requires a non-empty `path`.
    /// - [`WaypointStoreBackend::Postgres`] requires a non-empty `url_env`
    ///   name, AND that the environment variable it names is currently set
    ///   -- an unresolvable env-var name is rejected here, at configuration
    ///   validation time, rather than surfacing later as an opaque
    ///   connection failure.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin::config::waypoint_store::{WaypointStoreBackend, WaypointStoreConfig};
    ///
    /// let mut config = WaypointStoreConfig::default();
    /// assert!(config.validate().is_ok());
    ///
    /// config.backend = WaypointStoreBackend::Sqlite { path: String::new() };
    /// assert!(config.validate().is_err());
    /// ```
    pub fn validate(&self) -> Result<(), String> {
        self.validate_from(&process_env)
    }

    /// Validates the waypoint store configuration, resolving the variable a
    /// postgres backend names through `env` instead of the process
    /// environment. [`validate`](Self::validate) is this with [`process_env`].
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin::config::waypoint_store::{WaypointStoreBackend, WaypointStoreConfig};
    ///
    /// let config = WaypointStoreConfig {
    ///     backend: WaypointStoreBackend::Postgres { url_env: "WAYPOINT_DATABASE_URL".to_string() },
    /// };
    /// assert!(config.validate_from(&|_: &str| None).is_err());
    /// assert!(config
    ///     .validate_from(&|_: &str| Some("postgres://example/db".to_string()))
    ///     .is_ok());
    /// ```
    pub fn validate_from(&self, env: EnvLookup<'_>) -> Result<(), String> {
        match &self.backend {
            WaypointStoreBackend::Disabled => Ok(()),
            WaypointStoreBackend::Sqlite { path } => {
                if path.trim().is_empty() {
                    return Err(
                        "waypoint store sqlite backend requires a non-empty path".to_string()
                    );
                }
                Ok(())
            }
            WaypointStoreBackend::Postgres { url_env } => {
                if url_env.trim().is_empty() {
                    return Err(
                        "waypoint store postgres backend requires a non-empty url_env name"
                            .to_string(),
                    );
                }
                if env(url_env).is_none() {
                    return Err(format!(
                        "waypoint store postgres backend names env var '{url_env}', which is not \
                         set"
                    ));
                }
                Ok(())
            }
        }
    }
}

impl EnvOverridable for WaypointStoreConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<String>(env, "APP_WAYPOINT_STORE_BACKEND") {
            match v.to_ascii_lowercase().as_str() {
                "disabled" => self.backend = WaypointStoreBackend::Disabled,
                "sqlite" => {
                    let path = match &self.backend {
                        WaypointStoreBackend::Sqlite { path } => path.clone(),
                        _ => String::new(),
                    };
                    self.backend = WaypointStoreBackend::Sqlite { path };
                }
                "postgres" => {
                    let url_env = match &self.backend {
                        WaypointStoreBackend::Postgres { url_env } => url_env.clone(),
                        _ => String::new(),
                    };
                    self.backend = WaypointStoreBackend::Postgres { url_env };
                }
                // Unparseable: leave the field at its prior value, matching
                // read_env's own silently-swallowed-parse-error contract.
                _ => {}
            }
        }
        if let Some(v) = read_env_from::<String>(env, "APP_WAYPOINT_STORE_SQLITE_PATH")
            && let WaypointStoreBackend::Sqlite { path } = &mut self.backend
        {
            *path = v;
        }
        if let Some(v) = read_env_from::<String>(env, "APP_WAYPOINT_STORE_POSTGRES_URL_ENV")
            && let WaypointStoreBackend::Postgres { url_env } = &mut self.backend
        {
            *url_env = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Applies the overlay to `config` through a lookup over `vars` only.
    fn overlay(config: &mut WaypointStoreConfig, vars: &[(&str, &str)]) {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        config.apply_env_overrides_from(&|name: &str| map.get(name).cloned());
    }

    /// Test 1: the default backend is disabled.
    #[test]
    fn waypoint_store_config_defaults_to_disabled() {
        let config = WaypointStoreConfig::default();
        assert_eq!(config.backend, WaypointStoreBackend::Disabled);
        assert!(config.validate().is_ok());
    }

    /// Test 2: the `APP_`-prefixed env vars select the sqlite and postgres
    /// backends and supply their parameters.
    #[test]
    fn waypoint_store_config_reads_env_overrides() {
        let mut config = WaypointStoreConfig::default();
        overlay(
            &mut config,
            &[
                ("APP_WAYPOINT_STORE_BACKEND", "sqlite"),
                ("APP_WAYPOINT_STORE_SQLITE_PATH", "sqlite://./data/wp.db"),
            ],
        );
        assert_eq!(
            config.backend,
            WaypointStoreBackend::Sqlite {
                path: "sqlite://./data/wp.db".to_string()
            }
        );

        let mut config = WaypointStoreConfig::default();
        overlay(
            &mut config,
            &[
                ("APP_WAYPOINT_STORE_BACKEND", "postgres"),
                (
                    "APP_WAYPOINT_STORE_POSTGRES_URL_ENV",
                    "WAYPOINT_DATABASE_URL",
                ),
            ],
        );
        assert_eq!(
            config.backend,
            WaypointStoreBackend::Postgres {
                url_env: "WAYPOINT_DATABASE_URL".to_string()
            }
        );

        let mut config = WaypointStoreConfig {
            backend: WaypointStoreBackend::Sqlite {
                path: "x".to_string(),
            },
        };
        overlay(&mut config, &[("APP_WAYPOINT_STORE_BACKEND", "disabled")]);
        assert_eq!(config.backend, WaypointStoreBackend::Disabled);
    }

    /// An empty lookup leaves the default, an unknown backend name leaves the prior value, and
    /// path / url-env variables apply only to their own backend.
    #[test]
    fn empty_lookup_unknown_backend_and_foreign_parameters_leave_the_prior_value() {
        let mut config = WaypointStoreConfig::default();
        overlay(&mut config, &[]);
        assert_eq!(config.backend, WaypointStoreBackend::Disabled);

        overlay(&mut config, &[("APP_WAYPOINT_STORE_BACKEND", "cassandra")]);
        assert_eq!(config.backend, WaypointStoreBackend::Disabled);

        overlay(
            &mut config,
            &[
                ("APP_WAYPOINT_STORE_SQLITE_PATH", "ignored.db"),
                ("APP_WAYPOINT_STORE_POSTGRES_URL_ENV", "IGNORED_URL"),
            ],
        );
        assert_eq!(config.backend, WaypointStoreBackend::Disabled);
    }

    /// Test 3: a sqlite backend with an empty path and a postgres backend
    /// with an unset url env name are rejected by `validate_from`.
    #[test]
    fn waypoint_store_config_validates_backend_parameters() {
        let none = |_: &str| None;
        let config = WaypointStoreConfig {
            backend: WaypointStoreBackend::Sqlite {
                path: String::new(),
            },
        };
        assert!(config.validate_from(&none).unwrap_err().contains("path"));

        let config = WaypointStoreConfig {
            backend: WaypointStoreBackend::Postgres {
                url_env: String::new(),
            },
        };
        assert!(config.validate_from(&none).unwrap_err().contains("url_env"));

        // A NAMED but unset env var is also rejected.
        let absent_name = "APP_WAYPOINT_STORE_TEST_UNSET_VAR";
        let config = WaypointStoreConfig {
            backend: WaypointStoreBackend::Postgres {
                url_env: absent_name.to_string(),
            },
        };
        let err = config.validate_from(&none).unwrap_err();
        assert!(err.contains(absent_name));

        // Once the named var is actually set, validation passes.
        let set = |name: &str| (name == absent_name).then(|| "postgres://example/db".to_string());
        assert!(config.validate_from(&set).is_ok());
    }

    /// Test 4: the postgres variant names the env var holding the
    /// connection url rather than carrying the url itself.
    #[test]
    fn waypoint_store_config_postgres_reads_url_from_env_name_not_inline() {
        let config = WaypointStoreConfig {
            backend: WaypointStoreBackend::Postgres {
                url_env: "WAYPOINT_DATABASE_URL".to_string(),
            },
        };
        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("WAYPOINT_DATABASE_URL"));
        // The struct has no field a connection string (containing a
        // password, e.g. postgres://user:pass@host/db) could ever be
        // written into -- only the referring env var's NAME is stored.
        assert!(!json.contains("postgres://"));
    }
}
