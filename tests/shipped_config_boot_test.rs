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
//! # The Docker test image
//!
//! The test stage of `docker/testserver/Dockerfile` copies neither `k8s/` nor `scripts/`
//! (`.dockerignore` excludes `k8s/` as well), so that image lacks three of the five files: both
//! `k8s/server/*.example` Secrets and `scripts/sdk-smoke/smoke-config.yml`. Only a tree shaped
//! like that image (no `docs/`, `notes/`, `k8s/` or `.github/`) may leave those three out, and
//! each one left out is reported with its full path. A checkout that lost any of the five still
//! fails, and so does an image-shaped tree that lost a file the image carries. The full table is
//! enforced by the runs on a checkout (the `coverage` CI job).
//!
//! ```bash
//! cargo test -p paladin-ai --test shipped_config_boot_test
//! ```

use std::path::Path;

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

/// The directories `.dockerignore` keeps out of the Docker test image's build context that this
/// repository also has: the same rule as `tests/entity_rename_guard.rs`. The test stage of
/// `docker/testserver/Dockerfile` copies none of them either.
const DOCKER_EXCLUDED_DIRS: [&str; 4] = ["docs", "notes", "k8s", ".github"];

/// The shipped files the Docker test image does not carry: the test stage of
/// `docker/testserver/Dockerfile` copies neither `k8s/` nor `scripts/`, and `.dockerignore`
/// excludes `k8s/`. A file the image does carry never belongs here.
const NOT_IN_DOCKER_IMAGE: [&str; 3] = [
    "k8s/server/secret.yaml.example",
    "k8s/server/worker-secret.yaml.example",
    "scripts/sdk-smoke/smoke-config.yml",
];

/// `true` when `root` holds none of [`DOCKER_EXCLUDED_DIRS`]: the shape of the Docker test image
/// (`docker/testserver/Dockerfile` test stage, `.dockerignore`).
fn is_docker_build_context(root: &Path) -> bool {
    DOCKER_EXCLUDED_DIRS
        .iter()
        .all(|directory| !root.join(directory).exists())
}

fn read(root: &Path, relative: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(relative))
        .map_err(|e| format!("{relative} should be readable: {e}"))
}

/// `stringData["config.yml"]` of a Kubernetes Secret manifest.
fn secret_config_yml(root: &Path, relative: &str) -> Result<String, String> {
    let manifest: Value = serde_yaml::from_str(&read(root, relative)?)
        .map_err(|e| format!("{relative} should parse as YAML: {e}"))?;
    manifest
        .get("stringData")
        .and_then(|data| data.get("config.yml"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("{relative} should hold stringData[\"config.yml\"]"))
}

/// How one row of the table gets the YAML text of its `config.yml`.
type Loader = fn(&Path, &str) -> Result<String, String>;

/// The shipped-config table as found under `root`, or why a row cannot be read.
///
/// A row is left out, with a notice, only when `root` has the Docker test image's shape, the
/// file is one of [`NOT_IN_DOCKER_IMAGE`], and it is absent.
fn shipped_configs_in(root: &Path) -> Result<Vec<Shipped>, String> {
    let rows: [(&'static str, &str, Loader, Expect); 5] = [
        (
            "config.example.yml",
            "config.example.yml",
            read,
            Expect::AuthEnabledNoCredentials,
        ),
        (
            "k8s/server/secret.yaml.example (config.yml)",
            "k8s/server/secret.yaml.example",
            secret_config_yml,
            Expect::EmptyKeysRefused,
        ),
        (
            "k8s/server/worker-secret.yaml.example (config.yml)",
            "k8s/server/worker-secret.yaml.example",
            secret_config_yml,
            Expect::NoHttpBlock,
        ),
        (
            "scripts/sdk-smoke/smoke-config.yml",
            "scripts/sdk-smoke/smoke-config.yml",
            read,
            Expect::Clean,
        ),
        (
            "tests/fixtures/config/config.example.full.yml",
            "tests/fixtures/config/config.example.full.yml",
            read,
            Expect::Clean,
        ),
    ];

    let image = is_docker_build_context(root);
    let mut configs = Vec::with_capacity(rows.len());
    for (label, relative, loader, expect) in rows {
        let path = root.join(relative);
        if image && NOT_IN_DOCKER_IMAGE.contains(&relative) && !path.exists() {
            eprintln!("not checked in the Docker test image: {}", path.display());
            continue;
        }
        configs.push(Shipped {
            label,
            text: loader(root, relative)?,
            expect,
        });
    }
    Ok(configs)
}

/// The table of the tree this test binary was built from.
fn shipped_configs() -> Vec<Shipped> {
    shipped_configs_in(Path::new(env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|message| panic!("{message}"))
}

/// The Secret example that is expected to behave as `expect`. `None` only when this tree has the
/// Docker test image's shape, which lacks both Secret examples; on a checkout a row missing from
/// the table panics, so it cannot turn its test into a silent pass.
fn secret_row(expect: Expect) -> Option<Shipped> {
    let row = shipped_configs().into_iter().find(|s| s.expect == expect);
    assert!(
        row.is_some() || is_docker_build_context(Path::new(env!("CARGO_MANIFEST_DIR"))),
        "no {expect:?} Secret example is in the table"
    );
    row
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
    let Some(shipped) = secret_row(Expect::EmptyKeysRefused) else {
        return;
    };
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
    let Some(shipped) = secret_row(Expect::NoHttpBlock) else {
        return;
    };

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

// ── controls: which tree may leave a shipped file out ────────────────────────

/// The five shipped files, in table order.
const SHIPPED_FILES: [&str; 5] = [
    "config.example.yml",
    "k8s/server/secret.yaml.example",
    "k8s/server/worker-secret.yaml.example",
    "scripts/sdk-smoke/smoke-config.yml",
    "tests/fixtures/config/config.example.full.yml",
];

/// The two shipped files the Docker test image carries.
const CARRIED_FILES: [&str; 2] = [
    "config.example.yml",
    "tests/fixtures/config/config.example.full.yml",
];

/// Both a readable config and a Secret manifest with `stringData["config.yml"]`, so a stub tree
/// needs no file that the Docker test image lacks.
const STUB: &str = "stringData:\n  config.yml: \"stub: true\"\n";

/// A temp tree holding a stub for each of `files`, plus each of the empty `directories`.
fn stub_tree(files: &[&str], directories: &[&str]) -> tempfile::TempDir {
    let tree = tempfile::tempdir().expect("a temp directory");
    for directory in directories {
        std::fs::create_dir_all(tree.path().join(directory)).expect("a stub directory");
    }
    for file in files {
        let path = tree.path().join(file);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("a stub parent directory");
        }
        std::fs::write(path, STUB).expect("a stub file");
    }
    tree
}

fn labels(configs: &[Shipped]) -> Vec<&'static str> {
    configs.iter().map(|shipped| shipped.label).collect()
}

#[test]
fn a_docker_image_shaped_tree_skips_only_the_files_the_image_lacks() {
    let tree = stub_tree(&CARRIED_FILES, &[]);

    let configs = shipped_configs_in(tree.path())
        .unwrap_or_else(|message| panic!("an image-shaped tree is accepted: {message}"));

    assert_eq!(labels(&configs), CARRIED_FILES);
}

#[test]
fn a_docker_image_shaped_tree_missing_a_carried_file_is_an_error() {
    for (present, missing) in [
        (CARRIED_FILES[0], CARRIED_FILES[1]),
        (CARRIED_FILES[1], CARRIED_FILES[0]),
    ] {
        let tree = stub_tree(&[present], &[]);

        let message = shipped_configs_in(tree.path())
            .err()
            .expect("a file the image carries is demanded there");

        assert!(
            message.starts_with(&format!("{missing} should be readable")),
            "the error names {missing}: {message}"
        );
    }
}

#[test]
fn a_checkout_missing_any_shipped_file_is_an_error() {
    for missing in SHIPPED_FILES {
        let present: Vec<&str> = SHIPPED_FILES
            .into_iter()
            .filter(|file| *file != missing)
            .collect();
        let tree = stub_tree(&present, &[".github"]);

        let message = shipped_configs_in(tree.path())
            .err()
            .expect("a checkout must hold every shipped file");

        assert!(
            message.starts_with(&format!("{missing} should be readable")),
            "the error names {missing}: {message}"
        );
    }

    // Any one marker directory makes the tree a checkout.
    for directory in DOCKER_EXCLUDED_DIRS {
        let tree = stub_tree(&CARRIED_FILES, &[directory]);

        let message = shipped_configs_in(tree.path())
            .err()
            .expect("a tree with a marker directory is not the Docker test image");

        assert!(
            message.starts_with("k8s/server/secret.yaml.example should be readable"),
            "with only {directory}/: {message}"
        );
    }
}

#[test]
fn this_tree_yields_the_whole_table_unless_it_is_the_docker_image() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let configs = shipped_configs();

    if is_docker_build_context(root) {
        assert_eq!(labels(&configs), CARRIED_FILES);
    } else {
        assert_eq!(
            labels(&configs),
            [
                "config.example.yml",
                "k8s/server/secret.yaml.example (config.yml)",
                "k8s/server/worker-secret.yaml.example (config.yml)",
                "scripts/sdk-smoke/smoke-config.yml",
                "tests/fixtures/config/config.example.full.yml",
            ]
        );
    }
}
