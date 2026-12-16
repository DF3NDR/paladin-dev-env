//! HYG-02 / HYG-04 (Phase 69, plan 69-15, D-04): every shipped config boots clean under the
//! placeholder refusals.
//!
//! Phase 54 made the server refuse an unexpanded `${...}` in `http.auth.api_keys`, and Phase 69
//! (plan 69-10) added the same refusal for the Treasurer webhook secret. A shipped config that
//! carried such a placeholder would therefore refuse to boot for an operator who copied it.
//! This test loads each shipped configuration through the loader the binaries use,
//! `Settings::load_from_file`, runs the real validation with an EMPTY environment map (no
//! process variable is read, set or removed), and asserts that none of them is refused as an
//! unexpanded placeholder.
//!
//! Covered files:
//!
//! - `config.example.yml`
//! - the `config.yml` embedded in `k8s/server/secret.yaml.example` (the API Secret)
//! - the `config.yml` embedded in `k8s/server/worker-secret.yaml.example` (the worker Secret,
//!   which has no `http.auth` block and boots only under the worker role, plan 69-06)
//! - `scripts/sdk-smoke/smoke-config.yml`
//! - `tests/fixtures/config/config.example.full.yml`
//!
//! Excluded: `tests/fixtures/config/v0.9.0-config.example.yml`, and the other `v0.9.0-*`
//! fixture. It is a frozen copy of the v0.9.0 example that carries `${PALADIN_API_KEY_*}`
//! placeholders in `http.auth.api_keys` on purpose, and the Phase 54 refusal (D-01) already
//! rejects it. It documents what an old config looked like; it is not something an operator
//! is told to deploy.
//!
//! Two shipped templates ship empty keys by design and fail only with their documented class:
//! the API Secret example refuses with `'key' must not be empty`, and `config.example.yml`
//! enables auth with no credential source (the server refuses that with its own
//! "no credentials configured" message, which lives in the binary; this test pins the
//! precondition: auth enabled, no keys, no bearer token).
//!
//! The red-first case: for each of the five configs a temp copy gets a planted
//! `treasurer.allowance.webhook.secret: "${X}"`; the same check must then fire, so a check that
//! cannot fire proves nothing.
//!
//! No credential appears in a failure message: only the configuration label and the refusal
//! text, which never carries a secret value.
//!
//! ```bash
//! cargo test -p paladin-ai --test shipped_config_boot_test
//! ```

use std::path::PathBuf;

use paladin::config::Settings;
use serde_yaml::{Mapping, Value};

/// How a shipped config is expected to behave under validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expect {
    /// `http.auth` validates and the whole `Settings` validates.
    Clean,
    /// `http.auth.validate()` fails with exactly the documented empty-key class.
    EmptyKeysRefused,
    /// Auth is enabled with no credential source (the binary's documented refusal precondition).
    AuthEnabledNoCredentials,
    /// There is no `http` block at all: a worker-role config.
    NoHttpBlock,
}

/// One shipped configuration: a label, the YAML text of its `config.yml`, and what to expect.
struct Shipped {
    label: &'static str,
    text: String,
    expect: Expect,
}

fn repo_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(repo_path(relative))
        .unwrap_or_else(|e| panic!("{relative} should be readable: {e}"))
}

/// `stringData["config.yml"]` of a Kubernetes Secret manifest.
fn secret_config_yml(relative: &str) -> String {
    let manifest: Value = serde_yaml::from_str(&read(relative))
        .unwrap_or_else(|e| panic!("{relative} should parse as YAML: {e}"));
    manifest
        .get("stringData")
        .and_then(|data| data.get("config.yml"))
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("{relative} should hold stringData[\"config.yml\"]"))
        .to_string()
}

fn shipped_configs() -> Vec<Shipped> {
    vec![
        Shipped {
            label: "config.example.yml",
            text: read("config.example.yml"),
            expect: Expect::AuthEnabledNoCredentials,
        },
        Shipped {
            label: "k8s/server/secret.yaml.example (config.yml)",
            text: secret_config_yml("k8s/server/secret.yaml.example"),
            expect: Expect::EmptyKeysRefused,
        },
        Shipped {
            label: "k8s/server/worker-secret.yaml.example (config.yml)",
            text: secret_config_yml("k8s/server/worker-secret.yaml.example"),
            expect: Expect::NoHttpBlock,
        },
        Shipped {
            label: "scripts/sdk-smoke/smoke-config.yml",
            text: read("scripts/sdk-smoke/smoke-config.yml"),
            expect: Expect::Clean,
        },
        Shipped {
            label: "tests/fixtures/config/config.example.full.yml",
            text: read("tests/fixtures/config/config.example.full.yml"),
            expect: Expect::Clean,
        },
    ]
}

/// Load `text` through `Settings::load_from_file` from a temp `.yml` file.
fn load(label: &str, text: &str) -> Settings {
    let dir = tempfile::tempdir().expect("a temp directory");
    let path = dir.path().join("config.yml");
    std::fs::write(&path, text).expect("the temp config should be writable");
    Settings::load_from_file(path.to_str().expect("a UTF-8 temp path"))
        .unwrap_or_else(|e| panic!("Settings::load_from_file rejected {label}: {e}"))
}

/// The `http.auth` section of a loaded config (the default, enabled and empty, when absent).
fn auth_of(settings: &Settings) -> paladin::config::agents::AuthConfig {
    settings
        .http
        .as_ref()
        .map(|http| http.auth.clone())
        .unwrap_or_default()
}

/// Every refusal the real validation produces for `settings`, with an empty environment.
fn refusals(settings: &Settings) -> Vec<String> {
    let mut out = Vec::new();
    if let Err(message) = auth_of(settings).validate() {
        out.push(message);
    }
    if let Err(message) = settings.validate_from(&|_| None) {
        out.push(message);
    }
    out
}

#[test]
fn every_shipped_config_loads_and_is_never_refused_as_an_unexpanded_placeholder() {
    for shipped in shipped_configs() {
        let settings = load(shipped.label, &shipped.text);
        for message in refusals(&settings) {
            assert!(
                !message.contains("unexpanded"),
                "{} is refused as an unexpanded placeholder: {message}",
                shipped.label
            );
        }
    }
}

#[test]
fn clean_configs_validate_in_full() {
    for shipped in shipped_configs()
        .into_iter()
        .filter(|s| s.expect == Expect::Clean)
    {
        let settings = load(shipped.label, &shipped.text);
        assert_eq!(
            refusals(&settings),
            Vec::<String>::new(),
            "{} should boot clean",
            shipped.label
        );
    }
}

#[test]
fn the_api_secret_example_fails_only_with_its_documented_empty_key_class() {
    let shipped = shipped_configs()
        .into_iter()
        .find(|s| s.expect == Expect::EmptyKeysRefused)
        .expect("the API Secret example is in the table");
    let settings = load(shipped.label, &shipped.text);

    let auth_error = auth_of(&settings)
        .validate()
        .expect_err("an unfilled template must refuse boot");
    assert!(
        auth_error.contains("must not be empty"),
        "the refusal is the empty-key class: {auth_error}"
    );
    // Everything outside http.auth is clean, so the empty keys are the ONLY thing to fill in.
    settings
        .validate_from(&|_| None)
        .unwrap_or_else(|e| panic!("{} fails for another reason: {e}", shipped.label));
}

#[test]
fn config_example_yml_enables_auth_with_no_credentials_and_nothing_else_is_wrong() {
    let shipped = shipped_configs()
        .into_iter()
        .find(|s| s.expect == Expect::AuthEnabledNoCredentials)
        .expect("config.example.yml is in the table");
    let settings = load(shipped.label, &shipped.text);
    let auth = auth_of(&settings);

    // The documented precondition of the binary's "no credentials configured" refusal.
    assert!(auth.enabled, "auth stays enabled by default");
    assert!(
        auth.api_keys.is_empty(),
        "the example configures no API key"
    );
    assert!(
        !auth.bearer_token.enabled,
        "the example enables no bearer token"
    );
    assert_eq!(auth.validate(), Ok(()));
    settings
        .validate_from(&|_| None)
        .unwrap_or_else(|e| panic!("{} fails for another reason: {e}", shipped.label));
}

#[test]
fn the_worker_secret_example_has_no_http_auth_block_and_validates() {
    let shipped = shipped_configs()
        .into_iter()
        .find(|s| s.expect == Expect::NoHttpBlock)
        .expect("the worker Secret example is in the table");

    // Structural check on the raw text: not even `http.auth.enabled: false` is allowed (D-06).
    let raw: Value = serde_yaml::from_str(&shipped.text).expect("the worker config parses");
    assert!(
        raw.get("http").and_then(|http| http.get("auth")).is_none(),
        "the worker example must carry no http.auth block"
    );

    let settings = load(shipped.label, &shipped.text);
    assert!(
        settings.http.is_none(),
        "the worker example has no http block at all"
    );
    assert_eq!(
        refusals(&settings),
        Vec::<String>::new(),
        "the worker example should validate (it boots under PALADIN_SERVER_ROLE=worker)"
    );
    settings
        .get_treasurer_config_from(&|_| None)
        .validate_from(&|_| None)
        .unwrap_or_else(|e| panic!("the worker Treasurer config should validate: {e}"));
}

// ── red-first: the placeholder check can fire ────────────────────────────────

/// The child mapping `key` of `map`, created (or replaced, if not a mapping) when absent.
fn child<'a>(map: &'a mut Mapping, key: &str) -> &'a mut Mapping {
    let key = Value::String(key.to_string());
    if !matches!(map.get(&key), Some(Value::Mapping(_))) {
        map.insert(key.clone(), Value::Mapping(Mapping::new()));
    }
    match map.get_mut(&key) {
        Some(Value::Mapping(inner)) => inner,
        _ => unreachable!("the key was just inserted as a mapping"),
    }
}

/// `text` with `treasurer.allowance.webhook` set to a URL and the placeholder secret `${X}`.
fn with_planted_webhook_placeholder(text: &str) -> String {
    let mut doc: Value = serde_yaml::from_str(text).expect("the config parses");
    let root = doc.as_mapping_mut().expect("the config is a mapping");
    let webhook = child(child(child(root, "treasurer"), "allowance"), "webhook");
    webhook.insert(
        Value::String("url".into()),
        Value::String("https://ops.example.com/paladin-allowance".into()),
    );
    webhook.insert(Value::String("secret".into()), Value::String("${X}".into()));
    serde_yaml::to_string(&doc).expect("the planted config serialises")
}

#[test]
fn a_planted_placeholder_webhook_secret_is_refused_in_a_copy_of_every_shipped_config() {
    for shipped in shipped_configs() {
        let planted = with_planted_webhook_placeholder(&shipped.text);
        let settings = load(shipped.label, &planted);
        let message = settings
            .validate_from(&|_| None)
            .expect_err("a planted ${X} webhook secret must be refused");
        assert!(
            message.contains("unexpanded")
                && message.contains("treasurer.allowance.webhook.secret"),
            "{}: the refusal is the placeholder class: {message}",
            shipped.label
        );
        assert!(
            !message.contains("${X}"),
            "{}: the refusal must not echo the value: {message}",
            shipped.label
        );
    }
}

#[test]
fn the_same_planted_copy_is_not_refused_when_the_secret_is_a_literal() {
    // Control: the refusal is about `${`, not about the planting itself.
    for shipped in shipped_configs() {
        let planted = with_planted_webhook_placeholder(&shipped.text)
            .replace("${X}", "literal-value-not-a-secret");
        let settings = load(shipped.label, &planted);
        let outcome = settings.validate_from(&|_| None);
        if let Err(message) = outcome {
            assert!(
                !message.contains("unexpanded"),
                "{}: a literal secret is not a placeholder: {message}",
                shipped.label
            );
        }
    }
}
