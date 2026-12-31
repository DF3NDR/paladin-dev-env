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
//!   `k8s/redis.yaml` creates;
//! - `k8s/deployment.yaml`, applied through the real queue and file-storage overlays, must
//!   reach the Redis and object-store Services, and every Secret key it names must be in
//!   `k8s/secret.yaml.example`;
//! - no command on the troubleshooting page may create or apply `paladin-secrets` again, which
//!   drops the keys the command does not list. A change is a merge patch in the `paladin`
//!   namespace.
//!
//! Each check is a function from file text to `Result<(), String>`, so the planted-defect cases
//! run the same code against a broken text: a check that cannot fire proves nothing.
//!
//! A `secretKeyRef` variable resolves to a fixed dummy text. No Secret value is read.
//!
//! # The Docker test image
//!
//! The test stage of `docker/testserver/Dockerfile` carries none of `k8s/`, `docs/` or
//! `Dockerfile.server` (`.dockerignore` excludes them). Only a tree shaped like that image (no
//! `docs/`, `notes/`, `k8s/` or `.github/`) may skip a check for an absent file; a checkout that
//! lost one of them fails. The same rule as `tests/shipped_config_boot_test.rs`.
//!
//! ```bash
//! cargo test -p paladin-ai --test k8s_manifest_test
//! ```

use std::collections::HashMap;
use std::path::Path;

use paladin::config::env_utils::{EnvLookup, EnvOverridable};
use paladin::config::file_storage::FileStorageConfig;
use paladin::config::queue::QueueConfig;
use paladin::config::run_queue::{RunQueueBackend, RunQueueConfig};
use paladin::config::run_store::{RunStoreBackend, RunStoreConfig};
use paladin::config::waypoint_store::{WaypointStoreBackend, WaypointStoreConfig};
use serde::Deserialize;
use serde_yaml::Value;

const WORKER_MANIFEST: &str = "k8s/server/worker-deployment.yaml";
const SERVER_DOCKERFILE: &str = "Dockerfile.server";
const K8S_README: &str = "k8s/README.md";
const REDIS_MANIFEST: &str = "k8s/redis.yaml";
const API_MANIFEST: &str = "k8s/deployment.yaml";
const OBJECT_STORE_MANIFEST: &str = "k8s/rustfs.yaml";
const EXAMPLE_SECRET: &str = "k8s/secret.yaml.example";
const TROUBLESHOOTING: &str = "docs/src/operations/troubleshooting.md";

/// The Secret that the shipped manifests share.
const SHARED_SECRET: &str = "paladin-secrets";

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

/// The `env` list of the Deployment's first container.
fn env_entries(label: &str, manifest: &str) -> Result<Vec<Value>, String> {
    document_of_kind(label, manifest, "Deployment")?
        .get("spec")
        .and_then(|v| v.get("template"))
        .and_then(|v| v.get("spec"))
        .and_then(|v| v.get("containers"))
        .and_then(|v| v.get(0))
        .and_then(|v| v.get("env"))
        .and_then(Value::as_sequence)
        .cloned()
        .ok_or_else(|| format!("{label}: the first container has no env list"))
}

/// The variables of the Deployment's first container: a `value` entry resolves to it, a
/// `secretKeyRef` entry to [`DUMMY_SECRET`].
fn container_env(label: &str, manifest: &str) -> Result<HashMap<String, String>, String> {
    let entries = env_entries(label, manifest)?;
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

/// `metadata.name` of the first document of `kind`.
fn name_of(label: &str, text: &str, kind: &str) -> Result<String, String> {
    document_of_kind(label, text, kind)?
        .get("metadata")
        .and_then(|v| v.get("name"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("{label}: the {kind} has no metadata.name"))
}

/// `metadata.name` of the Service in the Redis manifest.
fn redis_service_name(redis_manifest: &str) -> Result<String, String> {
    name_of(REDIS_MANIFEST, redis_manifest, "Service")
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

/// The container's variables, read by the real queue and file-storage overlays, reach the Redis
/// Service with a password and the object-store Service on its API port. Every missing item is
/// reported.
fn check_api_backends(
    manifest: &str,
    redis_manifest: &str,
    object_store_manifest: &str,
) -> Result<(), String> {
    let vars = container_env(API_MANIFEST, manifest)?;
    let lookup = |name: &str| vars.get(name).cloned();
    let mut queue = QueueConfig::default();
    queue.apply_env_overrides_from(&lookup);
    let mut file_storage = FileStorageConfig::default();
    file_storage.apply_env_overrides_from(&lookup);

    let redis = redis_service_name(redis_manifest)?;
    let endpoint = format!(
        "{}:9000",
        name_of(OBJECT_STORE_MANIFEST, object_store_manifest, "Service")?
    );

    let mut problems = Vec::new();
    if queue.redis_host != redis {
        problems.push(format!(
            "APP_REDIS_HOST must be '{redis}', the queue reads '{}'",
            queue.redis_host
        ));
    }
    if queue.redis_password.is_none() {
        problems.push("APP_REDIS_PASSWORD is not set, so Redis gets no password".to_string());
    }
    if file_storage.minio_endpoint != endpoint {
        problems.push(format!(
            "APP_MINIO_ENDPOINT must be '{endpoint}', the object store reads '{}'",
            file_storage.minio_endpoint
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!("{API_MANIFEST}: {}", problems.join("; ")))
    }
}

/// Every `secretKeyRef` of the manifest names the example Secret and a key that it holds.
fn check_secret_keys(manifest: &str, example_secret: &str) -> Result<(), String> {
    let secret_name = name_of(EXAMPLE_SECRET, example_secret, "Secret")?;
    let secret = document_of_kind(EXAMPLE_SECRET, example_secret, "Secret")?;
    let keys: Vec<&str> = ["data", "stringData"]
        .into_iter()
        .filter_map(|section| secret.get(section).and_then(Value::as_mapping))
        .flat_map(|section| section.keys().filter_map(Value::as_str))
        .collect();

    let mut problems = Vec::new();
    for entry in env_entries(API_MANIFEST, manifest)? {
        let Some(reference) = entry.get("valueFrom").and_then(|v| v.get("secretKeyRef")) else {
            continue;
        };
        let name = reference.get("name").and_then(Value::as_str);
        let key = reference.get("key").and_then(Value::as_str);
        match (name, key) {
            (Some(name), Some(key)) if name == secret_name && keys.contains(&key) => {}
            _ => problems.push(format!(
                "secretKeyRef {}/{} is not in {EXAMPLE_SECRET}",
                name.unwrap_or("<no name>"),
                key.unwrap_or("<no key>")
            )),
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!("{API_MANIFEST}: {}", problems.join("; ")))
    }
}

/// The commands of every fenced block, each with the number of its first line. Lines ending in a
/// backslash are joined with the next one, and comment lines are left out.
fn fenced_commands(markdown: &str) -> Vec<(usize, String)> {
    let mut commands = Vec::new();
    let mut in_fence = false;
    let mut pending: Option<(usize, String)> = None;
    for (index, line) in markdown.lines().enumerate() {
        let line = line.trim();
        if line.starts_with("```") {
            in_fence = !in_fence;
            commands.extend(pending.take());
            continue;
        }
        if !in_fence || line.starts_with('#') {
            continue;
        }
        let (number, mut command) = pending.take().unwrap_or((index + 1, String::new()));
        match line.strip_suffix('\\') {
            Some(start) => {
                command.push_str(start);
                pending = Some((number, command));
            }
            None => {
                command.push_str(line);
                commands.push((number, command));
            }
        }
    }
    commands.extend(pending);
    commands
}

/// No fenced command creates or applies `paladin-secrets`, and each patch of it is a merge patch
/// in the `paladin` namespace. A page without any patch command fails: nothing was checked.
fn check_secret_commands(markdown: &str) -> Result<(), String> {
    let mut problems = Vec::new();
    let mut patches = 0;
    for (line, command) in fenced_commands(markdown) {
        let words: Vec<&str> = command.split_whitespace().collect();
        let has = |first: &str, second: &str| words.windows(2).any(|w| w == [first, second]);
        let names_secret = words.contains(&SHARED_SECRET);

        let creates = has("create", "secret") && names_secret;
        let applies_manifest =
            words.contains(&"apply") && words.iter().any(|w| w.ends_with("k8s/secret.yaml"));
        let declares = command == format!("name: {SHARED_SECRET}");
        if creates || applies_manifest || declares {
            problems.push(format!(
                "line {line}: creates or applies {SHARED_SECRET}, which drops the keys it does \
                 not list"
            ));
        }

        if has("patch", "secret") && names_secret {
            patches += 1;
            if !(has("-n", "paladin") || has("--namespace", "paladin")) {
                problems.push(format!("line {line}: the patch does not name -n paladin"));
            }
            if !(has("--type", "merge") || words.contains(&"--type=merge")) {
                problems.push(format!("line {line}: the patch does not use --type merge"));
            }
        }
    }
    if patches == 0 {
        problems.push(format!("holds no patch command for {SHARED_SECRET}"));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!("{TROUBLESHOOTING}: {}", problems.join("; ")))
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

#[test]
fn paladin_deployment_reaches_the_queue_and_the_object_store() {
    let (Some(manifest), Some(redis), Some(object_store)) = (
        shipped(API_MANIFEST),
        shipped(REDIS_MANIFEST),
        shipped(OBJECT_STORE_MANIFEST),
    ) else {
        return;
    };
    assert_eq!(check_api_backends(&manifest, &redis, &object_store), Ok(()));
}

#[test]
fn paladin_deployment_names_only_keys_of_the_example_secret() {
    let (Some(manifest), Some(secret)) = (shipped(API_MANIFEST), shipped(EXAMPLE_SECRET)) else {
        return;
    };
    assert_eq!(check_secret_keys(&manifest, &secret), Ok(()));
}

#[test]
fn troubleshooting_commands_keep_the_other_secret_keys() {
    let Some(page) = shipped(TROUBLESHOOTING) else {
        return;
    };
    assert_eq!(check_secret_commands(&page), Ok(()));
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

/// The variables of `k8s/deployment.yaml` before plan 70.1-02: the Redis password under a name
/// nothing reads, and neither address.
const PLANTED_API: &str = r#"
kind: Deployment
spec:
  template:
    spec:
      containers:
        - name: paladin
          env:
            - name: REDIS_PASSWORD
              valueFrom:
                secretKeyRef:
                  name: paladin-secrets
                  key: REDIS_PASSWORD
                  optional: true
"#;

const PLANTED_REDIS_SERVICE: &str = "kind: Service\nmetadata:\n  name: paladin-redis\n";
const PLANTED_OBJECT_STORE_SERVICE: &str = "kind: Service\nmetadata:\n  name: paladin-rustfs\n";

#[test]
fn a_redis_password_under_an_unread_name_is_reported() {
    let message = check_api_backends(
        PLANTED_API,
        PLANTED_REDIS_SERVICE,
        PLANTED_OBJECT_STORE_SERVICE,
    )
    .expect_err("no variable of the manifest is read");
    assert!(
        message.contains(API_MANIFEST)
            && message.contains("APP_REDIS_PASSWORD")
            && message.contains("APP_REDIS_HOST")
            && message.contains("APP_MINIO_ENDPOINT"),
        "the report names the file and each missing variable: {message}"
    );

    // Control: the prefixed name and the two addresses are all that was missing.
    let complete = format!(
        "{}{}",
        PLANTED_API.replace("- name: REDIS_PASSWORD", "- name: APP_REDIS_PASSWORD"),
        r#"            - name: APP_REDIS_HOST
              value: "paladin-redis"
            - name: APP_MINIO_ENDPOINT
              value: "paladin-rustfs:9000"
"#
    );
    assert_eq!(
        check_api_backends(
            &complete,
            PLANTED_REDIS_SERVICE,
            PLANTED_OBJECT_STORE_SERVICE
        ),
        Ok(())
    );
}

#[test]
fn a_secret_key_missing_from_the_example_secret_is_reported() {
    let secret = "kind: Secret\nmetadata:\n  name: paladin-secrets\ndata:\n  OTHER_KEY: \"\"\n";

    let message = check_secret_keys(PLANTED_API, secret).expect_err("the key is not in the Secret");

    assert!(
        message.contains(API_MANIFEST) && message.contains("paladin-secrets/REDIS_PASSWORD"),
        "the report names the file and the key: {message}"
    );
}

/// The command the troubleshooting page showed before plan 70.1-02: it rebuilds the Secret from
/// one literal and applies the result over the live one.
const PLANTED_TROUBLESHOOTING: &str = r#"
```yaml
# Fix: Update secret with valid key
kubectl create secret generic paladin-secrets \
  --from-literal=openai-api-key="sk-..." \
  --dry-run=client -o yaml | kubectl apply -f -
```
"#;

#[test]
fn a_command_that_recreates_the_shared_secret_is_reported() {
    let message = check_secret_commands(PLANTED_TROUBLESHOOTING)
        .expect_err("the command replaces the Secret");
    assert!(
        message.contains(TROUBLESHOOTING)
            && message.contains("line 4")
            && message.contains("creates or applies paladin-secrets"),
        "the report names the file, the line and the command: {message}"
    );

    // A patch without the namespace or the merge type is reported too.
    let careless = "```bash\nkubectl patch secret paladin-secrets -p '{}'\n```\n";
    let message = check_secret_commands(careless).expect_err("the patch is incomplete");
    assert!(
        message.contains("-n paladin") && message.contains("--type merge"),
        "the report names both omissions: {message}"
    );

    // Control: the documented form passes.
    let fixed =
        "```bash\nkubectl -n paladin patch secret paladin-secrets --type merge -p '{}'\n```\n";
    assert_eq!(check_secret_commands(fixed), Ok(()));
}
