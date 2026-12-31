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
//! The rules are plain functions over a table of accepted keys, so that a second schema (the
//! Battalion files) can be added with its own table.

use std::fs;
use std::path::{Path, PathBuf};

use paladin::application::cli::config::load_paladin_config;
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

    for (line, language, body) in fenced_blocks(markdown) {
        match language.as_str() {
            "yaml" | "yml" => push(line, &body),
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
                    push(line + offset + 1, &document);
                }
            }
            _ => {}
        }
    }
    found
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
    load_paladin_config(&path).map(|_| ()).map_err(|error| {
        let mut message = error.to_string();
        let mut source = std::error::Error::source(&error);
        while let Some(cause) = source {
            message = format!("{message}: {cause}");
            source = cause.source();
        }
        message
    })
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
    for (name, contents) in paladin_examples() {
        for (index, line) in contents.lines().enumerate() {
            if let Some(wrong) = wrong_in_line(line) {
                failures.push(format!(
                    "examples/cli_configs/{name}:{}: {wrong}",
                    index + 1
                ));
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
