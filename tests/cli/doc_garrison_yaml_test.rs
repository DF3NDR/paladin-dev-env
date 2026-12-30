//! The garrison YAML that the docs and the example files show, run through the shipped loaders
//! (gap G-70-8-WR03, DOCS-11). Two files have a `garrison` section, with different keys: an agent
//! file of `paladin-cli` and the application's `config.yml`.
//!
//! A documented `config.yml` section replaces the `garrison` section of a copy of
//! `config.test.yml`, which is loaded with `Settings::load_from_file` and validated. Every key of
//! the section also has to survive serialising the loaded settings again. Only the section is
//! checked: the documented files around it are not loaded, and no database is opened.
//!
//! Agent files are read as follows.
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
//! In `examples/cli_configs` every file without a top-level `type` or `battalion` key is an agent
//! file. It is loaded as it is, and its unknown top-level keys are not reported. Each commented
//! `# garrison:` sample in it is checked as a fragment, with one comment level removed.
//!
//! Skip rule: a tree without `docs/` or without `examples/` (the Docker test image) has nothing
//! to check there.

use paladin::application::cli::config::loader::{instantiate_garrison, load_paladin_config};
use paladin::config::Settings;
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

/// The pages that show the `garrison` section of the application's `config.yml`.
const CONFIG_PAGES: [&str; 4] = [
    "docs/src/getting-started/configuration.md",
    "docs/src/operations/performance-tuning.md",
    "docs/src/operations/troubleshooting.md",
    "docs/src/user-guides/garrison-memory.md",
];

/// The directory of the example configuration files.
const EXAMPLES: &str = "examples/cli_configs";

/// Example agent files that do not load, each with its reason. A listed file that loads fails the
/// test, so an entry cannot outlive the defect.
const EXCEPTIONS: [(&str, &str); 1] = [(
    "paladin_with_rag.yaml",
    "written for another schema and for a garrison type that does not exist; recorded in the \
     Phase 70 deferred-items.md under plan 70-06",
)];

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

/// Where a piece of YAML comes from, which decides how strictly it is read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    /// A block of a page, or a commented sample: a fragment is completed with a minimal agent, and
    /// every top-level key has to be used.
    Sample,
    /// A whole example file: loaded as it is. Unknown keys under `garrison` are reported, unknown
    /// top-level keys are not.
    ExampleFile,
}

/// Loads the YAML as `agent run` would and returns what is wrong with it.
async fn problems_in(text: &str, source: Source) -> Vec<String> {
    let mut written: Mapping = match serde_yaml::from_str(text) {
        Ok(mapping) => mapping,
        Err(error) => return vec![format!("not a YAML mapping: {error}")],
    };

    let complete = source == Source::ExampleFile
        || (written.contains_key("name") && written.contains_key("system_prompt"));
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
            None if source == Source::Sample || name == "garrison" => {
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

/// The `garrison` sections of a `yaml` block, or why a block that has one cannot be read.
fn config_sections(text: &str) -> Result<Vec<Value>, String> {
    match serde_yaml::from_str::<Value>(text) {
        Ok(value) => Ok(value.get("garrison").cloned().into_iter().collect()),
        Err(error) if text.contains("garrison:") => Err(format!("not YAML: {error}")),
        Err(_) => Ok(Vec::new()),
    }
}

/// Puts the section into a copy of `config.test.yml`, loads that as the application would and
/// returns what is wrong with the section.
fn config_problems(section: &Value) -> Vec<String> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("config.test.yml");
    let base = fs::read_to_string(base).expect("read config.test.yml");
    let mut config: Mapping = serde_yaml::from_str(&base).expect("config.test.yml is a mapping");
    config.insert("garrison".into(), section.clone());

    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("config.yml");
    let contents = serde_yaml::to_string(&config).expect("serialise the config");
    fs::write(&file, contents).expect("write the config file");

    let settings = match Settings::load_from_file(&file.to_string_lossy()) {
        Ok(settings) => settings,
        Err(error) => return vec![chain(error.as_ref())],
    };
    let Some(garrison) = settings.garrison else {
        return vec!["no garrison section is loaded".to_string()];
    };

    let mut problems: Vec<String> = garrison.validate().err().into_iter().collect();
    let loaded = serde_yaml::to_value(&garrison).expect("serialise the loaded section");
    ignored_below(section, Some(&loaded), "garrison", &mut problems);
    problems
}

/// What is wrong with the `config.yml` sections of one page. A page without one is a problem.
fn config_page_failures(page: &str, text: &str) -> Vec<String> {
    let mut failures = Vec::new();
    let mut found = 0;
    for block in yaml_blocks(text) {
        let problems = match config_sections(&block.text) {
            Ok(sections) => {
                found += sections.len();
                sections.iter().flat_map(config_problems).collect()
            }
            Err(problem) => {
                found += 1;
                vec![problem]
            }
        };
        for problem in problems {
            failures.push(format!("{page}:{}: {problem}", block.line));
        }
    }
    if found == 0 {
        failures.push(format!("{page}: no garrison section found"));
    }
    failures
}

#[test]
fn documented_config_yml_garrison_sections_load() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs").is_dir() {
        eprintln!("skipped: this tree has no docs/ directory");
        return;
    }

    let mut failures = Vec::new();
    for page in CONFIG_PAGES {
        let text = fs::read_to_string(root.join(page))
            .unwrap_or_else(|error| panic!("cannot read {page}: {error}"));
        failures.extend(config_page_failures(page, &text));
    }
    assert!(
        failures.is_empty(),
        "{} problem(s) in documented config.yml garrison sections:\n{}",
        failures.len(),
        failures.join("\n")
    );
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
            for problem in problems_in(&block.text, Source::Sample).await {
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

/// The commented `# garrison:` samples of a file, with one comment level removed. A sample ends at
/// the first line that is not a comment or that is not indented below `garrison:`.
fn commented_samples(file: &str) -> Vec<Block> {
    let mut samples = Vec::new();
    let mut lines = file.lines().enumerate().peekable();
    while let Some((index, line)) = lines.next() {
        if line.trim_end() != "# garrison:" {
            continue;
        }
        let mut text = String::from("garrison:\n");
        while let Some((_, next)) = lines.peek() {
            let Some(rest) = next.strip_prefix('#') else {
                break;
            };
            let body = rest.strip_prefix(' ').unwrap_or(rest);
            if !body.trim().is_empty() && !body.starts_with(' ') {
                break;
            }
            text.push_str(body);
            text.push('\n');
            lines.next();
        }
        samples.push(Block {
            line: index + 1,
            text,
        });
    }
    samples
}

#[tokio::test]
async fn example_agent_files_load() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("examples").is_dir() {
        eprintln!("skipped: this tree has no examples/ directory");
        return;
    }

    let mut files: Vec<_> = fs::read_dir(root.join(EXAMPLES))
        .unwrap_or_else(|error| panic!("cannot read {EXAMPLES}: {error}"))
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "yaml" || extension == "yml")
        })
        .collect();
    files.sort();

    let mut failures = Vec::new();
    let mut excepted = 0;
    let mut checked = 0;
    let mut samples = 0;
    for file in files {
        let name = file
            .file_name()
            .expect("file name")
            .to_string_lossy()
            .into_owned();
        let text =
            fs::read_to_string(&file).unwrap_or_else(|error| panic!("cannot read {name}: {error}"));
        let battalion = serde_yaml::from_str::<Mapping>(&text)
            .is_ok_and(|top| top.contains_key("type") || top.contains_key("battalion"));
        if battalion {
            continue;
        }

        let problems = problems_in(&text, Source::ExampleFile).await;
        if let Some((_, reason)) = EXCEPTIONS.iter().find(|(excluded, _)| *excluded == name) {
            excepted += 1;
            if problems.is_empty() {
                failures.push(format!(
                    "{EXAMPLES}/{name}: loads now; remove it from EXCEPTIONS ({reason})"
                ));
            }
            continue;
        }
        checked += 1;
        for problem in problems {
            failures.push(format!("{EXAMPLES}/{name}: {problem}"));
        }
        for sample in commented_samples(&text) {
            samples += 1;
            for problem in problems_in(&sample.text, Source::Sample).await {
                failures.push(format!("{EXAMPLES}/{name}:{}: {problem}", sample.line));
            }
        }
    }

    assert_eq!(excepted, EXCEPTIONS.len(), "an excepted file is gone");
    assert!(checked > 0, "no example agent file found in {EXAMPLES}");
    assert!(samples > 0, "no commented garrison sample found");
    assert!(
        failures.is_empty(),
        "{} problem(s) in example agent files:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn commented_samples_lose_one_comment_level() {
    let file = "# garrison:\n#   type: in_memory\n#\n#   # type: sqlite\n# Next part\n";
    let samples = commented_samples(file);
    assert_eq!(samples.len(), 1);
    assert_eq!(samples[0].line, 1);
    assert_eq!(
        samples[0].text,
        "garrison:\n  type: in_memory\n\n  # type: sqlite\n"
    );
}

/// Asserts that the check reports `expected` for `text`.
async fn assert_fires(text: &str, expected: &str) {
    let problems = problems_in(text, Source::Sample).await;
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

    assert_eq!(
        problems_in(&text, Source::Sample).await,
        Vec::<String>::new()
    );
    assert!(!parent.exists(), "the documented path was opened");
}

/// A `config.yml` section with every key of `GarrisonSettings` that has no default.
const SECTION: &str = "garrison_type: in_memory
max_entries: 50
tokenizer: gpt-4o-mini
eviction_strategy: fifo
preserve_recent_count: 5
";

/// Asserts that the `config.yml` check reports `expected` for [`SECTION`] with `old` replaced.
fn assert_config_fires(old: &str, new: &str, expected: &str) {
    let text = SECTION.replace(old, new);
    assert_ne!(text, SECTION, "{old:?} is not in the section");
    let section: Value = serde_yaml::from_str(&text).expect("a YAML section");
    let problems = config_problems(&section);
    assert!(
        problems.iter().any(|problem| problem.contains(expected)),
        "expected a problem naming {expected:?}, got {problems:?}"
    );
}

#[test]
fn passes_a_complete_config_yml_section() {
    let section: Value = serde_yaml::from_str(SECTION).expect("a YAML section");
    assert_eq!(config_problems(&section), Vec::<String>::new());
}

#[test]
fn fires_on_a_config_yml_section_without_a_tokenizer() {
    assert_config_fires("tokenizer: gpt-4o-mini\n", "", "garrison.tokenizer");
}

#[test]
fn fires_on_the_key_type_in_a_config_yml_section() {
    assert_config_fires("garrison_type:", "type:", "garrison.garrison_type");
}

#[test]
fn fires_on_an_unknown_eviction_strategy() {
    assert_config_fires("fifo", "oldest", "Invalid eviction_strategy 'oldest'");
}

#[test]
fn fires_on_a_key_the_application_loader_drops() {
    assert_config_fires(
        "max_entries: 50\n",
        "max_entries: 50\nttl_seconds: 60\n",
        "`garrison.ttl_seconds` is ignored",
    );
}

#[test]
fn fires_on_a_listed_page_without_a_garrison_section() {
    assert_eq!(
        config_page_failures("page.md", "```yaml\nserver:\n  port: 8080\n```\n"),
        vec!["page.md: no garrison section found".to_string()]
    );
}
