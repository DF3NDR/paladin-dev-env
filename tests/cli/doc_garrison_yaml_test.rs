//! The agent YAML that the docs show, run through the shipped loader (gap G-70-8-WR03, DOCS-11).
//!
//! `paladin-cli agent run -c` reads an agent file with `load_paladin_config` and builds its memory
//! with `instantiate_garrison`. serde ignores unknown keys, so a wrong key gives no error and the
//! setting is silently off. Every top-level key and every key under `garrison` therefore also has
//! to survive a round trip through the loaded config.
//!
//! A `yaml` block is checked when it has a `garrison` key, or both `name` and `system_prompt`. A
//! block without `name` and `system_prompt` is a fragment and is loaded inside a minimal agent.
//! Battalion files and fragments without memory match neither rule and are left out.
//!
//! No documented database path is opened: `garrison.config.path` is replaced by a file in a
//! temporary directory before the garrison is built. `images`, `documents` and `vision_enabled`
//! are taken out before loading, because they name the reader's own files and the loader checks
//! that these exist.
//!
//! Skip rule: a tree without `docs/` (the Docker test image) has no pages to check.

use paladin::application::cli::config::loader::{instantiate_garrison, load_paladin_config};
use serde_yaml::{Mapping, Value};
use std::error::Error;
use std::fs;
use std::path::Path;

/// The pages that show an agent file of `paladin-cli`.
const PAGES: [&str; 3] = [
    "docs/src/appendix/cli-configuration.md",
    "docs/src/appendix/cli-usage.md",
    "docs/src/appendix/sentinel.md",
];

/// Keys that name the reader's own files, or require some to be named.
const OWN_FILE_KEYS: [&str; 3] = ["images", "documents", "vision_enabled"];

/// The required fields of an agent file, used to complete a documented fragment.
const MINIMAL_AGENT: &str = "name: doc-fragment
system_prompt: A documented fragment.
model: gpt-4o-mini
provider:
  type: openai
";

/// One fenced YAML block of a page.
struct Block {
    /// Line of the opening fence, counted from 1.
    line: usize,
    text: String,
}

/// The `yaml` blocks of a markdown page, with the indentation of their fence removed.
fn yaml_blocks(page: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut lines = page.lines().enumerate();
    while let Some((index, line)) = lines.next() {
        let fence = line.trim_start();
        if !(fence.starts_with("```yaml") || fence.starts_with("```yml")) {
            continue;
        }
        let indent = line.len() - fence.len();
        let mut text = String::new();
        for (_, body) in lines.by_ref() {
            if body.trim_start().starts_with("```") {
                break;
            }
            text.push_str(body.get(indent..).unwrap_or(""));
            text.push('\n');
        }
        blocks.push(Block {
            line: index + 1,
            text,
        });
    }
    blocks
}

/// Whether a block shows an agent file or its memory. A block that does not parse is judged by
/// its unindented lines, so that broken YAML cannot drop out of the check.
fn is_agent_yaml(text: &str) -> bool {
    let has: Box<dyn Fn(&str) -> bool> = match serde_yaml::from_str::<Value>(text) {
        Ok(Value::Mapping(mapping)) => Box::new(move |key| mapping.contains_key(key)),
        Ok(_) => return false,
        Err(_) => Box::new(move |key| {
            text.lines()
                .any(|line| line.starts_with(&format!("{key}:")))
        }),
    };
    has("garrison") || (has("name") && has("system_prompt"))
}

/// An error with the errors behind it: `CliError::InvalidYaml` keeps the reason in its source.
fn chain(error: &dyn Error) -> String {
    let mut message = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    message
}

fn key_name(key: &Value) -> String {
    key.as_str()
        .map_or_else(|| format!("{key:?}"), str::to_string)
}

/// Reports every key of `written` that `loaded` does not have, at any depth.
fn ignored_below(written: &Value, loaded: Option<&Value>, path: &str, problems: &mut Vec<String>) {
    let Value::Mapping(written) = written else {
        return;
    };
    for (key, value) in written {
        let name = format!("{path}.{}", key_name(key));
        match loaded.and_then(|loaded| loaded.get(key)) {
            Some(kept) => ignored_below(value, Some(kept), &name, problems),
            None => problems.push(format!("`{name}` is ignored by the loader")),
        }
    }
}

/// Loads one documented block as `agent run` would and returns what is wrong with it.
///
/// `report_top_level` also reports an unknown top-level key; unknown keys under `garrison` are
/// always reported.
async fn problems_in(text: &str, report_top_level: bool) -> Vec<String> {
    let mut written: Mapping = match serde_yaml::from_str(text) {
        Ok(mapping) => mapping,
        Err(error) => return vec![format!("not a YAML mapping: {error}")],
    };

    let complete = written.contains_key("name") && written.contains_key("system_prompt");
    let mut rewritten = !complete;
    if !complete {
        let mut agent: Mapping = serde_yaml::from_str(MINIMAL_AGENT).expect("minimal agent");
        agent.extend(written);
        written = agent;
    }
    for key in OWN_FILE_KEYS {
        rewritten |= written.remove(key).is_some();
    }

    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("agent.yaml");
    let contents = if rewritten {
        serde_yaml::to_string(&written).expect("serialise the block")
    } else {
        text.to_string()
    };
    fs::write(&file, contents).expect("write the agent file");

    let mut config = match load_paladin_config(&file) {
        Ok(config) => config,
        Err(error) => return vec![chain(&error)],
    };

    let mut problems = Vec::new();
    let loaded = serde_yaml::to_value(&config).expect("serialise the loaded config");
    for (key, value) in &written {
        let name = key_name(key);
        match loaded.get(key) {
            Some(kept) if name == "garrison" => {
                ignored_below(value, Some(kept), &name, &mut problems);
            }
            Some(_) => {}
            None if report_top_level || name == "garrison" => {
                problems.push(format!("`{name}` is ignored by the loader"));
            }
            None => {}
        }
    }

    if written.contains_key("garrison") {
        // Never open a documented path: `instantiate_garrison` creates parent directories.
        let database = config
            .garrison
            .as_mut()
            .and_then(|garrison| garrison.config.as_mut())
            .and_then(|options| options.path.as_mut());
        if let Some(path) = database {
            *path = dir.path().join("garrison.db").display().to_string();
        }
        match instantiate_garrison(&config.garrison, &config.name).await {
            Ok(Some(_)) => {}
            Ok(None) => problems.push("no garrison is built".to_string()),
            Err(error) => problems.push(chain(&error)),
        }
    }
    problems
}

#[tokio::test]
async fn documented_agent_yaml_loads_as_written() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs").is_dir() {
        eprintln!("skipped: this tree has no docs/ directory");
        return;
    }

    let mut failures = Vec::new();
    for page in PAGES {
        let text = fs::read_to_string(root.join(page))
            .unwrap_or_else(|error| panic!("cannot read {page}: {error}"));
        let blocks: Vec<Block> = yaml_blocks(&text)
            .into_iter()
            .filter(|block| is_agent_yaml(&block.text))
            .collect();
        assert!(!blocks.is_empty(), "{page}: no agent YAML block found");
        for block in blocks {
            for problem in problems_in(&block.text, true).await {
                failures.push(format!("{page}:{}: {problem}", block.line));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} problem(s) in documented agent YAML:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Asserts that the check reports `expected` for `text`.
async fn assert_fires(text: &str, expected: &str) {
    let problems = problems_in(text, true).await;
    assert!(
        problems.iter().any(|problem| problem.contains(expected)),
        "expected a problem naming {expected:?}, got {problems:?}"
    );
}

#[tokio::test]
async fn fires_on_a_path_directly_under_garrison() {
    let text = "garrison:\n  type: sqlite\n  path: ./data/memory.db\n";
    assert_fires(text, "garrison.config.path is required").await;
    assert_fires(text, "`garrison.path` is ignored").await;
}

#[tokio::test]
async fn fires_on_max_entries_directly_under_an_in_memory_garrison() {
    assert_fires(
        "garrison:\n  type: in_memory\n  max_entries: 1000\n",
        "`garrison.max_entries` is ignored",
    )
    .await;
}

#[tokio::test]
async fn fires_on_the_key_garrison_type() {
    assert_fires(
        "garrison:\n  garrison_type: in_memory\n",
        "missing field `type`",
    )
    .await;
}

#[tokio::test]
async fn fires_on_an_extra_key_next_to_path() {
    assert_fires(
        "garrison:\n  type: sqlite\n  config:\n    path: ./memory.db\n    ttl_seconds: 60\n",
        "`garrison.config.ttl_seconds` is ignored",
    )
    .await;
}

#[tokio::test]
async fn fires_on_an_llm_block() {
    assert_fires(
        "name: a\nsystem_prompt: b\nllm:\n  provider: openai\n  model: gpt-4o-mini\n",
        "missing field `model`",
    )
    .await;
}

#[tokio::test]
async fn passes_a_correct_fragment_without_opening_its_path() {
    let documented = tempfile::tempdir().expect("temp dir");
    let parent = documented.path().join("data");
    let text = format!(
        "garrison:\n  type: sqlite\n  config:\n    path: {}\n    max_entries: 50\n",
        parent.join("memory.db").display()
    );

    assert_eq!(problems_in(&text, true).await, Vec::<String>::new());
    assert!(!parent.exists(), "the documented path was opened");
}
