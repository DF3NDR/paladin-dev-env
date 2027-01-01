//! DOCS-16 (Phase 70.1, plan 05): every documented Paladin configuration loads with the
//! function `paladin-cli agent run` uses, `load_paladin_config`.
//!
//! `scripts/check-doc-config.sh` checks that each `yaml` block is well-formed YAML. It cannot
//! see that a block uses a key the loader does not read, or leaves out a key it needs. This
//! module feeds the blocks to the real loader and adds the rules the loader does not apply:
//!
//! - a key `paladin-cli` does not read is an error (the loader ignores it without a word);
//! - a `sqlite` garrison needs `garrison.config.path` (checked here, because
//!   `instantiate_garrison` creates directories and opens the database);
//! - the retired `sse` server type is an error (it passes validation and fails at connect time).
//!
//! What counts as a configuration: a fenced `yaml` block under `docs/src/` whose top level has
//! both `name` and `system_prompt`; the same inside a `cat > file << 'EOF'` shell block; and, on
//! the two CLI configuration pages, a fragment holding only `garrison` and/or `arsenal`, which
//! is checked on top of a minimal valid configuration.
//!
//! The rules are plain functions over a table of accepted keys.
//!
//! DOCS-18 (plan 13): every Battalion configuration shipped in `examples/cli_configs/` loads
//! with the function `paladin-cli battalion run` uses, `load_battalion_config`. The rules added
//! on top of the loader:
//!
//! - a key the loader does not read is an error, in the document, a node, an edge or a Paladin
//!   entry;
//! - a setting that loads and that `battalion run` does not apply is an error;
//! - every `paladin-cli battalion run` command in a comment names the type and has no input
//!   flag;
//! - no line, commented out or not, assigns an option no Battalion schema has.
//!
//! The Battalion rules take the text of a configuration, so that they apply to a documentation
//! block as well as to a file.
//!
//! DOCS-18 (plan 14): the same rules hold for every Battalion configuration on a page under
//! `docs/src/` and in `examples/README.md`, and for every `battalion run` command in the code
//! blocks and inline code of those pages. A Battalion block is a `yaml` block whose top level has
//! a `type` naming an orchestration pattern, or a list only a Battalion has (`paladins`,
//! `experts`, ...). The usage page's table of what each type does is compared with the binary,
//! which is run with a clean environment on the shipped examples; no run reaches a provider.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use paladin::application::cli::config::battalion_config::{BattalionYamlConfig, PaladinReference};
use paladin::application::cli::config::paladin_config::Validate;
use paladin::application::cli::config::{load_battalion_config, load_paladin_config};
use paladin::application::cli::templates::battalion_template::generate_battalion_template;
use serde_yaml::Value;

/// The accepted keys of a schema: for the mapping at a dotted path, the keys read from it.
/// `[]` stands for "each element of the sequence". A mapping whose path has no row is not
/// looked into.
type KeyTable = &'static [(&'static str, &'static [&'static str])];

/// The keys of `PaladinYamlConfig` (`src/application/cli/config/paladin_config.rs`) and of the
/// `AutonomousConfig` it embeds. The loader ignores every other key.
const PALADIN_KEYS: KeyTable = &[
    (
        "",
        &[
            "name",
            "system_prompt",
            "model",
            "temperature",
            "max_loops",
            "timeout_seconds",
            "stop_words",
            "provider",
            "garrison",
            "arsenal",
            "autonomous",
            "vision_enabled",
            "images",
            "documents",
        ],
    ),
    ("provider", &["type"]),
    ("garrison", &["type", "config"]),
    ("garrison.config", &["max_entries", "path"]),
    ("arsenal", &["mcp_servers"]),
    (
        "arsenal.mcp_servers[]",
        &[
            "name",
            "type",
            "command",
            "args",
            "endpoint",
            "auth_token_env",
        ],
    ),
    (
        "autonomous",
        &[
            "planning",
            "prompt_generation",
            "dynamic_temperature",
            "handoffs",
        ],
    ),
    ("autonomous.planning", &["enabled", "max_subtasks"]),
    ("autonomous.prompt_generation", &["enabled", "description"]),
    ("autonomous.dynamic_temperature", &["enabled", "min", "max"]),
    (
        "autonomous.handoffs",
        &["enabled", "strategy", "max_depth", "retry"],
    ),
    (
        "autonomous.handoffs.retry",
        &["max_retries", "initial_backoff_ms", "backoff_multiplier"],
    ),
];

/// A minimal valid configuration, under which a `garrison` or `arsenal` fragment is checked.
const FRAGMENT_BASE: &str = "name: \"fragment-base\"\n\
                             system_prompt: \"You are a helpful assistant.\"\n\
                             model: \"gpt-4o-mini\"\n\
                             provider:\n  type: openai\n";

/// Pages (relative to `docs/src/`) on which a fragment is checked.
const FRAGMENT_PAGES: &[&str] = &["appendix/cli-configuration.md", "appendix/cli-usage.md"];

/// Pages that must yield at least one block, so that a broken extractor or a renamed page
/// cannot turn the test green.
const REQUIRED_PAGES: &[&str] = &[
    "appendix/cli-configuration.md",
    "appendix/cli-usage.md",
    "appendix/sentinel.md",
];

/// A documented block that may fail, and only in the stated way.
struct Exemption {
    /// Page, relative to `docs/src/`.
    page: &'static str,
    /// The first non-empty line of the block.
    first_line: &'static str,
    /// The single error the rules must report for it.
    expected: &'static str,
    /// Why the block stays as it is.
    reason: &'static str,
}

/// The loader checks that every `images` and `documents` path exists. These blocks name files
/// the reader supplies. Every other rule, and everything the loader validates before the image
/// paths, still applies to them.
const DOC_EXEMPTIONS: &[Exemption] = &[
    Exemption {
        page: "appendix/sentinel.md",
        first_line: "# vision_config.yaml",
        expected: "Invalid file path './photos/sample1.jpg': Image file not found: \
                   ./photos/sample1.jpg",
        reason: "names the reader's own image files",
    },
    Exemption {
        page: "appendix/sentinel.md",
        first_line: "# advanced_vision_config.yaml",
        expected: "Invalid file path './data/medical_scan.jpg': Image file not found: \
                   ./data/medical_scan.jpg",
        reason: "names the reader's own image and document files",
    },
];

/// One block to check.
#[derive(Debug)]
struct Block {
    /// Page, relative to `docs/src/`.
    page: String,
    /// 1-based line of the fence (or of the heredoc) that opens the block.
    line: usize,
    /// First non-empty line of the block.
    first_line: String,
    /// The configuration text handed to the rules.
    config: String,
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The keys written at column 0, read from the text so that a block with a YAML error still
/// counts as a configuration and is reported by the loader.
fn top_level_keys(body: &str) -> Vec<&str> {
    body.lines()
        .filter_map(|line| {
            let (key, rest) = line.split_once(':')?;
            let is_key = !key.is_empty()
                && !key.starts_with(['-', '#'])
                && key
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                && (rest.is_empty() || rest.starts_with(' '));
            is_key.then_some(key)
        })
        .collect()
}

fn is_paladin_config(body: &str) -> bool {
    let keys = top_level_keys(body);
    keys.contains(&"name") && keys.contains(&"system_prompt")
}

fn is_fragment(body: &str) -> bool {
    let keys = top_level_keys(body);
    !keys.is_empty() && keys.iter().all(|k| *k == "garrison" || *k == "arsenal")
}

/// Every fenced block of a Markdown page as (1-based fence line, language, body).
fn fenced_blocks(markdown: &str) -> Vec<(usize, String, Vec<String>)> {
    let mut blocks = Vec::new();
    let mut lines = markdown.lines().enumerate();
    while let Some((index, line)) = lines.next() {
        let trimmed = line.trim_start();
        let Some(mark) = trimmed.chars().next().filter(|c| *c == '`' || *c == '~') else {
            continue;
        };
        let length = trimmed.chars().take_while(|c| *c == mark).count();
        if length < 3 {
            continue;
        }
        let indent = line.len() - trimmed.len();
        let language = trimmed[length..]
            .split([' ', ',', '{'])
            .next()
            .unwrap_or_default()
            .to_string();
        let mut body = Vec::new();
        for (_, inner) in lines.by_ref() {
            let closing = inner.trim();
            if closing.len() >= length && closing.chars().all(|c| c == mark) {
                break;
            }
            let strip = inner.len() - inner.trim_start_matches(' ').len();
            body.push(inner[strip.min(indent)..].to_string());
        }
        blocks.push((index + 1, language, body));
    }
    blocks
}

/// The delimiter of a here-document opened by this shell line, if any.
fn heredoc_delimiter(line: &str) -> Option<&str> {
    let (_, after) = line.split_once("<<")?;
    let word = after
        .trim_start_matches('-')
        .split_whitespace()
        .next()?
        .trim_matches(['\'', '"']);
    (!word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .then_some(word)
}

/// The configurations and fragments of one page.
fn blocks_of(page: &str, markdown: &str) -> Vec<Block> {
    let mut found = Vec::new();
    let mut push = |line: usize, body: &[String]| {
        let text = format!("{}\n", body.join("\n"));
        let first_line = body
            .iter()
            .map(|l| l.trim())
            .find(|l| !l.is_empty())
            .unwrap_or_default()
            .to_string();
        let config = if is_paladin_config(&text) {
            text
        } else if FRAGMENT_PAGES.contains(&page) && is_fragment(&text) {
            format!("{FRAGMENT_BASE}{text}")
        } else {
            return;
        };
        found.push(Block {
            page: page.to_string(),
            line,
            first_line,
            config,
        });
    };

    for (line, body) in yaml_documents(markdown) {
        push(line, &body);
    }
    found
}

/// The YAML documents of a Markdown page as (1-based line that opens the document, its lines):
/// each `yaml` fence, and each here-document of a shell fence.
fn yaml_documents(markdown: &str) -> Vec<(usize, Vec<String>)> {
    let mut documents = Vec::new();
    for (line, language, body) in fenced_blocks(markdown) {
        match language.as_str() {
            "yaml" | "yml" => documents.push((line, body)),
            "bash" | "sh" | "shell" => {
                let mut lines = body.iter().enumerate();
                while let Some((offset, shell_line)) = lines.next() {
                    let Some(delimiter) = heredoc_delimiter(shell_line) else {
                        continue;
                    };
                    let mut document = Vec::new();
                    for (_, inner) in lines.by_ref() {
                        if inner.trim() == delimiter {
                            break;
                        }
                        document.push(inner.clone());
                    }
                    documents.push((line + offset + 1, document));
                }
            }
            _ => {}
        }
    }
    documents
}

fn markdown_pages(directory: &Path, pages: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", directory.display()));
    for entry in entries {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            markdown_pages(&path, pages);
        } else if path.extension().is_some_and(|e| e == "md") {
            pages.push(path);
        }
    }
}

/// Every configuration and fragment under `docs/src/`.
fn documented_blocks() -> Vec<Block> {
    let docs = manifest_dir().join("docs/src");
    let mut pages = Vec::new();
    markdown_pages(&docs, &mut pages);
    pages.sort();
    pages
        .iter()
        .flat_map(|path| {
            let page = path
                .strip_prefix(&docs)
                .expect("page under docs/src")
                .to_string_lossy()
                .replace('\\', "/");
            let markdown = fs::read_to_string(path)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            blocks_of(&page, &markdown)
        })
        .collect()
}

/// Every key of `value` that the table does not list, as a dotted path.
fn unknown_keys(value: &Value, path: &str, table: KeyTable, unknown: &mut Vec<String>) {
    match value {
        Value::Mapping(mapping) => {
            let Some((_, accepted)) = table.iter().find(|(row, _)| *row == path) else {
                return;
            };
            for (key, child) in mapping {
                let name = key
                    .as_str()
                    .map_or_else(|| format!("{key:?}"), String::from);
                let child_path = if path.is_empty() {
                    name.clone()
                } else {
                    format!("{path}.{name}")
                };
                if accepted.contains(&name.as_str()) {
                    unknown_keys(child, &child_path, table, unknown);
                } else {
                    unknown.push(child_path);
                }
            }
        }
        Value::Sequence(items) => {
            let item_path = format!("{path}[]");
            for item in items {
                unknown_keys(item, &item_path, table, unknown);
            }
        }
        _ => {}
    }
}

fn check_keys(document: &Value, table: KeyTable) -> Result<(), String> {
    let mut unknown = Vec::new();
    unknown_keys(document, "", table, &mut unknown);
    if unknown.is_empty() {
        return Ok(());
    }
    let names: Vec<String> = unknown.iter().map(|k| format!("`{k}`")).collect();
    Err(format!("keys paladin-cli ignores: {}", names.join(", ")))
}

fn check_sqlite_path(document: &Value) -> Result<(), String> {
    let garrison = &document["garrison"];
    let is_sqlite = garrison["type"].as_str() == Some("sqlite");
    let has_path = garrison["config"]["path"]
        .as_str()
        .is_some_and(|path| !path.trim().is_empty());
    if is_sqlite && !has_path {
        return Err("a sqlite garrison needs `garrison.config.path`".to_string());
    }
    Ok(())
}

fn check_transport(document: &Value) -> Result<(), String> {
    let retired = document["arsenal"]["mcp_servers"]
        .as_sequence()
        .is_some_and(|servers| servers.iter().any(|s| s["type"].as_str() == Some("sse")));
    if retired {
        return Err(
            "the `sse` server type is retired and fails at connect time; use `streamable_http`"
                .to_string(),
        );
    }
    Ok(())
}

/// The loader's error with its whole cause chain: `InvalidYaml` alone does not name the field.
fn check_loads(config: &str) -> Result<(), String> {
    let directory = tempfile::tempdir().map_err(|e| e.to_string())?;
    let path = directory.path().join("paladin.yaml");
    fs::write(&path, config).map_err(|e| e.to_string())?;
    load_paladin_config(&path)
        .map(|_| ())
        .map_err(|error| error_chain(&error))
}

fn error_chain(error: &dyn std::error::Error) -> String {
    let mut message = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        message = format!("{message}: {cause}");
        source = cause.source();
    }
    message
}

/// All rules for one Paladin configuration; every broken rule is reported.
fn paladin_errors(config: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if let Ok(document) = serde_yaml::from_str::<Value>(config) {
        errors.extend(check_keys(&document, PALADIN_KEYS).err());
        errors.extend(check_sqlite_path(&document).err());
        errors.extend(check_transport(&document).err());
    }
    errors.extend(check_loads(config).err());
    errors
}

fn check_paladin(config: &str) -> Result<(), String> {
    let errors = paladin_errors(config);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

#[test]
fn documented_paladin_configs_load() {
    let blocks = documented_blocks();
    for page in REQUIRED_PAGES {
        assert!(
            blocks.iter().any(|b| b.page == *page),
            "no Paladin configuration found on docs/src/{page}; the extractor or the page changed"
        );
    }

    let mut failures = Vec::new();
    for exemption in DOC_EXEMPTIONS {
        let matches = blocks
            .iter()
            .filter(|b| b.page == exemption.page && b.first_line == exemption.first_line)
            .count();
        if matches != 1 {
            failures.push(format!(
                "exemption `{}` on docs/src/{} ({}) matches {matches} blocks, not 1",
                exemption.first_line, exemption.page, exemption.reason
            ));
        }
    }

    for block in &blocks {
        let exemption = DOC_EXEMPTIONS
            .iter()
            .find(|e| e.page == block.page && e.first_line == block.first_line);
        let errors = paladin_errors(&block.config);
        let as_expected = match exemption {
            Some(e) => errors == [e.expected],
            None => errors.is_empty(),
        };
        if !as_expected {
            failures.push(format!(
                "docs/src/{}:{}: {}",
                block.page,
                block.line,
                if errors.is_empty() {
                    "loads although it is exempted; remove the exemption".to_string()
                } else {
                    errors.join("; ")
                }
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {} documented Paladin configurations are wrong:\n{}",
        failures.len(),
        blocks.len(),
        failures.join("\n")
    );
}

/// The files of `examples/cli_configs/` that configure a Battalion. Every other file there must
/// be named `*paladin*`, `vision_*` or `document_*` and is checked as a Paladin configuration.
const BATTALION_EXAMPLES: &[&str] = &[
    "campaign.yaml",
    "chain_of_command.yaml",
    "conclave_code_review.yaml",
    "conclave_expert_panel.yaml",
    "formation.yaml",
    "maneuver.yaml",
    "phalanx.yaml",
];

/// The shipped examples that ask the reader for their own files: (file, the single error the
/// rules may report for it).
const EXAMPLE_EXEMPTIONS: &[(&str, &str)] = &[
    (
        "document_processing.yaml",
        "Invalid file path '/path/to/report.pdf': Document file not found: /path/to/report.pdf",
    ),
    (
        "vision_document_combined.yaml",
        "Invalid file path '/path/to/diagram.png': Image file not found: /path/to/diagram.png",
    ),
    (
        "vision_multiple_images.yaml",
        "Invalid file path '/path/to/image1.jpg': Image file not found: /path/to/image1.jpg",
    ),
    (
        "vision_single_image.yaml",
        "Invalid file path '/path/to/your/image.png': Image file not found: \
         /path/to/your/image.png",
    ),
];

fn is_paladin_example(name: &str) -> bool {
    name.contains("paladin") || name.starts_with("vision_") || name.starts_with("document_")
}

/// The Paladin examples as (file name, contents), after checking that every file in the
/// directory is in exactly one of the two groups.
fn paladin_examples() -> Vec<(String, String)> {
    let directory = manifest_dir().join("examples/cli_configs");
    let mut names: Vec<String> = fs::read_dir(&directory)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", directory.display()))
        .map(|entry| {
            entry
                .expect("directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();

    for battalion in BATTALION_EXAMPLES {
        assert!(
            names.iter().any(|n| n == battalion),
            "{battalion} is listed as a Battalion example and does not exist"
        );
    }
    let mut paladins = Vec::new();
    for name in names {
        let listed = BATTALION_EXAMPLES.contains(&name.as_str());
        assert!(
            listed != is_paladin_example(&name),
            "examples/cli_configs/{name} must be either a Paladin file (`*paladin*`, `vision_*`, \
             `document_*`) or listed in BATTALION_EXAMPLES"
        );
        if !listed {
            let contents = fs::read_to_string(directory.join(&name))
                .unwrap_or_else(|e| panic!("cannot read {name}: {e}"));
            paladins.push((name, contents));
        }
    }
    assert!(!paladins.is_empty(), "no Paladin example found");
    paladins
}

#[test]
fn shipped_paladin_examples_load() {
    let examples = paladin_examples();
    let mut failures = Vec::new();
    for (file, _) in EXAMPLE_EXEMPTIONS {
        if !examples.iter().any(|(name, _)| name == file) {
            failures.push(format!("the exemption for {file} matches no file"));
        }
    }
    for (name, contents) in &examples {
        let errors = paladin_errors(contents);
        let as_expected = match EXAMPLE_EXEMPTIONS.iter().find(|(file, _)| file == name) {
            Some((_, expected)) => errors == [*expected],
            None => errors.is_empty(),
        };
        if !as_expected {
            failures.push(format!(
                "examples/cli_configs/{name}: {}",
                if errors.is_empty() {
                    "loads although it is exempted; remove the exemption".to_string()
                } else {
                    errors.join("; ")
                }
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} shipped Paladin examples are wrong:\n{}",
        failures.len(),
        examples.len(),
        failures.join("\n")
    );
}

/// A commented alternative is copied by removing the `#`, so it must use the loader's keys too.
/// Returns what is wrong with a line, commented out or not.
fn wrong_in_line(line: &str) -> Option<&'static str> {
    let unquoted = line.replace(['"', '\''], "");
    if unquoted.contains("garrison_type") {
        Some("`garrison_type`; the key is `type` under `garrison`")
    } else if unquoted.contains("ttl_seconds") {
        Some("`ttl_seconds`; entries do not expire")
    } else if unquoted.contains("user_name") {
        Some("`user_name`; the loader ignores it")
    } else if unquoted.contains("type: sse") {
        Some("the retired `sse` server type; use `streamable_http`")
    } else {
        None
    }
}

#[test]
fn example_comments_use_the_loader_keys() {
    let mut failures = Vec::new();
    let mut report = |name: &str, index: usize, wrong: &str| {
        failures.push(format!(
            "examples/cli_configs/{name}:{}: {wrong}",
            index + 1
        ));
    };
    for (name, contents) in paladin_examples() {
        for (index, line) in contents.lines().enumerate() {
            if let Some(wrong) = wrong_in_line(line) {
                report(&name, index, wrong);
            }
        }
    }
    for (name, contents) in battalion_examples() {
        for (index, line) in contents.lines().enumerate() {
            if let Some(wrong) = wrong_in_line(line) {
                report(&name, index, wrong);
            }
            if let Some(wrong) = wrong_in_battalion_line(line) {
                report(&name, index, &wrong);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn planted_wrong_keys_in_comments_are_found() {
    for line in [
        "#   garrison_type: sqlite",
        "  ttl_seconds: 60",
        "user_name: \"User\"",
        "#       type: \"sse\"",
    ] {
        assert!(wrong_in_line(line).is_some(), "not found: {line}");
    }
    assert_eq!(wrong_in_line("#   type: sqlite"), None);
}

/// A valid configuration with `extra` appended.
fn planted(extra: &str) -> String {
    format!("{FRAGMENT_BASE}{extra}")
}

#[test]
fn a_valid_configuration_passes_every_rule() {
    let config = planted(
        "garrison:\n  type: sqlite\n  config:\n    path: ./memory.db\n    max_entries: 10\n\
         arsenal:\n  mcp_servers:\n    - name: a\n      type: stdio\n      command: uvx\n",
    );
    assert_eq!(check_paladin(&config), Ok(()));
}

#[test]
fn planted_llm_block_is_refused() {
    let old_basic = "name: \"my-agent\"\nsystem_prompt: \"You are helpful.\"\nllm:\n  \
                     provider: \"openai\"\n  model: \"gpt-4o-mini\"\n";
    let error = check_paladin(old_basic).expect_err("the old basic block must fail");
    assert!(error.contains("missing field `model`"), "{error}");
    assert!(error.contains("`llm`"), "{error}");
}

#[test]
fn planted_flat_sqlite_path_is_refused() {
    let config = planted("garrison:\n  type: sqlite\n  path: ./memory.db\n");
    let error = check_paladin(&config).expect_err("a flat path must fail");
    assert!(error.contains("`garrison.path`"), "{error}");
    assert!(error.contains("`garrison.config.path`"), "{error}");
}

#[test]
fn planted_flat_max_entries_is_refused() {
    let config = planted("garrison:\n  type: in_memory\n  max_entries: 1000\n");
    let error = check_paladin(&config).expect_err("a flat max_entries must fail");
    assert!(error.contains("`garrison.max_entries`"), "{error}");
}

#[test]
fn planted_unknown_keys_are_named_at_every_level() {
    let config = planted(
        "  api_key: x\nuser_name: u\ngarrison:\n  type: in_memory\n  config:\n    ttl_seconds: 1\n\
         arsenal:\n  mcp_servers:\n    - name: a\n      type: stdio\n      command: uvx\n      \
         description: d\n",
    );
    let error = check_paladin(&config).expect_err("unknown keys must fail");
    for key in [
        "`provider.api_key`",
        "`user_name`",
        "`garrison.config.ttl_seconds`",
        "`arsenal.mcp_servers[].description`",
    ] {
        assert!(error.contains(key), "{key} is not named: {error}");
    }
}

#[test]
fn planted_sse_server_is_refused() {
    let config = planted(
        "arsenal:\n  mcp_servers:\n    - name: a\n      type: sse\n      \
         endpoint: https://example.com/mcp\n",
    );
    let error = check_paladin(&config).expect_err("sse must fail");
    assert!(error.contains("streamable_http"), "{error}");
}

#[test]
fn blocks_are_found_in_fences_lists_and_heredocs() {
    let markdown = "\
```yaml
name: a
system_prompt: b
```

1. In a list:

   ```yml
   garrison:
     type: in_memory
   ```

```bash
cat > agent.yaml << 'EOF'
name: c
system_prompt: d
EOF
```

```yaml
type: formation
name: e
```
";
    let blocks = blocks_of("appendix/cli-usage.md", markdown);
    let lines: Vec<usize> = blocks.iter().map(|b| b.line).collect();
    assert_eq!(lines, [1, 8, 14]);
    assert!(blocks[1].config.starts_with(FRAGMENT_BASE));
    assert!(blocks[1].config.ends_with("garrison:\n  type: in_memory\n"));

    let elsewhere = blocks_of("user-guides/other.md", markdown);
    assert_eq!(elsewhere.len(), 2, "fragments count on the CLI pages only");
}

/// The key table is a hand copy of the schema. A field added to `PaladinYamlConfig` fails the
/// struct literal below at compile time; a key removed from it fails the assertion.
#[test]
fn the_accepted_keys_are_the_keys_of_paladin_yaml_config() {
    use paladin::application::cli::config::paladin_config::{
        ArsenalConfig, GarrisonConfig, GarrisonTypeConfig, McpServerConfig, PaladinYamlConfig,
        ProviderConfig,
    };

    let mut autonomous = serde_yaml::from_str::<PaladinYamlConfig>(FRAGMENT_BASE)
        .expect("base parses")
        .autonomous
        .unwrap_or_default();
    autonomous.prompt_generation.description = Some("d".to_string());

    let config = PaladinYamlConfig {
        name: "n".to_string(),
        system_prompt: "s".to_string(),
        model: "m".to_string(),
        temperature: 0.5,
        max_loops: serde_yaml::from_str("1").expect("max_loops"),
        timeout_seconds: 1,
        stop_words: vec!["x".to_string()],
        provider: ProviderConfig {
            provider_type: "openai".to_string(),
        },
        garrison: Some(GarrisonConfig {
            garrison_type: "sqlite".to_string(),
            config: Some(GarrisonTypeConfig {
                max_entries: Some(1),
                path: Some("p".to_string()),
            }),
        }),
        arsenal: Some(ArsenalConfig {
            mcp_servers: vec![McpServerConfig {
                name: "a".to_string(),
                server_type: "stdio".to_string(),
                command: Some("c".to_string()),
                args: Some(vec![]),
                endpoint: Some("e".to_string()),
                auth_token_env: Some("V".to_string()),
            }],
        }),
        autonomous: Some(autonomous),
        vision_enabled: false,
        images: vec![],
        documents: vec![],
    };
    let serialized = serde_yaml::to_value(&config).expect("serialize");

    assert_eq!(check_keys(&serialized, PALADIN_KEYS), Ok(()));
    for (path, keys) in PALADIN_KEYS {
        let mapping =
            path.split('.')
                .filter(|part| !part.is_empty())
                .fold(&serialized, |value, part| match part.strip_suffix("[]") {
                    Some(list) => &value[list][0],
                    None => &value[part],
                });
        for key in *keys {
            // `auth_token_env` is read and never written back.
            if *key != "auth_token_env" {
                assert!(
                    !mapping[*key].is_null(),
                    "`{path}.{key}` is accepted by the test but is not a field of the schema"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Battalion configurations (DOCS-18)
// ---------------------------------------------------------------------------------------------

/// The keys of each variant of `BattalionYamlConfig`
/// (`src/application/cli/config/battalion_config.rs`), by `type`: the keys of the document, of a
/// Campaign node and of a Campaign edge. A Paladin entry is checked with `PALADIN_KEYS`. The
/// loader ignores every other key.
const BATTALION_KEYS: &[(&str, KeyTable)] = &[
    (
        "formation",
        &[("", &["type", "name", "paladins", "pass_output_to_next"])],
    ),
    ("phalanx", &[("", &["type", "name", "paladins", "inputs"])]),
    (
        "campaign",
        &[
            ("", &["type", "name", "nodes", "edges", "start_node"]),
            ("nodes[]", &["id", "paladin"]),
            ("edges[]", &["from", "to"]),
        ],
    ),
    (
        "chain-of-command",
        &[("", &["type", "name", "commander", "delegates"])],
    ),
    (
        "conclave",
        &[(
            "",
            &[
                "type",
                "name",
                "experts",
                "aggregator",
                "timeout_seconds",
                "retry_attempts",
                "synthesis_prompt",
                "include_expert_names",
                "max_expert_output_tokens",
                "observability_level",
            ],
        )],
    ),
    (
        "maneuver",
        &[("", &["type", "name", "flow", "paladins", "visualize"])],
    ),
];

/// Where the Battalion schemas hold Paladin entries.
const ENTRY_PLACES: &[&str] = &[
    "paladins[]",
    "nodes[].paladin",
    "commander",
    "delegates[]",
    "experts[]",
    "aggregator",
];

/// Fields of a Paladin entry that load and that `battalion run` does not apply:
/// `build_paladin_from_reference` (`src/application/cli/commands/battalion.rs`) takes the name,
/// prompt, model, temperature, loops and stop words. It reads the provider too, to refuse another
/// one; see [`RUN_PROVIDER`]. It also hands `timeout_seconds` to the builder, which drops it. A
/// Conclave's top-level `timeout_seconds` is another setting, and is applied.
const UNAPPLIED_ENTRY_KEYS: &[&str] = &[
    "timeout_seconds",
    "garrison",
    "arsenal",
    "autonomous",
    "vision_enabled",
    "images",
    "documents",
];

/// The one provider a Battalion entry may name: `battalion run` refuses an entry that names
/// another (`tests/cli/battalion_provider_test.rs`).
const RUN_PROVIDER: &str = "openai";

/// The other values the loader accepts for `provider.type`.
const REFUSED_PROVIDERS: &[&str] = &["anthropic", "deepseek"];

/// Options that no Battalion schema has: the commented alternatives and the `config` block that
/// earlier versions of the shipped files held. A loader key does not belong here.
const UNKNOWN_BATTALION_OPTIONS: &[&str] = &[
    "error_handling",
    "retry_failed_nodes",
    "max_retries",
    "continue_on_error",
    "conditions",
    "evaluate",
    "delegation_strategy",
    "mode",
    "max_parallel",
    "confidence_threshold",
    "config",
    "error_strategy",
    "output_format",
    "pass_output_as_input",
    "collect_timing_metrics",
    "output_separator",
];

fn keys_of_type(battalion_type: &str) -> Option<KeyTable> {
    // The loader reads the underscore spelling too.
    let battalion_type = if battalion_type == "chain_of_command" {
        "chain-of-command"
    } else {
        battalion_type
    };
    BATTALION_KEYS
        .iter()
        .find(|(name, _)| *name == battalion_type)
        .map(|(_, table)| *table)
}

/// The values at a dotted path; `[]` stands for "each element of the sequence". The empty path
/// is the value itself.
fn values_at<'a>(value: &'a Value, path: &str) -> Vec<&'a Value> {
    path.split('.')
        .filter(|part| !part.is_empty())
        .fold(vec![value], |values, part| {
            values
                .into_iter()
                .flat_map(|value| match part.strip_suffix("[]") {
                    Some(list) => value[list]
                        .as_sequence()
                        .map(|items| items.iter().collect::<Vec<_>>())
                        .unwrap_or_default(),
                    None => value.get(part).into_iter().collect(),
                })
                .collect()
        })
}

/// One Paladin entry: the mapping that holds the Paladin's fields (none for a `file:` entry),
/// and the keys beside them that the loader ignores.
fn entry_fields(entry: &Value) -> (Option<&Value>, Vec<String>) {
    let (fields, read_key) = if entry.get("file").is_some() {
        (None, "file")
    } else if entry.get("inline").is_some() && entry.get("system_prompt").is_none() {
        (entry.get("inline"), "inline")
    } else {
        return (Some(entry), Vec::new());
    };
    let ignored = entry
        .as_mapping()
        .map(|mapping| {
            mapping
                .keys()
                .filter_map(Value::as_str)
                .filter(|key| *key != read_key)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    (fields, ignored)
}

/// The keys the loader ignores, the providers `battalion run` refuses and the settings it does
/// not apply.
fn check_battalion_settings(document: &Value) -> Vec<String> {
    let mut ignored = Vec::new();
    let mut unapplied = Vec::new();
    let mut refused = Vec::new();

    if let Some(table) = document["type"].as_str().and_then(keys_of_type) {
        unknown_keys(document, "", table, &mut ignored);
    }
    for place in ENTRY_PLACES {
        for entry in values_at(document, place) {
            let (fields, beside) = entry_fields(entry);
            ignored.extend(beside.iter().map(|key| format!("{place}.{key}")));
            let Some(fields) = fields else {
                continue;
            };
            let mut unknown = Vec::new();
            unknown_keys(fields, "", PALADIN_KEYS, &mut unknown);
            ignored.extend(unknown.iter().map(|key| format!("{place}.{key}")));
            unapplied.extend(
                UNAPPLIED_ENTRY_KEYS
                    .iter()
                    .filter(|key| fields.get(**key).is_some())
                    .map(|key| format!("{place}.{key}")),
            );
            if let Some(provider) = fields["provider"]["type"].as_str()
                && provider != RUN_PROVIDER
            {
                refused.push(format!("{place}.provider.type: {provider}"));
            }
        }
    }
    if document.get("inputs").is_some() {
        unapplied.push("inputs".to_string());
    }
    if document["pass_output_to_next"].as_bool() == Some(false) {
        unapplied.push("pass_output_to_next: false".to_string());
    }

    let list = |names: &[String]| {
        let quoted: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
        quoted.join(", ")
    };
    let mut errors = Vec::new();
    if !ignored.is_empty() {
        errors.push(format!("keys paladin-cli ignores: {}", list(&ignored)));
    }
    if !refused.is_empty() {
        errors.push(format!(
            "providers `battalion run` refuses: {}",
            list(&refused)
        ));
    }
    if !unapplied.is_empty() {
        errors.push(format!(
            "settings `battalion run` loads and does not apply: {}",
            list(&unapplied)
        ));
    }
    errors
}

fn paladin_references(config: &BattalionYamlConfig) -> Vec<&PaladinReference> {
    match config {
        BattalionYamlConfig::Formation(c) => c.paladins.iter().collect(),
        BattalionYamlConfig::Phalanx(c) => c.paladins.iter().collect(),
        BattalionYamlConfig::Campaign(c) => c.nodes.iter().map(|node| &node.paladin).collect(),
        BattalionYamlConfig::ChainOfCommand(c) => {
            std::iter::once(&c.commander).chain(&c.delegates).collect()
        }
        BattalionYamlConfig::Conclave(c) => c
            .experts
            .iter()
            .chain(std::iter::once(&c.aggregator))
            .collect(),
        BattalionYamlConfig::Maneuver(c) => c.paladins.iter().collect(),
    }
}

fn load_battalion_text(config: &str) -> Result<BattalionYamlConfig, String> {
    let directory = tempfile::tempdir().map_err(|e| e.to_string())?;
    let path = directory.path().join("battalion.yaml");
    fs::write(&path, config).map_err(|e| e.to_string())?;
    load_battalion_config(&path).map_err(|error| error_chain(&error))
}

/// All rules for one Battalion configuration; every broken rule is reported.
fn battalion_errors(config: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let document = serde_yaml::from_str::<Value>(config).ok();
    if let Some(document) = &document {
        errors.extend(check_battalion_settings(document));
    }
    match load_battalion_text(config) {
        Ok(loaded) => {
            let written = document.as_ref().and_then(|d| d["type"].as_str());
            if written != Some(loaded.battalion_type()) {
                errors.push(format!(
                    "the type is written `{}`; write `{}`",
                    written.unwrap_or_default(),
                    loaded.battalion_type()
                ));
            }
            // `load_battalion_config` does not validate the inline Paladins.
            for reference in paladin_references(&loaded) {
                if let PaladinReference::Inline(paladin) = reference
                    && let Err(error) = paladin.validate()
                {
                    errors.push(format!(
                        "Paladin `{}`: {}",
                        paladin.name,
                        error_chain(&error)
                    ));
                }
            }
        }
        Err(error) => errors.push(error),
    }
    errors
}

/// The key a line assigns, with any comment and list markers removed.
fn assigned_key(line: &str) -> Option<(&str, &str)> {
    let (key, rest) = line.trim_start_matches([' ', '#', '-']).split_once(':')?;
    let is_key = !key.is_empty()
        && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && (rest.is_empty() || rest.starts_with(' '));
    is_key.then(|| (key, rest.trim()))
}

/// Whether a line, commented out or not, is written below the top level of its document.
fn is_nested(line: &str) -> bool {
    let body = line
        .strip_prefix('#')
        .map_or(line, |comment| comment.strip_prefix(' ').unwrap_or(comment));
    body.starts_with([' ', '-'])
}

/// What is wrong with a line of a Battalion file, commented out or not.
fn wrong_in_battalion_line(line: &str) -> Option<String> {
    let (key, value) = assigned_key(line)?;
    if UNKNOWN_BATTALION_OPTIONS.contains(&key) {
        Some(format!("`{key}`; no Battalion schema has it"))
    } else if key == "timeout_seconds" {
        // At the top level it is the Conclave setting, which is applied.
        is_nested(line).then(|| format!("`{key}` of a Paladin; `battalion run` does not apply it"))
    } else if UNAPPLIED_ENTRY_KEYS.contains(&key) || key == "inputs" {
        Some(format!("`{key}`; `battalion run` does not apply it"))
    } else if key == "type" && REFUSED_PROVIDERS.contains(&value.trim_matches(['"', '\''])) {
        Some(format!("`type: {value}`; `battalion run` refuses it"))
    } else if key == "pass_output_to_next" && value.starts_with("false") {
        Some("`pass_output_to_next: false`; `battalion run` does not apply it".to_string())
    } else {
        None
    }
}

/// Each `paladin-cli battalion run` command of a text that names a configuration, as (1-based
/// line it starts on, its words). `\` continuation lines are joined and comment markers removed,
/// so that a command in a YAML comment and one in a code block read the same. A mention of the
/// command without `-c` or `--config` is no command line.
fn run_commands(text: &str) -> Vec<(usize, Vec<String>)> {
    let mut commands = Vec::new();
    let mut lines = text.lines().enumerate();
    let uncomment = |line: &str| line.trim().trim_start_matches('#').trim().to_string();
    while let Some((index, line)) = lines.next() {
        let mut joined = uncomment(line);
        while let Some(head) = joined.strip_suffix('\\') {
            let head = head.to_string();
            match lines.next() {
                Some((_, next)) => joined = format!("{head} {}", uncomment(next)),
                None => joined = head,
            }
        }
        for (start, _) in joined.match_indices("paladin-cli battalion run") {
            // Inline code ends at its backtick, a command at a shell operator or a comment.
            let command = joined[start..].split('`').next().unwrap_or_default();
            let words: Vec<String> = command
                .split_whitespace()
                .take_while(|w| !matches!(*w, "|" | "&&" | ";" | "#"))
                .map(String::from)
                .collect();
            let names_a_configuration = words
                .iter()
                .any(|w| w == "-c" || w == "--config" || w.starts_with("--config="));
            if names_a_configuration {
                commands.push((index + 1, words));
            }
        }
    }
    commands
}

/// What the binary would refuse in a `battalion run` command. With `expected` the type must be
/// that one; without it any type, a placeholder such as `<type>` included, will do.
fn usage_errors(words: &[String], expected: Option<&str>) -> Vec<String> {
    let mut errors = Vec::new();
    let given = words.iter().enumerate().find_map(|(index, word)| {
        if word == "-t" || word == "--type" {
            words.get(index + 1).map(String::as_str)
        } else {
            word.strip_prefix("--type=")
        }
    });
    match (given, expected) {
        (None, _) => errors.push("no `-t`/`--type`, which `battalion run` requires".to_string()),
        (Some(given), Some(expected)) if given != expected => {
            errors.push(format!("says `-t {given}` for a `{expected}` file"));
        }
        _ => {}
    }
    if words
        .iter()
        .any(|w| w.starts_with("-i") || w == "--input" || w.starts_with("--input="))
    {
        errors.push("`battalion run` has no input flag".to_string());
    }
    errors
}

/// Every file of `examples/cli_configs/` as (file name, contents).
fn example_files() -> Vec<(String, String)> {
    let directory = manifest_dir().join("examples/cli_configs");
    let mut files: Vec<(String, String)> = fs::read_dir(&directory)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", directory.display()))
        .map(|entry| {
            let entry = entry.expect("directory entry");
            let name = entry.file_name().to_string_lossy().into_owned();
            let contents = fs::read_to_string(entry.path())
                .unwrap_or_else(|e| panic!("cannot read {name}: {e}"));
            (name, contents)
        })
        .collect();
    files.sort();
    files
}

/// The shipped Battalion examples. At least seven, so that a shortened list or a renamed file
/// cannot turn a test green.
fn battalion_examples() -> Vec<(String, String)> {
    let examples: Vec<(String, String)> = example_files()
        .into_iter()
        .filter(|(name, _)| BATTALION_EXAMPLES.contains(&name.as_str()))
        .collect();
    assert!(
        examples.len() >= 7,
        "only {} Battalion examples found",
        examples.len()
    );
    examples
}

#[test]
fn shipped_battalion_examples_load() {
    let examples = battalion_examples();
    let failures: Vec<String> = examples
        .iter()
        .filter_map(|(name, contents)| {
            let errors = battalion_errors(contents);
            (!errors.is_empty())
                .then(|| format!("examples/cli_configs/{name}: {}", errors.join("; ")))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} shipped Battalion examples are wrong:\n{}",
        failures.len(),
        examples.len(),
        failures.join("\n")
    );
}

#[test]
fn battalion_usage_lines_match_the_cli() {
    let battalions = battalion_examples();
    let mut failures = Vec::new();
    for (name, contents) in example_files() {
        let commands = run_commands(&contents);
        let battalion_type = battalions
            .iter()
            .find(|(battalion, _)| *battalion == name)
            .map(|(_, contents)| {
                let document: Value = serde_yaml::from_str(contents)
                    .unwrap_or_else(|e| panic!("{name} is not YAML: {e}"));
                let written = document["type"].as_str().unwrap_or_default();
                // The spelling of the command, which `battalion run` compares exactly.
                written.replace('_', "-")
            });
        match battalion_type {
            Some(battalion_type) => {
                if commands.is_empty() {
                    failures.push(format!(
                        "examples/cli_configs/{name}: no `battalion run` command found"
                    ));
                }
                for (line, words) in commands {
                    let errors = usage_errors(&words, Some(&battalion_type));
                    if !errors.is_empty() {
                        failures.push(format!(
                            "examples/cli_configs/{name}:{line}: {}",
                            errors.join("; ")
                        ));
                    }
                }
            }
            None => failures.extend(commands.iter().map(|(line, _)| {
                format!("examples/cli_configs/{name}:{line}: `battalion run` on a Paladin file")
            })),
        }
    }
    let pages = documented_pages();
    for required in BATTALION_PAGES {
        let found = pages
            .iter()
            .any(|(page, markdown)| page == required && !page_run_commands(markdown).is_empty());
        if !found {
            failures.push(format!("{required}: no `battalion run` command found"));
        }
    }
    for (page, markdown) in &pages {
        for (line, words) in page_run_commands(markdown) {
            let errors = usage_errors(&words, None);
            if !errors.is_empty() {
                failures.push(format!("{page}:{line}: {}", errors.join("; ")));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---------------------------------------------------------------------------------------------
// Documented Battalion configurations (DOCS-18, plan 14)
// ---------------------------------------------------------------------------------------------

/// The values of a top-level `type` that make a `yaml` block a Battalion block.
const PATTERN_TYPES: &[&str] = &[
    "formation",
    "phalanx",
    "campaign",
    "chain-of-command",
    "chain_of_command",
    "conclave",
    "maneuver",
    "council",
    "grove",
];

/// The top-level keys that make a `yaml` block a Battalion block without such a `type`.
const PATTERN_KEYS: &[&str] = &[
    "paladins",
    "experts",
    "delegates",
    "nodes",
    "participants",
    "trees",
];

/// Pages (relative to the repository) that must yield at least one Battalion block and one
/// `battalion run` command.
const BATTALION_PAGES: &[&str] = &[
    "docs/src/appendix/cli-muster.md",
    "docs/src/appendix/cli-usage.md",
    "docs/src/appendix/conclave-pattern.md",
    "docs/src/appendix/flow-dsl-guide.md",
    "docs/src/user-guides/maneuver-flow-dsl.md",
    "examples/README.md",
];

/// The page on which a block holding only `paladins` is a fragment of a Formation.
const PALADINS_FRAGMENT_PAGE: &str = "docs/src/appendix/cli-usage.md";

/// The number of documented Battalion configurations when the rule was written. Fewer means a
/// page lost one or the extractor no longer finds it.
const DOCUMENTED_BATTALION_BLOCKS: usize = 12;

/// Every page under `docs/src/` and `examples/README.md` as (repository path, contents).
fn documented_pages() -> Vec<(String, String)> {
    let root = manifest_dir();
    let mut paths = Vec::new();
    markdown_pages(&root.join("docs/src"), &mut paths);
    paths.push(root.join("examples/README.md"));
    paths.sort();
    paths
        .iter()
        .map(|path| {
            let page = path
                .strip_prefix(&root)
                .expect("page in the repository")
                .to_string_lossy()
                .replace('\\', "/");
            let markdown = fs::read_to_string(path)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            (page, markdown)
        })
        .collect()
}

/// The unquoted value of a key written at column 0.
fn top_level_value<'a>(body: &'a str, key: &str) -> Option<&'a str> {
    body.lines().find_map(|line| {
        let value = line.strip_prefix(key)?.strip_prefix(':')?;
        let value = value.split(" #").next().unwrap_or_default();
        Some(value.trim().trim_matches(['"', '\'']))
    })
}

/// The Battalion configurations of one page.
fn battalion_blocks_of(page: &str, markdown: &str) -> Vec<Block> {
    yaml_documents(markdown)
        .into_iter()
        .filter_map(|(line, body)| {
            let text = format!("{}\n", body.join("\n"));
            let keys = top_level_keys(&text);
            let by_type =
                top_level_value(&text, "type").is_some_and(|t| PATTERN_TYPES.contains(&t));
            if !by_type && !keys.iter().any(|key| PATTERN_KEYS.contains(key)) {
                return None;
            }
            let first_line = body
                .iter()
                .map(|l| l.trim())
                .find(|l| !l.is_empty())
                .unwrap_or_default()
                .to_string();
            let config = if page == PALADINS_FRAGMENT_PAGE && keys == ["paladins"] {
                format!("type: formation\nname: \"fragment-base\"\n{text}")
            } else {
                text
            };
            Some(Block {
                page: page.to_string(),
                line,
                first_line,
                config,
            })
        })
        .collect()
}

/// The `battalion run` commands in the code blocks and inline code of a page, as (1-based line,
/// words). An inline command is reported on the first line of its paragraph, so that one which
/// wraps is read whole.
fn page_run_commands(markdown: &str) -> Vec<(usize, Vec<String>)> {
    let mut commands = Vec::new();
    let mut fenced = Vec::new();
    for (fence, _, body) in fenced_blocks(markdown) {
        // The fence, the body and the closing fence, as 1-based lines.
        fenced.push(fence..=fence + body.len() + 1);
        for (line, words) in run_commands(&body.join("\n")) {
            commands.push((fence + line, words));
        }
    }

    let mut paragraphs: Vec<(usize, String)> = Vec::new();
    let mut open = false;
    for (index, line) in markdown.lines().enumerate() {
        let number = index + 1;
        if line.trim().is_empty() || fenced.iter().any(|range| range.contains(&number)) {
            open = false;
        } else if open && let Some((_, paragraph)) = paragraphs.last_mut() {
            paragraph.push(' ');
            paragraph.push_str(line.trim());
        } else {
            paragraphs.push((number, line.trim().to_string()));
            open = true;
        }
    }
    for (number, paragraph) in paragraphs {
        for span in paragraph.split('`').skip(1).step_by(2) {
            for (_, words) in run_commands(span) {
                commands.push((number, words));
            }
        }
    }
    commands.sort();
    commands
}

#[test]
fn documented_battalion_configs_load() {
    let blocks: Vec<Block> = documented_pages()
        .iter()
        .flat_map(|(page, markdown)| battalion_blocks_of(page, markdown))
        .collect();
    let mut failures = Vec::new();
    for page in BATTALION_PAGES {
        if !blocks.iter().any(|b| b.page == *page) {
            failures.push(format!("{page}: no Battalion configuration found"));
        }
    }
    for block in &blocks {
        let mut errors = battalion_errors(&block.config);
        for line in block.config.lines() {
            errors.extend(wrong_in_line(line).map(String::from));
            errors.extend(wrong_in_battalion_line(line));
        }
        if !errors.is_empty() {
            failures.push(format!(
                "{}:{} (`{}`): {}",
                block.page,
                block.line,
                block.first_line,
                errors.join("; ")
            ));
        }
    }
    println!(
        "checked {} documented Battalion configurations",
        blocks.len()
    );
    assert!(
        failures.is_empty(),
        "{} of {} documented Battalion configurations are wrong:\n{}",
        failures.len(),
        blocks.len(),
        failures.join("\n")
    );
    assert!(
        blocks.len() >= DOCUMENTED_BATTALION_BLOCKS,
        "only {} documented Battalion configurations found, not {DOCUMENTED_BATTALION_BLOCKS}",
        blocks.len()
    );
}

#[test]
fn battalion_blocks_are_found_by_type_and_by_key() {
    let markdown = "\
```yaml
type: \"council\" # a pattern the loader does not read
```

```yaml
battalion:
  type: formation
paladins:
  - file: a.yaml
```

```yaml
paladins:
  - file: a.yaml
```

```yaml
type: stdio
name: not-a-battalion
```
";
    let blocks = battalion_blocks_of(PALADINS_FRAGMENT_PAGE, markdown);
    let lines: Vec<usize> = blocks.iter().map(|b| b.line).collect();
    assert_eq!(lines, [1, 5, 12]);
    assert_eq!(battalion_errors(&blocks[2].config), Vec::<String>::new());

    let elsewhere = battalion_blocks_of("docs/src/other.md", markdown);
    let error = refused(&elsewhere[2].config);
    assert!(error.contains("missing field `type`"), "{error}");
}

#[test]
fn run_commands_are_read_from_code_blocks_and_inline_code() {
    let markdown = "\
Run paladin-cli battalion run -c prose.yaml in prose.

Then `paladin-cli battalion run -c
inline.yaml -t <type>` once.

```bash
# a comment
paladin-cli battalion run -c fenced.yaml -i \"x\"
```
";
    let commands = page_run_commands(markdown);
    let lines: Vec<usize> = commands.iter().map(|(line, _)| *line).collect();
    assert_eq!(lines, [3, 8], "prose outside backticks is no command");
    assert_eq!(usage_errors(&commands[0].1, None), Vec::<String>::new());
    assert_eq!(usage_errors(&commands[1].1, None).len(), 2);
}

/// One Paladin entry in its plain form.
const PLANTED_ENTRY: &str = "  - name: a\n    system_prompt: b\n    model: gpt-4o-mini\n    \
                             provider:\n      type: openai\n";

fn planted_formation(extra: &str) -> String {
    format!("type: formation\nname: f\npaladins:\n{PLANTED_ENTRY}{extra}")
}

/// The errors of a configuration that must fail, as one string.
fn refused(config: &str) -> String {
    let errors = battalion_errors(config);
    assert!(!errors.is_empty(), "passes although planted:\n{config}");
    errors.join("; ")
}

#[test]
fn a_valid_battalion_passes_every_rule() {
    let config = planted_formation("  - file: other.yaml\npass_output_to_next: true\n");
    assert_eq!(battalion_errors(&config), Vec::<String>::new());
}

#[test]
fn planted_unknown_battalion_type_is_refused() {
    let error = refused(&planted_formation("").replace("type: formation", "type: council"));
    assert!(error.contains("unknown variant `council`"), "{error}");
}

#[test]
fn planted_key_of_another_type_is_refused() {
    let error = refused(&planted_formation("experts:\n  - file: e.yaml\n"));
    assert!(error.contains("ignores: `experts`"), "{error}");
}

#[test]
fn planted_entry_without_provider_is_refused() {
    let config = planted_formation("").replace("    provider:\n      type: openai\n", "");
    let error = refused(&config);
    assert!(error.contains("three forms"), "{error}");
}

#[test]
fn planted_inputs_count_is_refused() {
    let config = format!(
        "type: phalanx\nname: p\npaladins:\n{PLANTED_ENTRY}{PLANTED_ENTRY}inputs:\n  - one\n"
    );
    let error = refused(&config);
    assert!(
        error.contains("Number of inputs (1) must match number of Paladins (2)"),
        "{error}"
    );
    assert!(error.contains("does not apply: `inputs`"), "{error}");
}

#[test]
fn planted_unknown_keys_are_named_in_nodes_edges_and_entries() {
    let entry = "      name: a\n      system_prompt: b\n      model: gpt-4o-mini\n      \
                 provider:\n        type: openai\n";
    let config = format!(
        "type: campaign\nname: c\nstart_node: a\nnodes:\n  - id: a\n    when: x\n    \
         paladin:\n      extra: 1\n      inline:\n  {}      user_name: u\n\
         edges:\n  - from: a\n    to: a\n    if: y\n",
        entry.replace('\n', "\n  ").trim_end_matches(' ')
    );
    let error = refused(&config);
    for key in [
        "`nodes[].when`",
        "`edges[].if`",
        "`nodes[].paladin.extra`",
        "`nodes[].paladin.user_name`",
    ] {
        assert!(error.contains(key), "{key} is not named: {error}");
    }
}

#[test]
fn planted_unapplied_settings_are_refused() {
    let config = planted_formation(
        "    garrison:\n      type: in_memory\n    vision_enabled: false\n\
         pass_output_to_next: false\n",
    );
    let error = refused(&config);
    for setting in [
        "`paladins[].garrison`",
        "`paladins[].vision_enabled`",
        "`pass_output_to_next: false`",
    ] {
        assert!(error.contains(setting), "{setting} is not named: {error}");
    }
}

#[test]
fn planted_entry_timeout_is_refused() {
    let error = refused(&planted_formation("    timeout_seconds: 300\n"));
    assert!(
        error.contains("does not apply: `paladins[].timeout_seconds`"),
        "{error}"
    );
    for line in [
        "      timeout_seconds: 300",
        "  #     timeout_seconds: 120",
        "#     timeout_seconds: 240",
    ] {
        assert!(wrong_in_battalion_line(line).is_some(), "not found: {line}");
    }
    // The Conclave setting of the same name is applied.
    for line in ["timeout_seconds: 300", "# timeout_seconds: 300"] {
        assert_eq!(wrong_in_battalion_line(line), None, "{line}");
    }
    let config = format!(
        "type: conclave\nname: c\nexperts:\n{PLANTED_ENTRY}{PLANTED_ENTRY}aggregator:\n  \
         name: a\n  system_prompt: b\n  model: gpt-4o-mini\n  provider:\n    type: openai\n\
         timeout_seconds: 300\n"
    );
    assert_eq!(battalion_errors(&config), Vec::<String>::new());
}

/// The files `paladin-cli battalion new` writes follow the rules of the shipped ones.
#[test]
fn generated_battalion_templates_follow_the_rules() {
    let mut failures = Vec::new();
    for battalion_type in CLI_TYPES {
        let template = generate_battalion_template("Generated", battalion_type)
            .unwrap_or_else(|e| panic!("{battalion_type}: {e}"));
        let mut errors = battalion_errors(&template);
        for line in template.lines() {
            errors.extend(wrong_in_line(line).map(String::from));
            errors.extend(wrong_in_battalion_line(line));
        }
        if !errors.is_empty() {
            failures.push(format!("{battalion_type}: {}", errors.join("; ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn planted_other_provider_is_refused() {
    let config = planted_formation("").replace("type: openai", "type: anthropic");
    let error = refused(&config);
    assert!(
        error.contains("`paladins[].provider.type: anthropic`"),
        "{error}"
    );
    for line in ["      type: anthropic", "#       type: \"deepseek\""] {
        assert!(wrong_in_battalion_line(line).is_some(), "not found: {line}");
    }
    assert_eq!(wrong_in_battalion_line("      type: openai"), None);
}

#[test]
fn planted_underscore_type_is_refused() {
    let config = "type: chain_of_command\nname: c\ncommander:\n  file: c.yaml\n\
                  delegates:\n  - file: d.yaml\n";
    let error = refused(config);
    assert!(error.contains("write `chain-of-command`"), "{error}");
}

#[test]
fn planted_invalid_inline_paladin_is_refused() {
    let config = planted_formation("    temperature: 7.0\n");
    let error = refused(&config);
    assert!(error.contains("Paladin `a`"), "{error}");
}

#[test]
fn planted_battalion_options_in_comments_are_found() {
    for line in [
        "# error_handling:",
        "#   max_retries: 2",
        "# inputs:",
        "#     garrison:",
        "# pass_output_to_next: false",
        "  error_strategy: FailFast",
    ] {
        assert!(wrong_in_battalion_line(line).is_some(), "not found: {line}");
    }
    for line in [
        "# retry_attempts: 2",
        "pass_output_to_next: true",
        "# - Error handling: the CLI has none",
        "#   paladin-cli battalion run -c a.yaml -t formation",
    ] {
        assert_eq!(wrong_in_battalion_line(line), None, "{line}");
    }
}

#[test]
fn planted_run_command_without_a_type_is_refused() {
    let commands = run_commands("# paladin-cli battalion run -c formation.yaml\n");
    assert_eq!(commands.len(), 1);
    let errors = usage_errors(&commands[0].1, Some("formation"));
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("no `-t`"), "{errors:?}");
}

#[test]
fn run_commands_are_read_across_lines_and_pipes() {
    let text = "\
# `paladin-cli battalion run` reads one line.
#   echo \"use -i\" | paladin-cli battalion run -c a.yaml \\
#     --type=phalanx -i \"x\"
Run `paladin-cli battalion run -c b.yaml -t <type>` and not -i.
";
    let commands = run_commands(text);
    let lines: Vec<usize> = commands.iter().map(|(line, _)| *line).collect();
    assert_eq!(lines, [2, 4], "a mention without -c is no command");
    assert_eq!(
        usage_errors(&commands[0].1, Some("phalanx")),
        ["`battalion run` has no input flag"]
    );
    assert_eq!(usage_errors(&commands[1].1, None), Vec::<String>::new());
    assert_eq!(
        usage_errors(&commands[1].1, Some("formation")),
        ["says `-t <type>` for a `formation` file"]
    );
}

/// The Battalion key table is a hand copy of the schema. A field added to a variant of
/// `BattalionYamlConfig` fails its struct literal below at compile time; a key removed from one
/// fails the assertion.
#[test]
fn the_accepted_battalion_keys_are_the_keys_of_battalion_yaml_config() {
    use paladin::application::cli::config::battalion_config::{
        CampaignConfig, CampaignEdge, CampaignNode, ChainOfCommandConfig, ConclaveConfig,
        FormationConfig, ManeuverConfig, PhalanxConfig,
    };

    let entry = || PaladinReference::File {
        file: "p.yaml".to_string(),
    };
    let name = || "n".to_string();
    let configs = [
        BattalionYamlConfig::Formation(FormationConfig {
            name: name(),
            paladins: vec![entry()],
            pass_output_to_next: true,
        }),
        BattalionYamlConfig::Phalanx(PhalanxConfig {
            name: name(),
            paladins: vec![entry()],
            inputs: Some(vec![name()]),
        }),
        BattalionYamlConfig::Campaign(CampaignConfig {
            name: name(),
            nodes: vec![CampaignNode {
                id: name(),
                paladin: entry(),
            }],
            edges: vec![CampaignEdge {
                from: name(),
                to: name(),
            }],
            start_node: name(),
        }),
        BattalionYamlConfig::ChainOfCommand(ChainOfCommandConfig {
            name: name(),
            commander: entry(),
            delegates: vec![entry()],
        }),
        BattalionYamlConfig::Conclave(ConclaveConfig {
            name: name(),
            experts: vec![entry()],
            aggregator: entry(),
            timeout_seconds: Some(1),
            retry_attempts: Some(1),
            synthesis_prompt: Some(name()),
            include_expert_names: Some(true),
            max_expert_output_tokens: Some(1),
            observability_level: Some(name()),
        }),
        BattalionYamlConfig::Maneuver(ManeuverConfig {
            name: name(),
            flow: name(),
            paladins: vec![entry()],
            visualize: Some(name()),
        }),
    ];
    assert_eq!(configs.len(), BATTALION_KEYS.len());

    for config in &configs {
        let battalion_type = config.battalion_type();
        let table =
            keys_of_type(battalion_type).unwrap_or_else(|| panic!("no keys for {battalion_type}"));
        let serialized = serde_yaml::to_value(config).expect("serialize");

        assert_eq!(check_keys(&serialized, table), Ok(()), "{battalion_type}");
        for (path, keys) in table {
            for mapping in values_at(&serialized, path) {
                for key in *keys {
                    assert!(
                        mapping.get(key).is_some(),
                        "`{path}.{key}` is not a field of the {battalion_type} schema"
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// What `battalion run` does with each type (DOCS-18, plan 14)
// ---------------------------------------------------------------------------------------------

/// The heading above the table of the usage page.
const TYPE_TABLE_HEADING: &str = "##### What each type does";

/// The types `battalion run -t` takes.
const CLI_TYPES: &[&str] = &[
    "formation",
    "phalanx",
    "campaign",
    "chain-of-command",
    "conclave",
    "maneuver",
];

/// A row of that table.
struct TypeRow {
    battalion_type: String,
    action: String,
    input: String,
}

fn type_table() -> Vec<TypeRow> {
    let path = manifest_dir().join("docs/src/appendix/cli-usage.md");
    let page =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let rows: Vec<TypeRow> = page
        .lines()
        .skip_while(|line| *line != TYPE_TABLE_HEADING)
        .skip(1)
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        // The header and the separator.
        .skip(2)
        .map(|line| {
            let mut cells = line.trim_matches('|').split('|').map(str::trim);
            let mut cell = || cells.next().unwrap_or_default().to_string();
            TypeRow {
                battalion_type: cell().trim_matches('`').to_string(),
                action: cell(),
                input: cell(),
            }
        })
        .collect();
    let mut types: Vec<&str> = rows.iter().map(|r| r.battalion_type.as_str()).collect();
    types.sort_unstable();
    let mut expected = CLI_TYPES.to_vec();
    expected.sort_unstable();
    assert_eq!(
        types, expected,
        "the table under `{TYPE_TABLE_HEADING}` in cli-usage.md must have one row per type"
    );
    rows
}

/// The first shipped example of a type, as an absolute path.
fn shipped_example(battalion_type: &str) -> PathBuf {
    let (name, _) = battalion_examples()
        .into_iter()
        .find(|(_, contents)| top_level_value(contents, "type") == Some(battalion_type))
        .unwrap_or_else(|| panic!("no shipped example of type {battalion_type}"));
    manifest_dir().join("examples/cli_configs").join(name)
}

/// Runs `paladin-cli battalion run` with `env` and nothing else, in an empty directory (the
/// command loads `./.env`) and with no standard input.
fn run_battalion(config: &Path, battalion_type: &str, env: &[(&str, &str)]) -> Output {
    let directory = tempfile::tempdir().expect("temp dir");
    Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
        .args(["battalion", "run", "-t", battalion_type, "-c"])
        .arg(config)
        .current_dir(directory.path())
        .env_clear()
        .env("HOME", directory.path())
        .env("NO_COLOR", "1")
        .envs(env.iter().copied())
        .output()
        .expect("run paladin-cli")
}

/// Asserts that a run failed and said `expected` on standard error.
fn assert_stops_with(output: &Output, expected: &str, what: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && stderr.contains(expected),
        "{what}: expected `{expected}`, got {}:\n{stderr}",
        output.status
    );
}

#[test]
fn the_type_table_matches_the_binary() {
    let rows = type_table();
    for (name, contents) in battalion_examples() {
        let written = top_level_value(&contents, "type").unwrap_or_default();
        assert!(
            rows.iter().any(|r| r.battalion_type == written),
            "the table names no row for `{written}`, the type of {name}"
        );
    }
    for row in &rows {
        let expected = if row.action.starts_with("Runs ") {
            "Missing API key"
        } else if row.action.starts_with("Loads and checks ") {
            "not yet implemented in CLI"
        } else {
            panic!(
                "`{}`: the action must start with `Runs` or `Loads and checks`: {}",
                row.battalion_type, row.action
            );
        };
        let config = shipped_example(&row.battalion_type);
        let output = run_battalion(&config, &row.battalion_type, &[]);
        assert_stops_with(&output, expected, &row.battalion_type);
    }
}

/// With a dummy key and no standard input, the command stops where it asks for its input. No
/// request is made; the base URL points at a closed loopback port in case one ever is.
#[test]
fn the_input_column_matches_the_binary() {
    let env = [
        ("OPENAI_API_KEY", "dummy"),
        ("OPENAI_BASE_URL", "http://127.0.0.1:9/v1"),
    ];
    for row in type_table() {
        let expected = if row.input.starts_with("One line from standard input") {
            "No input provided"
        } else if row.input.starts_with("A prompt on a terminal") {
            "require a TTY environment"
        } else if row.input.starts_with("No input") {
            "not yet implemented in CLI"
        } else {
            panic!("`{}`: unknown input: {}", row.battalion_type, row.input);
        };
        let config = shipped_example(&row.battalion_type);
        let output = run_battalion(&config, &row.battalion_type, &env);
        assert_stops_with(&output, expected, &row.battalion_type);
    }
}
