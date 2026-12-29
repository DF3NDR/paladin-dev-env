//! Phase 68 feature guard (EMBED-02): the offline `local-embeddings` feature stays opt-in.
//!
//! `local-embeddings` pulls in `ort`, which has only release candidates and no stable 2.x line,
//! and a pinned ONNX Runtime library that exists for Linux x86_64 only. A developer therefore
//! gets the offline embedder only by naming the feature (`--features local-embeddings`); it must
//! be reachable from neither `paladin-ai`'s `default` nor its `full`, nor from `paladin-llm`'s own
//! `default`.
//!
//! "Reachable" is computed as the transitive closure over a package's own feature names, so a
//! future feature that lists `local-embeddings` (directly or through another feature) is caught,
//! not only a literal entry in `full`. Like `crates/paladin-llm/tests/local_embedding_deps.rs`,
//! this test shells out to cargo (`cargo metadata --no-deps`, offline) and parses the feature
//! tables with `serde_json`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;
use std::process::Command;

const LOCAL: &str = "local-embeddings";
const LOCAL_FORWARD: &str = "paladin-llm/local-embeddings";

/// The `[features]` table of the workspace package called `name`.
fn package_features(name: &str) -> BTreeMap<String, Vec<String>> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new(cargo)
        .current_dir(&manifest_dir)
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--offline",
        ])
        .output()
        .expect("cargo metadata must start");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata emits JSON");
    let package = metadata["packages"]
        .as_array()
        .expect("metadata has a packages array")
        .iter()
        .find(|p| p["name"] == name)
        .unwrap_or_else(|| panic!("package {name} must be in the workspace"));
    package["features"]
        .as_object()
        .expect("package has a features table")
        .iter()
        .map(|(feature, entries)| {
            let entries = entries
                .as_array()
                .expect("feature entries are an array")
                .iter()
                .map(|e| e.as_str().expect("entry is a string").to_string())
                .collect();
            (feature.clone(), entries)
        })
        .collect()
}

/// Every entry reachable from `start`. An entry is recorded, and expanded further only when it
/// names another feature of the same package (no `/`, no `dep:` prefix).
fn closure(features: &BTreeMap<String, Vec<String>>, start: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut queue: VecDeque<String> = VecDeque::from([start.to_string()]);
    let mut expanded = BTreeSet::new();
    while let Some(feature) = queue.pop_front() {
        if !expanded.insert(feature.clone()) {
            continue;
        }
        for entry in features.get(&feature).into_iter().flatten() {
            seen.insert(entry.clone());
            let is_local_feature =
                !entry.contains('/') && !entry.starts_with("dep:") && features.contains_key(entry);
            if is_local_feature {
                queue.push_back(entry.clone());
            }
        }
    }
    seen
}

fn assert_excludes_local(set: &BTreeSet<String>, from: &str) {
    assert!(
        !set.contains(LOCAL) && !set.contains(LOCAL_FORWARD),
        "`{from}` must not enable {LOCAL} (transitive closure: {set:?})"
    );
}

#[test]
fn full_does_not_enable_local_embeddings() {
    let features = package_features("paladin-ai");
    assert_excludes_local(&closure(&features, "full"), "paladin-ai full");
}

#[test]
fn default_does_not_enable_local_embeddings() {
    let facade = package_features("paladin-ai");
    assert_excludes_local(&closure(&facade, "default"), "paladin-ai default");
    let llm = package_features("paladin-llm");
    assert_excludes_local(&closure(&llm, "default"), "paladin-llm default");
}

#[test]
fn local_embeddings_still_forwards() {
    let features = package_features("paladin-ai");
    assert_eq!(
        features.get(LOCAL).map(Vec::as_slice),
        Some([LOCAL_FORWARD.to_string()].as_slice()),
        "the facade feature must forward to paladin-llm/local-embeddings and nothing else"
    );
}

/// Positive control: a walk that stopped expanding would miss these, so the two negative tests
/// above cannot pass vacuously.
#[test]
fn closure_walk_is_not_vacuous() {
    let features = package_features("paladin-ai");
    let full = closure(&features, "full");
    assert!(
        full.contains("paladin-llm/openai-embeddings"),
        "one level deep (through openai-embeddings) must be reached: {full:?}"
    );
    assert!(
        full.contains("paladin-llm/openai"),
        "two levels deep (through llm-all then llm-openai) must be reached: {full:?}"
    );
}
