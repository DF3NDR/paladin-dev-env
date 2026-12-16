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
/// # Example
///
/// ```rust
/// use paladin::config::env_utils::{EnvOverridable, read_env};
///
/// #[derive(Default)]
/// struct MyConfig {
///     host: String,
///     port: u16,
/// }
///
/// impl EnvOverridable for MyConfig {
///     fn apply_env_overrides(&mut self) {
///         if let Some(v) = read_env::<String>("MY_HOST") { self.host = v; }
///         if let Some(v) = read_env::<u16>("MY_PORT")   { self.port = v; }
///     }
/// }
/// ```
pub trait EnvOverridable {
    /// Read environment variables and override the corresponding fields in place.
    fn apply_env_overrides(&mut self);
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
    use serial_test::serial;
    use std::env;

    // ── read_env::<String> ───────────────────────────────────────────────────

    #[test]
    #[serial]
    fn test_read_env_string_set() {
        unsafe { env::set_var("_TEST_STR", "hello") };
        let result: Option<String> = read_env("_TEST_STR");
        assert_eq!(result, Some("hello".to_string()));
        unsafe { env::remove_var("_TEST_STR") };
    }

    #[test]
    #[serial]
    fn test_read_env_string_unset() {
        unsafe { env::remove_var("_TEST_STR_UNSET") };
        let result: Option<String> = read_env("_TEST_STR_UNSET");
        assert_eq!(result, None);
    }

    // ── read_env::<u16> ──────────────────────────────────────────────────────

    #[test]
    #[serial]
    fn test_read_env_u16_valid() {
        unsafe { env::set_var("_TEST_U16", "8080") };
        let result: Option<u16> = read_env("_TEST_U16");
        assert_eq!(result, Some(8080u16));
        unsafe { env::remove_var("_TEST_U16") };
    }

    #[test]
    #[serial]
    fn test_read_env_u16_invalid_value() {
        unsafe { env::set_var("_TEST_U16_BAD", "not_a_number") };
        let result: Option<u16> = read_env("_TEST_U16_BAD");
        assert_eq!(result, None);
        unsafe { env::remove_var("_TEST_U16_BAD") };
    }

    #[test]
    #[serial]
    fn test_read_env_u16_overflow() {
        unsafe { env::set_var("_TEST_U16_OVF", "99999") }; // > u16::MAX
        let result: Option<u16> = read_env("_TEST_U16_OVF");
        assert_eq!(result, None);
        unsafe { env::remove_var("_TEST_U16_OVF") };
    }

    // ── read_env::<u64> ──────────────────────────────────────────────────────

    #[test]
    #[serial]
    fn test_read_env_u64_valid() {
        unsafe { env::set_var("_TEST_U64", "9999999999") };
        let result: Option<u64> = read_env("_TEST_U64");
        assert_eq!(result, Some(9_999_999_999u64));
        unsafe { env::remove_var("_TEST_U64") };
    }

    // ── read_env::<bool> ─────────────────────────────────────────────────────

    #[test]
    #[serial]
    fn test_read_env_bool_true() {
        unsafe { env::set_var("_TEST_BOOL", "true") };
        let result: Option<bool> = read_env("_TEST_BOOL");
        assert_eq!(result, Some(true));
        unsafe { env::remove_var("_TEST_BOOL") };
    }

    #[test]
    #[serial]
    fn test_read_env_bool_false() {
        unsafe { env::set_var("_TEST_BOOL_F", "false") };
        let result: Option<bool> = read_env("_TEST_BOOL_F");
        assert_eq!(result, Some(false));
        unsafe { env::remove_var("_TEST_BOOL_F") };
    }

    #[test]
    #[serial]
    fn test_read_env_bool_invalid() {
        unsafe { env::set_var("_TEST_BOOL_BAD", "yes") }; // "yes" is not a valid bool
        let result: Option<bool> = read_env("_TEST_BOOL_BAD");
        assert_eq!(result, None);
        unsafe { env::remove_var("_TEST_BOOL_BAD") };
    }

    // ── read_env for Option<String> (simulated via unset var) ────────────────

    #[test]
    #[serial]
    fn test_read_env_unset_returns_none() {
        unsafe { env::remove_var("_TEST_NEVER_SET_XYZ") };
        let result: Option<String> = read_env("_TEST_NEVER_SET_XYZ");
        assert_eq!(result, None);
    }

    // ── read_env_from (injected lookup) ──────────────────────────────────────

    /// A lookup over an in-memory map: no process-environment read, no mutation.
    fn lookup_over<'a>(
        map: &'a std::collections::HashMap<&'static str, &'static str>,
    ) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| map.get(name).map(|v| (*v).to_string())
    }

    #[test]
    fn test_read_env_from_u16_valid() {
        let map = std::collections::HashMap::from([("K", "8080")]);
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<u16>(&lookup, "K"), Some(8080u16));
    }

    /// HYG-07 precision edge: `read_env_from` parses with `FromStr` exactly as `read_env` did.
    /// An out-of-range integer, a fractional value for an integer and an empty string for any
    /// number are all `None`; nothing is truncated, rounded or saturated.
    #[test]
    fn test_read_env_from_never_truncates_rounds_or_saturates() {
        let map = std::collections::HashMap::from([
            ("OVERFLOW", "70000"),
            ("FRACTION", "1.5"),
            ("EMPTY", ""),
        ]);
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<u16>(&lookup, "OVERFLOW"), None);
        assert_eq!(read_env_from::<u32>(&lookup, "FRACTION"), None);
        assert_eq!(read_env_from::<u32>(&lookup, "EMPTY"), None);
        assert_eq!(read_env_from::<f64>(&lookup, "EMPTY"), None);
    }

    #[test]
    fn test_read_env_from_absent_is_none() {
        let map = std::collections::HashMap::new();
        let lookup = lookup_over(&map);
        assert_eq!(read_env_from::<String>(&lookup, "NOPE"), None);
    }

    // ── EnvOverridable trait integration ─────────────────────────────────────

    #[test]
    #[serial]
    fn test_env_overridable_trait_applies_override() {
        #[derive(Default)]
        struct TestConfig {
            host: String,
            port: u16,
        }

        impl EnvOverridable for TestConfig {
            fn apply_env_overrides(&mut self) {
                if let Some(v) = read_env::<String>("_TENV_HOST") {
                    self.host = v;
                }
                if let Some(v) = read_env::<u16>("_TENV_PORT") {
                    self.port = v;
                }
            }
        }

        unsafe {
            env::set_var("_TENV_HOST", "example.com");
            env::set_var("_TENV_PORT", "9090");
        }

        let mut cfg = TestConfig {
            host: "localhost".to_string(),
            port: 8080,
        };
        cfg.apply_env_overrides();

        assert_eq!(cfg.host, "example.com");
        assert_eq!(cfg.port, 9090);

        unsafe {
            env::remove_var("_TENV_HOST");
            env::remove_var("_TENV_PORT");
        }
    }

    #[test]
    #[serial]
    fn test_env_overridable_trait_no_override_when_unset() {
        #[derive(Default)]
        struct TestConfig {
            value: String,
        }

        impl EnvOverridable for TestConfig {
            fn apply_env_overrides(&mut self) {
                if let Some(v) = read_env::<String>("_TENV_ABSENT_VAR") {
                    self.value = v;
                }
            }
        }

        unsafe { env::remove_var("_TENV_ABSENT_VAR") };

        let mut cfg = TestConfig {
            value: "original".to_string(),
        };
        cfg.apply_env_overrides();

        assert_eq!(cfg.value, "original");
    }
}
