//! Shared utilities for environment-variable-based configuration overrides.
//!
//! Provides the [`EnvOverridable`] trait, the [`read_env`] / [`read_env_from`] helpers and the
//! [`EnvLookup`] type so every
//! configuration struct can apply env-var overrides through a single, consistent
//! pattern instead of duplicating the read-parse-assign logic.

/// Implemented by configuration structs that support environment variable overrides.
///
/// Each implementing struct is responsible for reading its own set of
/// environment variables and overriding its fields accordingly.  The
/// `Settings::get_*_config()` methods call this after cloning the base config
/// from the YAML file, so the returned value always reflects both the file and
/// any env overrides.
///
/// # Which method to implement
///
/// Both methods are provided and delegate to each other, so an implementor overrides **at least
/// one** of them; overriding neither recurses forever. In-repo impls override
/// [`apply_env_overrides_from`](EnvOverridable::apply_env_overrides_from), which reads through an
/// injected [`EnvLookup`] and so needs no process-environment mutation to test. An impl that
/// overrides only [`apply_env_overrides`](EnvOverridable::apply_env_overrides) keeps compiling and
/// behaving as before, but its `apply_env_overrides_from` ignores `env` and reads the process
/// environment itself.
///
/// # Example
///
/// ```rust
/// use paladin::config::env_utils::{EnvLookup, EnvOverridable, read_env_from};
/// use std::collections::HashMap;
///
/// #[derive(Default)]
/// struct MyConfig {
///     host: String,
///     port: u16,
/// }
///
/// impl EnvOverridable for MyConfig {
///     fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
///         if let Some(v) = read_env_from::<String>(env, "MY_HOST") { self.host = v; }
///         if let Some(v) = read_env_from::<u16>(env, "MY_PORT")   { self.port = v; }
///     }
/// }
///
/// let vars = HashMap::from([("MY_HOST", "example.com"), ("MY_PORT", "9090")]);
/// let lookup = |name: &str| vars.get(name).map(|v| (*v).to_string());
///
/// let mut cfg = MyConfig { host: "localhost".to_string(), port: 8080 };
/// cfg.apply_env_overrides_from(&lookup);
/// assert_eq!(cfg.host, "example.com");
/// assert_eq!(cfg.port, 9090);
/// ```
///
/// An impl written before the lookup existed, overriding only `apply_env_overrides`, still
/// compiles; its `apply_env_overrides_from` calls `apply_env_overrides` and ignores `env`:
///
/// ```rust
/// use paladin::config::env_utils::{EnvOverridable, read_env};
///
/// #[derive(Default)]
/// struct OldStyle {
///     host: String,
/// }
///
/// impl EnvOverridable for OldStyle {
///     fn apply_env_overrides(&mut self) {
///         if let Some(v) = read_env::<String>("PALADIN_DOC_TEST_NEVER_SET_HOST") {
///             self.host = v;
///         }
///     }
/// }
///
/// let mut cfg = OldStyle { host: "localhost".to_string() };
/// // The injected map is ignored: this impl only knows the process environment.
/// cfg.apply_env_overrides_from(&|_: &str| Some("ignored".to_string()));
/// assert_eq!(cfg.host, "localhost");
/// ```
pub trait EnvOverridable {
    /// Read the process environment and override the corresponding fields in place.
    ///
    /// The provided body delegates to
    /// [`apply_env_overrides_from`](EnvOverridable::apply_env_overrides_from) with
    /// [`process_env`].
    fn apply_env_overrides(&mut self) {
        self.apply_env_overrides_from(&process_env);
    }

    /// Read variables through `env` and override the corresponding fields in place.
    ///
    /// The provided body delegates to
    /// [`apply_env_overrides`](EnvOverridable::apply_env_overrides) and ignores `env`, which keeps
    /// impls that predate the lookup working. Override this method to honour `env`.
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        let _ = env;
        self.apply_env_overrides();
    }
}

/// How a configuration overlay looks an environment variable up: [`process_env`] in production,
/// a closure over a map in tests (`std::env::set_var` is `unsafe` under edition 2024 and shared by
/// every thread, so tests inject a lookup instead of mutating the process).
///
/// # Examples
///
/// ```rust
/// use paladin::config::env_utils::EnvLookup;
/// use std::collections::HashMap;
///
/// let vars = HashMap::from([("APP_PORT", "8080")]);
/// let lookup = |name: &str| vars.get(name).map(|v| (*v).to_string());
/// let env: EnvLookup<'_> = &lookup;
/// assert_eq!(env("APP_PORT"), Some("8080".to_string()));
/// assert_eq!(env("APP_HOST"), None);
/// ```
pub type EnvLookup<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The process environment, as an [`EnvLookup`].
///
/// Returns `None` when the variable is absent or is not valid Unicode.
///
/// # Examples
///
/// ```rust
/// use paladin::config::env_utils::process_env;
///
/// // A name no environment carries.
/// assert_eq!(process_env("PALADIN_DOC_TEST_NEVER_SET_VARIABLE"), None);
/// ```
pub fn process_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Read an environment variable and parse it to type `T`.
///
/// Returns `Some(value)` when the variable is set **and** parseable as `T`.
/// Returns `None` when the variable is absent or cannot be parsed (the error is
/// silently swallowed — callers should fall back to the field's existing value).
///
/// Equivalent to [`read_env_from`] with [`process_env`].
///
/// # Examples
///
/// ```rust
/// use paladin::config::env_utils::read_env;
///
/// // Will return None if APP_PORT is not set or not a valid u16.
/// let port: Option<u16> = read_env("APP_PORT");
/// ```
pub fn read_env<T: std::str::FromStr>(var_name: &str) -> Option<T> {
    read_env_from(&process_env, var_name)
}

/// Read a variable through `env` and parse it to type `T`.
///
/// Parses with [`FromStr`](std::str::FromStr) and nothing else: an out-of-range integer (`70000`
/// for a `u16`), a fractional value for an integer (`1.5` for a `u32`) and an empty string for any
/// number all yield `None`, so the caller leaves the field unchanged. Nothing is truncated,
/// rounded or saturated.
///
/// # Examples
///
/// ```rust
/// use paladin::config::env_utils::read_env_from;
/// use std::collections::HashMap;
///
/// let vars = HashMap::from([("PORT", "8080"), ("BAD_PORT", "70000")]);
/// let lookup = |name: &str| vars.get(name).map(|v| (*v).to_string());
///
/// assert_eq!(read_env_from::<u16>(&lookup, "PORT"), Some(8080));
/// assert_eq!(read_env_from::<u16>(&lookup, "BAD_PORT"), None);
/// assert_eq!(read_env_from::<u16>(&lookup, "ABSENT"), None);
/// ```
pub fn read_env_from<T: std::str::FromStr>(env: EnvLookup<'_>, name: &str) -> Option<T> {
    env(name)?.parse::<T>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// A lookup over an in-memory map: no process-environment read, no mutation.
    fn lookup_over<'a>(
        map: &'a HashMap<&'static str, &'static str>,
    ) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| map.get(name).map(|v| (*v).to_string())
    }

    // ── read_env::<String> (process lookup; names no environment carries) ────

    #[test]
    fn test_read_env_unset_returns_none() {
        let result: Option<String> = read_env("_TEST_NEVER_SET_XYZ");
        assert_eq!(result, None);
    }

    #[test]
    fn test_process_env_unset_returns_none() {
        assert_eq!(process_env("_TEST_PROCESS_ENV_NEVER_SET_XYZ"), None);
    }

    // ── read_env_from::<String> ──────────────────────────────────────────────

    #[test]
    fn test_read_env_string_set() {
        let map = HashMap::from([("_TEST_STR", "hello")]);
        let lookup = lookup_over(&map);
        let result: Option<String> = read_env_from(&lookup, "_TEST_STR");
        assert_eq!(result, Some("hello".to_string()));
    }

    #[test]
    fn test_read_env_string_unset() {
        let map = HashMap::new();
        let lookup = lookup_over(&map);
        let result: Option<String> = read_env_from(&lookup, "_TEST_STR_UNSET");
        assert_eq!(result, None);
    }

    // ── read_env_from::<u16> ─────────────────────────────────────────────────

    #[test]
    fn test_read_env_u16_valid() {
        let map = HashMap::from([("_TEST_U16", "8080")]);
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<u16>(&lookup, "_TEST_U16"), Some(8080u16));
    }

    #[test]
    fn test_read_env_u16_invalid_value() {
        let map = HashMap::from([("_TEST_U16_BAD", "not_a_number")]);
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<u16>(&lookup, "_TEST_U16_BAD"), None);
    }

    #[test]
    fn test_read_env_u16_overflow() {
        let map = HashMap::from([("_TEST_U16_OVF", "99999")]); // > u16::MAX
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<u16>(&lookup, "_TEST_U16_OVF"), None);
    }

    // ── read_env_from::<u64> ─────────────────────────────────────────────────

    #[test]
    fn test_read_env_u64_valid() {
        let map = HashMap::from([("_TEST_U64", "9999999999")]);
        let lookup = lookup_over(&map);
        assert_eq!(
            read_env_from::<u64>(&lookup, "_TEST_U64"),
            Some(9_999_999_999u64)
        );
    }

    // ── read_env_from::<bool> ────────────────────────────────────────────────

    #[test]
    fn test_read_env_bool_true() {
        let map = HashMap::from([("_TEST_BOOL", "true")]);
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<bool>(&lookup, "_TEST_BOOL"), Some(true));
    }

    #[test]
    fn test_read_env_bool_false() {
        let map = HashMap::from([("_TEST_BOOL_F", "false")]);
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<bool>(&lookup, "_TEST_BOOL_F"), Some(false));
    }

    #[test]
    fn test_read_env_bool_invalid() {
        let map = HashMap::from([("_TEST_BOOL_BAD", "yes")]); // "yes" is not a valid bool
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<bool>(&lookup, "_TEST_BOOL_BAD"), None);
    }

    // ── read_env_from (injected lookup) ──────────────────────────────────────

    #[test]
    fn test_read_env_from_u16_valid() {
        let map = HashMap::from([("K", "8080")]);
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<u16>(&lookup, "K"), Some(8080u16));
    }

    /// HYG-07 precision edge: `read_env_from` parses with `FromStr` exactly as `read_env` did.
    /// An out-of-range integer, a fractional value for an integer and an empty string for any
    /// number are all `None`; nothing is truncated, rounded or saturated.
    #[test]
    fn test_read_env_from_never_truncates_rounds_or_saturates() {
        let map = HashMap::from([("OVERFLOW", "70000"), ("FRACTION", "1.5"), ("EMPTY", "")]);
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<u16>(&lookup, "OVERFLOW"), None);
        assert_eq!(read_env_from::<u32>(&lookup, "FRACTION"), None);
        assert_eq!(read_env_from::<u32>(&lookup, "EMPTY"), None);
        assert_eq!(read_env_from::<f64>(&lookup, "EMPTY"), None);
    }

    #[test]
    fn test_read_env_from_absent_is_none() {
        let map = HashMap::new();
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<String>(&lookup, "NOPE"), None);
    }

    // ── EnvOverridable trait integration ─────────────────────────────────────

    #[derive(Default)]
    struct FromStyle {
        host: String,
        port: u16,
    }

    impl EnvOverridable for FromStyle {
        fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
            if let Some(v) = read_env_from::<String>(env, "_TENV_HOST") {
                self.host = v;
            }
            if let Some(v) = read_env_from::<u16>(env, "_TENV_PORT") {
                self.port = v;
            }
        }
    }

    #[test]
    fn test_env_overridable_from_applies_override() {
        let map = HashMap::from([("_TENV_HOST", "example.com"), ("_TENV_PORT", "9090")]);
        let lookup = lookup_over(&map);
        let mut cfg = FromStyle {
            host: "localhost".to_string(),
            port: 8080,
        };
        cfg.apply_env_overrides_from(&lookup);

        assert_eq!(cfg.host, "example.com");
        assert_eq!(cfg.port, 9090);
    }

    #[test]
    fn test_env_overridable_from_no_override_when_unset() {
        let map = HashMap::new();
        let lookup = lookup_over(&map);
        let mut cfg = FromStyle {
            host: "localhost".to_string(),
            port: 8080,
        };
        cfg.apply_env_overrides_from(&lookup);

        assert_eq!(cfg.host, "localhost");
        assert_eq!(cfg.port, 8080);
    }

    /// `apply_env_overrides()` on a `_from`-only impl reaches it through the process lookup;
    /// the names are ones no environment carries, so the fields stay unchanged.
    #[test]
    fn test_apply_env_overrides_reaches_the_from_impl_with_the_process_lookup() {
        let mut cfg = FromStyle {
            host: "localhost".to_string(),
            port: 8080,
        };
        cfg.apply_env_overrides();

        assert_eq!(cfg.host, "localhost");
        assert_eq!(cfg.port, 8080);
    }

    #[derive(Default)]
    struct OldStyle {
        value: String,
    }

    impl EnvOverridable for OldStyle {
        fn apply_env_overrides(&mut self) {
            if let Some(v) = read_env::<String>("_TENV_ABSENT_VAR") {
                self.value = v;
            }
        }
    }

    /// An impl overriding only `apply_env_overrides` still compiles, and its `_from` default
    /// calls it while ignoring the injected map.
    #[test]
    fn test_old_style_impl_from_default_calls_apply_env_overrides_and_ignores_env() {
        let map = HashMap::from([("_TENV_ABSENT_VAR", "from-the-map")]);
        let lookup = lookup_over(&map);
        let mut cfg = OldStyle {
            value: "original".to_string(),
        };
        cfg.apply_env_overrides_from(&lookup);

        assert_eq!(cfg.value, "original");
    }
}
