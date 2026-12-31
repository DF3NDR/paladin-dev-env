//! HYG-14 (Phase 70.1, plan 70.1-02): the shipped Kubernetes material works when it is followed
//! as written.
//!
//! These checks read the real files and compare them with the product's own configuration code,
//! with no cluster, no Docker daemon and no process-environment access:
//!
//! - the worker manifest's `env` list, applied through the real `APP_*` overlays of the run
//!   store, run queue and waypoint store, must give a configuration the binary accepts. The
//!   server refuses to boot with a run store and no waypoint store;
//! - `Dockerfile.server` must compile in the Cargo feature of every backend that list selects;
//! - the Redis host the instructions put into the Secret must be the Service that
//!   `k8s/redis.yaml` creates.
//!
//! Each check is a function from file text to `Result<(), String>`, so the planted-defect cases
//! run the same code against a broken text: a check that cannot fire proves nothing.
//!
//! A `secretKeyRef` variable resolves to a fixed dummy text. No Secret value is read.
//!
//! # The Docker test image
//!
//! The test stage of `docker/testserver/Dockerfile` carries neither `k8s/` nor
//! `Dockerfile.server` (`.dockerignore` excludes both). Only a tree shaped like that image (no
//! `docs/`, `notes/`, `k8s/` or `.github/`) may skip a check for an absent file; a checkout that
//! lost one of them fails. The same rule as `tests/shipped_config_boot_test.rs`.
//!
//! ```bash
//! cargo test -p paladin-ai --test k8s_manifest_test
//! ```

use std::collections::HashMap;
use std::path::Path;

use paladin::config::env_utils::{EnvLookup, EnvOverridable};
use paladin::config::run_queue::{RunQueueBackend, RunQueueConfig};
use paladin::config::run_store::{RunStoreBackend, RunStoreConfig};
use paladin::config::waypoint_store::{WaypointStoreBackend, WaypointStoreConfig};
use serde::Deserialize;
use serde_yaml::Value;

const WORKER_MANIFEST: &str = "k8s/server/worker-deployment.yaml";
const SERVER_DOCKERFILE: &str = "Dockerfile.server";
const K8S_README: &str = "k8s/README.md";
const REDIS_MANIFEST: &str = "k8s/redis.yaml";

/// What a `secretKeyRef` variable resolves to.
const DUMMY_SECRET: &str = "set-from-secret";

/// The directories `.dockerignore` keeps out of the Docker test image's build context that this
/// repository also has.
const DOCKER_EXCLUDED_DIRS: [&str; 4] = ["docs", "notes", "k8s", ".github"];

/// The text of the shipped file `relative`. `None` only in a tree shaped like the Docker test
/// image that does not carry it; anywhere else an unreadable file panics.
fn shipped(relative: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join(relative);
    let docker_image = DOCKER_EXCLUDED_DIRS
        .iter()
        .all(|directory| !root.join(directory).exists());
    if docker_image && !path.exists() {
        eprintln!("not checked in the Docker test image: {}", path.display());
        return None;
    }
    Some(
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{relative} should be readable: {e}")),
    )
}

/// Every document of a multi-document YAML text.
fn yaml_documents(label: &str, text: &str) -> Result<Vec<Value>, String> {
    serde_yaml::Deserializer::from_str(text)
        .map(|document| {
            Value::deserialize(document)
                .map_err(|e| format!("{label}: does not parse as YAML: {e}"))
        })
        .collect()
}

/// The first document of `kind`.
fn document_of_kind(label: &str, text: &str, kind: &str) -> Result<Value, String> {
    yaml_documents(label, text)?
        .into_iter()
        .find(|doc| doc.get("kind").and_then(Value::as_str) == Some(kind))
        .ok_or_else(|| format!("{label}: holds no {kind}"))
}

/// The variables of the Deployment's first container: a `value` entry resolves to it, a
/// `secretKeyRef` entry to [`DUMMY_SECRET`].
fn container_env(label: &str, manifest: &str) -> Result<HashMap<String, String>, String> {
    let deployment = document_of_kind(label, manifest, "Deployment")?;
    let entries = deployment
        .get("spec")
        .and_then(|v| v.get("template"))
        .and_then(|v| v.get("spec"))
        .and_then(|v| v.get("containers"))
        .and_then(|v| v.get(0))
        .and_then(|v| v.get("env"))
        .and_then(Value::as_sequence)
        .ok_or_else(|| format!("{label}: the first container has no env list"))?;

    let mut vars = HashMap::new();
    for entry in entries {
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{label}: an env entry has no name"))?;
        let value = if let Some(value) = entry.get("value").and_then(Value::as_str) {
            value
        } else if entry
            .get("valueFrom")
            .and_then(|v| v.get("secretKeyRef"))
            .is_some()
        {
            DUMMY_SECRET
        } else {
            return Err(format!(
                "{label}: env {name} has neither a text value nor a secretKeyRef"
            ));
        };
        vars.insert(name.to_string(), value.to_string());
    }
    Ok(vars)
}

/// The three store sections after the real `APP_*` overlays have read `env`.
fn stores(env: EnvLookup<'_>) -> (RunStoreConfig, RunQueueConfig, WaypointStoreConfig) {
    let mut run_store = RunStoreConfig::default();
    run_store.apply_env_overrides_from(env);
    let mut run_queue = RunQueueConfig::default();
    run_queue.apply_env_overrides_from(env);
    let mut waypoint_store = WaypointStoreConfig::default();
    waypoint_store.apply_env_overrides_from(env);
    (run_store, run_queue, waypoint_store)
}

/// The worker manifest selects an enabled run store, a Redis queue and an enabled waypoint
/// store, and each section passes its own validation.
fn check_worker_stores(manifest: &str) -> Result<(), String> {
    let vars = container_env(WORKER_MANIFEST, manifest)?;
    let lookup = |name: &str| vars.get(name).cloned();
    let (run_store, run_queue, waypoint_store) = stores(&lookup);

    if matches!(run_store.backend, RunStoreBackend::Disabled) {
        return Err(format!(
            "{WORKER_MANIFEST}: no run store is selected: set APP_RUN_STORE_BACKEND"
        ));
    }
    if !matches!(run_queue.backend, RunQueueBackend::Redis { .. }) {
        return Err(format!(
            "{WORKER_MANIFEST}: no Redis run queue is selected: set APP_RUN_QUEUE_BACKEND"
        ));
    }
    if matches!(waypoint_store.backend, WaypointStoreBackend::Disabled) {
        return Err(format!(
            "{WORKER_MANIFEST}: no waypoint store is selected: set APP_WAYPOINT_STORE_BACKEND \
             (paladin-server refuses to boot with a run store and no waypoint store)"
        ));
    }
    let in_manifest = |message: String| format!("{WORKER_MANIFEST}: {message}");
    run_store.validate_from(&lookup).map_err(in_manifest)?;
    run_queue.validate_from(&lookup).map_err(in_manifest)?;
    waypoint_store.validate_from(&lookup).map_err(in_manifest)?;
    Ok(())
}

/// The `--features` list of the `cargo build` line that builds `paladin-server`.
fn image_features(dockerfile: &str) -> Result<Vec<String>, String> {
    let joined = dockerfile.replace("\\\n", " ");
    let build = joined
        .lines()
        .map(str::trim)
        .find(|line| {
            line.starts_with("RUN ")
                && line.contains("cargo build")
                && line.contains("paladin-server")
        })
        .ok_or_else(|| format!("{SERVER_DOCKERFILE}: no cargo build line for paladin-server"))?;
    let mut words = build.split_whitespace();
    let list = words
        .by_ref()
        .find(|word| *word == "--features")
        .and_then(|_| words.next())
        .ok_or_else(|| format!("{SERVER_DOCKERFILE}: the cargo build line has no --features"))?;
    Ok(list
        .trim_matches(['"', '\''])
        .split(',')
        .map(str::to_string)
        .collect())
}

/// The image compiles in the HTTP API and the feature of every backend the worker selects.
fn check_image_features(dockerfile: &str, worker_manifest: &str) -> Result<(), String> {
    let vars = container_env(WORKER_MANIFEST, worker_manifest)?;
    let lookup = |name: &str| vars.get(name).cloned();
    let (run_store, run_queue, waypoint_store) = stores(&lookup);

    let mut required = vec!["web-server"];
    if matches!(run_store.backend, RunStoreBackend::Postgres { .. })
        || matches!(
            waypoint_store.backend,
            WaypointStoreBackend::Postgres { .. }
        )
    {
        required.push("storage-postgres");
    }
    if matches!(run_queue.backend, RunQueueBackend::Redis { .. }) {
        required.push("redis-queue");
    }

    let built = image_features(dockerfile)?;
    let missing: Vec<&str> = required
        .into_iter()
        .filter(|feature| !built.iter().any(|b| b == feature))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{SERVER_DOCKERFILE}: the image is built without the feature(s) {} that \
             {WORKER_MANIFEST} needs",
            missing.join(", ")
        ))
    }
}

/// `metadata.name` of the Service in the Redis manifest.
fn redis_service_name(redis_manifest: &str) -> Result<String, String> {
    document_of_kind(REDIS_MANIFEST, redis_manifest, "Service")?
        .get("metadata")
        .and_then(|v| v.get("name"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("{REDIS_MANIFEST}: the Service has no metadata.name"))
}

/// The host of every `redis://` URL in `text`.
fn redis_url_hosts(text: &str) -> Vec<&str> {
    text.split("redis://")
        .skip(1)
        .map(|rest| {
            let authority = rest
                .split(|c: char| c.is_whitespace() || matches!(c, '/' | '"' | '\'' | '`'))
                .next()
                .unwrap_or_default();
            let host_and_port = authority.rsplit('@').next().unwrap_or_default();
            host_and_port.split(':').next().unwrap_or_default()
        })
        .collect()
}

/// Every Redis URL in the instructions names the Service that the shipped manifest creates.
fn check_redis_host(readme: &str, redis_manifest: &str) -> Result<(), String> {
    let service = redis_service_name(redis_manifest)?;
    let hosts = redis_url_hosts(readme);
    if hosts.is_empty() {
        return Err(format!("{K8S_README}: holds no redis:// URL to check"));
    }
    match hosts.into_iter().find(|host| *host != service) {
        None => Ok(()),
        Some(host) => Err(format!(
            "{K8S_README}: a redis:// URL names host '{host}', but {REDIS_MANIFEST} creates the \
             Service '{service}'"
        )),
    }
}

// ── the shipped files ────────────────────────────────────────────────────────

#[test]
fn worker_manifest_selects_a_waypoint_store() {
    let Some(manifest) = shipped(WORKER_MANIFEST) else {
        return;
    };
    assert_eq!(check_worker_stores(&manifest), Ok(()));
}

#[test]
fn server_image_carries_the_backends_the_worker_selects() {
    let (Some(dockerfile), Some(manifest)) = (shipped(SERVER_DOCKERFILE), shipped(WORKER_MANIFEST))
    else {
        return;
    };
    assert_eq!(check_image_features(&dockerfile, &manifest), Ok(()));
}

#[test]
fn worker_instructions_name_the_shipped_redis_service() {
    let (Some(readme), Some(redis)) = (shipped(K8S_README), shipped(REDIS_MANIFEST)) else {
        return;
    };
    assert_eq!(check_redis_host(&readme, &redis), Ok(()));
}

// ── planted defects: each check can fire ─────────────────────────────────────

/// A worker manifest with a Postgres run store and a Redis queue, and no waypoint store.
const PLANTED_WORKER: &str = r#"
kind: Deployment
spec:
  template:
    spec:
      containers:
        - name: paladin-worker
          env:
            - name: APP_RUN_STORE_BACKEND
              value: "postgres"
            - name: APP_RUN_STORE_URL_ENV
              value: "PALADIN_RUN_DB_URL"
            - name: PALADIN_RUN_DB_URL
              valueFrom:
                secretKeyRef:
                  name: paladin-secrets
                  key: run-db-url
            - name: APP_RUN_QUEUE_BACKEND
              value: "redis"
            - name: APP_RUN_QUEUE_URL_ENV
              value: "PALADIN_REDIS_URL"
            - name: PALADIN_REDIS_URL
              valueFrom:
                secretKeyRef:
                  name: paladin-secrets
                  key: redis-url
"#;

/// The two variables that complete [`PLANTED_WORKER`].
const PLANTED_WAYPOINT_VARIABLES: &str = r#"            - name: APP_WAYPOINT_STORE_BACKEND
              value: "postgres"
            - name: APP_WAYPOINT_STORE_POSTGRES_URL_ENV
              value: "PALADIN_RUN_DB_URL"
"#;

#[test]
fn a_worker_manifest_without_the_waypoint_variables_is_reported() {
    let message = check_worker_stores(PLANTED_WORKER).expect_err("no waypoint store is selected");
    assert!(
        message.contains(WORKER_MANIFEST) && message.contains("APP_WAYPOINT_STORE_BACKEND"),
        "the report names the file and the missing variable: {message}"
    );

    // Control: the two variables are all that was missing.
    let complete = format!("{PLANTED_WORKER}{PLANTED_WAYPOINT_VARIABLES}");
    assert_eq!(check_worker_stores(&complete), Ok(()));
}

#[test]
fn an_image_built_with_web_server_alone_is_reported() {
    let worker = format!("{PLANTED_WORKER}{PLANTED_WAYPOINT_VARIABLES}");
    let dockerfile = "RUN cargo build --release --bin paladin-server --features web-server\n";

    let message =
        check_image_features(dockerfile, &worker).expect_err("two backend features are missing");

    assert!(
        message.contains(SERVER_DOCKERFILE)
            && message.contains("storage-postgres")
            && message.contains("redis-queue"),
        "the report names the file and the missing features: {message}"
    );
}

#[test]
fn a_redis_url_naming_another_host_is_reported() {
    let redis = "kind: Deployment\n---\nkind: Service\nmetadata:\n  name: paladin-redis\n";
    let readme = "  --from-literal=redis-url=redis://redis:6379\n";

    let message = check_redis_host(readme, redis).expect_err("the host is not the Service");

    assert!(
        message.contains(K8S_README)
            && message.contains("'redis'")
            && message.contains("paladin-redis"),
        "the report names the file, the host and the Service: {message}"
    );

    // Control: the Service's own name passes, in both command forms.
    let fixed = "redis-url=redis://paladin-redis:6379 \"redis-url\":\"redis://paladin-redis:6379\"";
    assert_eq!(check_redis_host(fixed, redis), Ok(()));
}
