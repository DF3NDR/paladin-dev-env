//! .env file template generation

use crate::application::cli::error::CliError;
use std::collections::HashMap;
use std::ops::Range;

/// The provider key variables the wizard writes, in the order it writes them.
/// Each entry pairs the text looked for in a provider's name with its variable.
const PROVIDER_VARS: [(&str, &str); 3] = [
    ("OPENAI", "OPENAI_API_KEY"),
    ("ANTHROPIC", "ANTHROPIC_API_KEY"),
    ("DEEPSEEK", "DEEPSEEK_API_KEY"),
];

/// One group of commented optional settings.
struct OptionalGroup {
    /// The comment lines that introduce the group.
    comments: &'static [&'static str],
    /// The settings, each a whole commented `NAME=value` line.
    settings: &'static [&'static str],
}

/// The optional lines of a `.env` file. A new file and a merge both read this
/// table, so the two cannot drift.
const OPTIONAL_GROUPS: [OptionalGroup; 3] = [
    OptionalGroup {
        comments: &["# Optional: queue (Redis)"],
        settings: &["# APP_REDIS_HOST=localhost", "# APP_REDIS_PORT=6379"],
    },
    OptionalGroup {
        comments: &["# Optional: file storage (MinIO or another S3 endpoint)"],
        settings: &[
            "# APP_MINIO_ENDPOINT=localhost:9000",
            "# APP_MINIO_ACCESS_KEY=minioadmin",
            "# APP_MINIO_SECRET_KEY=minioadmin",
        ],
    },
    OptionalGroup {
        comments: &[
            "# Optional: setup check. Only `paladin-cli setup-check` reads these two.",
            "# They configure neither the queue nor the vector store.",
        ],
        settings: &[
            "# REDIS_URL=redis://localhost:6379",
            "# QDRANT_URL=http://localhost:6333",
        ],
    },
];

/// `value` as it is written after the `=`, so that the loader gives `value` back.
///
/// A value with no space, `#`, quote, backslash or `$` is written as it is. Any other is put in
/// single quotes, where everything is text. Single quotes cannot hold a `'`, or a backslash in
/// front of the closing quote, so such a value goes in double quotes with `\`, `"` and `$`
/// behind a backslash.
fn env_value(value: &str) -> String {
    let plain = !value
        .chars()
        .any(|c| c.is_whitespace() || matches!(c, '#' | '\'' | '"' | '\\' | '$'));
    if plain {
        return value.to_string();
    }
    let trailing_backslashes = value.chars().rev().take_while(|&c| c == '\\').count();
    if !value.contains('\'') && trailing_backslashes % 2 == 0 {
        return format!("'{value}'");
    }
    let mut quoted = String::from("\"");
    for c in value.chars() {
        if matches!(c, '\\' | '"' | '$') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    quoted
}

/// The collected provider keys as `(variable, written value)` pairs (see [`env_value`]), in the
/// fixed order OpenAI, Anthropic, DeepSeek.
fn collected_vars<K: std::fmt::Debug>(
    api_keys: &HashMap<K, String>,
) -> Vec<(&'static str, String)> {
    // A provider is recognised by its name, taken from the key's Debug form.
    let providers: Vec<(String, &str)> = api_keys
        .iter()
        .map(|(key, value)| (format!("{key:?}").to_uppercase(), value.as_str()))
        .collect();

    PROVIDER_VARS
        .iter()
        .filter_map(|(marker, variable)| {
            providers
                .iter()
                .find(|(name, _)| name.contains(marker))
                .map(|(_, value)| (*variable, env_value(value)))
        })
        .collect()
}

/// The variable name of an assignment line and the byte offset just after its
/// `=`. A comment or any other line is not an assignment.
///
/// The name may be written every way `dotenvy` accepts: with any space before it,
/// around the `=` and after an `export`.
fn assignment(line: &str) -> Option<(&str, usize)> {
    let body = line.trim_start();
    if body.starts_with('#') {
        return None;
    }
    let body = match body.strip_prefix("export") {
        Some(rest) if rest.starts_with(char::is_whitespace) => rest.trim_start(),
        _ => body,
    };
    let (name, value) = body.split_once('=')?;
    Some((name.trim(), line.len() - value.len()))
}

/// The length of the line `text` starts with, its ending included.
fn line_len(text: &str) -> usize {
    text.find('\n').map_or(text.len(), |newline| newline + 1)
}

/// The length of the entry `rest` starts with: one line, or all the lines of an
/// assignment whose quoted value continues over them.
///
/// `dotenvy` decides whether those lines are one assignment, so a quote that is
/// never closed does not take the lines after it.
fn entry_len(rest: &str) -> usize {
    let first = line_len(rest);
    let Some((_, after_equals)) = assignment(&rest[..first]) else {
        return first;
    };
    let value = rest[after_equals..].trim_start_matches(|c: char| c.is_whitespace() && c != '\n');
    let quoted = quoted_len(value);
    let close = rest.len() - value.len() + quoted;
    if quoted == 0 || close <= first {
        return first;
    }

    let end = close + line_len(&rest[close..]);
    // Only whether the text parses is used, never the value it gives.
    match dotenvy::from_read_iter(&rest.as_bytes()[..end]).next() {
        Some(Ok(_)) => end,
        _ => first,
    }
}

/// The entries of `body` (see [`entry_len`]), each with its line endings.
fn entries(body: &str) -> impl Iterator<Item = &str> {
    let mut rest = body;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let (entry, after) = rest.split_at(entry_len(rest));
        rest = after;
        Some(entry)
    })
}

/// The byte range of the value of the assignment `text`, whose `=` ends at
/// `after_equals`.
///
/// The range leaves out the spaces around the value and an inline comment. A `#`
/// starts a comment only after a space or a tab, and not inside a leading quoted
/// part.
fn value_span(text: &str, after_equals: usize) -> Range<usize> {
    let rest = &text[after_equals..];
    let value = rest.trim_start_matches([' ', '\t']);
    let start = text.len() - value.len();
    // An empty value before a comment: the new value goes right after the `=`,
    // so the space that separates it from the comment stays.
    if value.starts_with('#') {
        return after_equals..after_equals;
    }

    let quoted = quoted_len(value);
    let comment = value.as_bytes()[quoted..]
        .windows(2)
        .position(|pair| matches!(pair[0], b' ' | b'\t') && pair[1] == b'#')
        .map_or(value.len(), |index| quoted + index);
    start..start + value[..comment].trim_end().len()
}

/// The length of the quoted part `value` starts with, both quotes included. It
/// is 0 when `value` starts with no quote or the quote is not closed.
fn quoted_len(value: &str) -> usize {
    let mut chars = value.char_indices();
    let Some((_, quote @ ('"' | '\''))) = chars.next() else {
        return 0;
    };
    let mut escaped = false;
    for (index, c) in chars {
        if escaped {
            escaped = false;
        } else if c == '\\' && quote == '"' {
            escaped = true;
        } else if c == quote {
            return index + 1;
        }
    }
    0
}

/// The variable name a line mentions, whether the line is commented or not.
fn mentioned_name(line: &str) -> Option<&str> {
    let body = line.trim_start_matches(|c: char| c == '#' || c.is_whitespace());
    assignment(body).map(|(name, _)| name)
}

/// The text of one optional group: its comment lines, then `settings`.
fn group_text(group: &OptionalGroup, settings: &[&str]) -> String {
    group
        .comments
        .iter()
        .chain(settings)
        .map(|line| format!("{line}\n"))
        .collect()
}

/// Template for generating .env files
pub struct EnvTemplate;

impl EnvTemplate {
    /// Create a new EnvTemplate
    pub fn new() -> Self {
        Self
    }

    /// Generate .env file content from API keys
    ///
    /// A key that holds a space, `#`, a quote, a backslash or `$` is written in quotes, so that
    /// `paladin-cli` loads it as it was given.
    ///
    /// With `existing_content`, the result is that content edited in place: every
    /// line stays where it is, the value of each collected key is replaced (a
    /// quoted value that continues over lines as a whole), and the keys and
    /// optional lines the content lacks are appended at the end.
    /// Line endings, inline comments and a leading byte-order mark are kept.
    ///
    /// # Arguments
    /// * `api_keys` - Map of provider enum keys to API key values
    /// * `existing_content` - Optional existing .env content for merging
    pub fn generate<K>(
        &self,
        api_keys: &HashMap<K, String>,
        existing_content: Option<&str>,
    ) -> Result<String, CliError>
    where
        K: std::fmt::Debug + std::hash::Hash + Eq,
    {
        let collected = collected_vars(api_keys);
        Ok(match existing_content {
            Some(existing) => self.merge_env_content(&collected, existing),
            None => self.new_env_content(&collected),
        })
    }

    /// The content of a new `.env` file.
    fn new_env_content(&self, collected: &[(&'static str, String)]) -> String {
        let mut content = String::new();

        // Header comment
        content.push_str("# Paladin Environment Configuration\n");
        content.push_str("# Generated by 'paladin-cli onboarding'\n\n");

        // LLM Provider section
        content.push_str("# LLM Provider Configuration\n");
        for (variable, value) in collected {
            content.push_str(&format!("{variable}={value}\n"));
        }
        content.push('\n');

        // Optional Services section
        content.push_str("# Optional Services (uncomment to use)\n");
        let groups: Vec<String> = OPTIONAL_GROUPS
            .iter()
            .map(|group| group_text(group, group.settings))
            .collect();
        content.push_str(&groups.join("\n"));

        content
    }

    /// Edit `existing` in place for a merge.
    ///
    /// Every line is copied with its own ending. Only the value of an assignment
    /// of a collected key is replaced, and every such assignment is updated:
    /// `dotenvy` applies the first one, other readers the last. Keys and optional
    /// settings the file lacks are appended after the last line.
    fn merge_env_content(&self, collected: &[(&'static str, String)], existing: &str) -> String {
        // `dotenvy` drops a byte-order mark, so the first line's name is read
        // without it, and it is written back as the first bytes of the result.
        let (mark, body) = match existing.strip_prefix('\u{feff}') {
            Some(body) => ("\u{feff}", body),
            None => ("", existing),
        };

        let mut merged = String::with_capacity(existing.len());
        merged.push_str(mark);
        for entry in entries(body) {
            let text = entry.trim_end_matches(['\r', '\n']);
            let replacement = assignment(text).and_then(|(name, after_equals)| {
                collected
                    .iter()
                    .find(|(variable, _)| *variable == name)
                    .map(|(_, value)| (value_span(text, after_equals), value.as_str()))
            });
            match replacement {
                Some((span, value)) => {
                    merged.push_str(&entry[..span.start]);
                    merged.push_str(value);
                    merged.push_str(&entry[span.end..]);
                }
                None => merged.push_str(entry),
            }
        }

        let appended = missing_blocks(collected, body).join("\n");
        if appended.is_empty() {
            return merged;
        }

        // Appended lines end the way the file's first line ends.
        let newline = match body.split_inclusive('\n').next() {
            Some(first) if first.ends_with("\r\n") => "\r\n",
            _ => "\n",
        };
        if !body.is_empty() {
            if !merged.ends_with('\n') {
                merged.push_str(newline);
            }
            let ends_blank = body
                .lines()
                .next_back()
                .is_some_and(|line| line.trim().is_empty());
            if !ends_blank {
                merged.push_str(newline);
            }
        }
        merged.push_str(&appended.replace('\n', newline));

        merged
    }
}

/// The blocks a merge appends to `body`: the collected keys it does not assign,
/// then each optional group with a setting it does not mention.
fn missing_blocks(collected: &[(&'static str, String)], body: &str) -> Vec<String> {
    let mut blocks = Vec::new();

    let missing_keys: String = collected
        .iter()
        .filter(|(variable, _)| {
            !entries(body).any(|entry| assignment(entry).is_some_and(|(name, _)| name == *variable))
        })
        .map(|(variable, value)| format!("{variable}={value}\n"))
        .collect();
    if !missing_keys.is_empty() {
        blocks.push(missing_keys);
    }

    for group in &OPTIONAL_GROUPS {
        let missing: Vec<&str> = group
            .settings
            .iter()
            .copied()
            .filter(|setting| {
                !body
                    .lines()
                    .any(|line| mentioned_name(line) == mentioned_name(setting))
            })
            .collect();
        if !missing.is_empty() {
            blocks.push(group_text(group, &missing));
        }
    }

    blocks
}

impl Default for EnvTemplate {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::env_utils::EnvOverridable;
    use crate::config::file_storage::FileStorageConfig;
    use crate::config::queue::QueueConfig;

    #[test]
    fn test_generate_env_basic() {
        let template = EnvTemplate::new();
        let mut keys = HashMap::new();
        keys.insert("OpenAI", "sk-test123".to_string());

        let result = template.generate(&keys, None).unwrap();

        assert!(result.contains("OPENAI_API_KEY=sk-test123"));
        assert!(result.contains("# LLM Provider Configuration"));
        assert!(result.contains("# Optional Services"));
    }

    #[test]
    fn test_merge_env_content() {
        let template = EnvTemplate::new();
        let existing = "OPENAI_API_KEY=old-key\nCUSTOM_VAR=value1\n";
        let keys = HashMap::from([
            ("OpenAI", "new-key".to_string()),
            ("Anthropic", "claude-key".to_string()),
        ]);

        let result = template.merge_env_content(&collected_vars(&keys), existing);

        // Updated in place, then the custom line, then the key the file lacked.
        assert!(result.starts_with(
            "OPENAI_API_KEY=new-key\nCUSTOM_VAR=value1\n\nANTHROPIC_API_KEY=claude-key\n"
        ));
        assert!(!result.contains("old-key"));
    }

    // The helpers and tests below write no variable name as a whole string
    // literal: scripts/check-doc-env.sh counts a literal in this module as a
    // read, which would hide a documentation error.

    /// The name and value of a commented setting: `# `, then upper-case letters,
    /// digits and underscores, then `=`.
    fn commented_setting(line: &str) -> Option<(&str, &str)> {
        let (name, value) = line.strip_prefix("# ")?.split_once('=')?;
        let is_name = !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        is_name.then_some((name, value))
    }

    /// The content of a newly written `.env`, with no provider key.
    fn generated_without_keys() -> String {
        EnvTemplate::new()
            .generate(&HashMap::<&str, String>::new(), None)
            .unwrap()
    }

    #[test]
    fn uncommented_object_store_and_queue_lines_reach_the_config() {
        let content = generated_without_keys();
        let vars: HashMap<&str, &str> = content.lines().filter_map(commented_setting).collect();
        let lookup = |name: &str| vars.get(name).map(|value| (*value).to_string());

        let mut storage = FileStorageConfig {
            minio_endpoint: "unset".to_string(),
            minio_access_key: "unset".to_string(),
            minio_secret_key: "unset".to_string(),
            ..FileStorageConfig::default()
        };
        let mut queue = QueueConfig {
            redis_host: "unset".to_string(),
            redis_port: 1,
            ..QueueConfig::default()
        };
        storage.apply_env_overrides_from(&lookup);
        queue.apply_env_overrides_from(&lookup);

        assert_eq!(storage.minio_endpoint, "localhost:9000");
        assert_eq!(storage.minio_access_key, "minioadmin");
        assert_eq!(storage.minio_secret_key, "minioadmin");
        assert_eq!(queue.redis_host, "localhost");
        assert_eq!(queue.redis_port, 6379);
    }

    #[test]
    fn unprefixed_commented_settings_are_labelled_as_setup_check_inputs() {
        let content = generated_without_keys();
        let mut unprefixed = 0;
        for block in content.split("\n\n") {
            let labelled = block.lines().any(|line| {
                line.starts_with('#')
                    && commented_setting(line).is_none()
                    && line.contains("setup-check")
            });
            for (name, _) in block.lines().filter_map(commented_setting) {
                if !name.starts_with("APP_") {
                    unprefixed += 1;
                    assert!(
                        labelled,
                        "{name} stands in a block that does not name setup-check"
                    );
                }
            }
        }
        assert!(unprefixed > 0, "no setup-check setting was generated");
    }

    /// The acceptance fixture of the Merge defect: a note, a blank line, a key of
    /// a provider the wizard does not know, an old OpenAI key and a custom setting.
    const EXISTING: &str =
        "# my own note\n\nZAI_API_KEY=zai-value\nOPENAI_API_KEY=old\nCUSTOM_VAR=1\n";

    /// `existing` merged with one new OpenAI key.
    fn merged_with_a_new_openai_key(existing: &str) -> String {
        let keys = HashMap::from([("OpenAI", "new".to_string())]);
        EnvTemplate::new().generate(&keys, Some(existing)).unwrap()
    }

    #[test]
    fn merge_keeps_other_provider_keys() {
        let merged = merged_with_a_new_openai_key(EXISTING);

        assert!(
            merged
                .split_inclusive('\n')
                .any(|line| line == "ZAI_API_KEY=zai-value\n"),
            "the z.ai key line was lost:\n{merged}"
        );
    }

    #[test]
    fn merge_keeps_comments_and_blank_lines() {
        let merged = merged_with_a_new_openai_key(EXISTING);

        assert!(
            merged.starts_with("# my own note\n\n"),
            "the note and the blank line did not survive in place:\n{merged}"
        );
    }

    #[test]
    fn merge_adds_the_optional_lines_the_file_lacks() {
        let merged = merged_with_a_new_openai_key(EXISTING);

        for line in [
            "# APP_REDIS_HOST=localhost\n",
            "# APP_REDIS_PORT=6379\n",
            "# APP_MINIO_ENDPOINT=localhost:9000\n",
            "# APP_MINIO_ACCESS_KEY=minioadmin\n",
            "# APP_MINIO_SECRET_KEY=minioadmin\n",
            "# REDIS_URL=redis://localhost:6379\n",
            "# QDRANT_URL=http://localhost:6333\n",
        ] {
            assert!(merged.contains(line), "missing {line:?} in:\n{merged}");
        }
    }

    // Edge cases of the in-place merge. Each case is a label, the existing file
    // and the whole text a merge of one new OpenAI key must give.
    type Case = (&'static str, String, String);

    /// A commented line for every optional name, so that a merge appends no group.
    const SETTLED: &str = "# APP_REDIS_HOST=r\n# APP_REDIS_PORT=r\n\
        # APP_MINIO_ENDPOINT=r\n# APP_MINIO_ACCESS_KEY=r\n# APP_MINIO_SECRET_KEY=r\n\
        # REDIS_URL=r\n# QDRANT_URL=r\n";

    /// The storage and setup-check lines of [`SETTLED`], without the queue lines.
    const SETTLED_BUT_QUEUE: &str = "# APP_MINIO_ENDPOINT=r\n# APP_MINIO_ACCESS_KEY=r\n\
        # APP_MINIO_SECRET_KEY=r\n# REDIS_URL=r\n# QDRANT_URL=r\n";

    /// Every optional group as a merge appends it to a file that mentions none.
    const GROUPS: &str = "# Optional: queue (Redis)\n# APP_REDIS_HOST=localhost\n\
        # APP_REDIS_PORT=6379\n\n\
        # Optional: file storage (MinIO or another S3 endpoint)\n\
        # APP_MINIO_ENDPOINT=localhost:9000\n# APP_MINIO_ACCESS_KEY=minioadmin\n\
        # APP_MINIO_SECRET_KEY=minioadmin\n\n\
        # Optional: setup check. Only `paladin-cli setup-check` reads these two.\n\
        # They configure neither the queue nor the vector store.\n\
        # REDIS_URL=redis://localhost:6379\n# QDRANT_URL=http://localhost:6333\n";

    /// A case whose optional names are all mentioned already.
    fn settled_case(label: &'static str, existing: &str, expected: &str) -> Case {
        (
            label,
            format!("{existing}{SETTLED}"),
            format!("{expected}{SETTLED}"),
        )
    }

    fn value_cases() -> Vec<Case> {
        [
            (
                "export prefix",
                "export OPENAI_API_KEY=old\n",
                "export OPENAI_API_KEY=new\n",
            ),
            (
                "spaces around the equals sign",
                "OPENAI_API_KEY = old\n",
                "OPENAI_API_KEY = new\n",
            ),
            (
                "double quotes",
                "OPENAI_API_KEY=\"old\"\n",
                "OPENAI_API_KEY=new\n",
            ),
            (
                "single quotes",
                "OPENAI_API_KEY='old'\n",
                "OPENAI_API_KEY=new\n",
            ),
            (
                "inline comment",
                "OPENAI_API_KEY=old # primary\n",
                "OPENAI_API_KEY=new # primary\n",
            ),
            (
                "a hash inside quotes, then a comment",
                "OPENAI_API_KEY=\"a \\\" # b\" # primary\n",
                "OPENAI_API_KEY=new # primary\n",
            ),
            (
                "a hash that is part of the value",
                "OPENAI_API_KEY=old#1\n",
                "OPENAI_API_KEY=new\n",
            ),
            ("empty value", "OPENAI_API_KEY=\n", "OPENAI_API_KEY=new\n"),
            (
                "empty value before a comment",
                "OPENAI_API_KEY= # primary\n",
                "OPENAI_API_KEY=new # primary\n",
            ),
        ]
        .into_iter()
        .map(|(label, existing, expected)| settled_case(label, existing, expected))
        .collect()
    }

    /// Assignments that span lines, or look like one inside a quoted value.
    fn quoted_line_cases() -> Vec<Case> {
        vec![
            settled_case(
                "a quoted value over two lines",
                "OPENAI_API_KEY=\"old\nstill-old\"\nX=1\n",
                "OPENAI_API_KEY=new\nX=1\n",
            ),
            settled_case(
                "a single-quoted value over lines, then a comment",
                "export\tOPENAI_API_KEY='old\n\nstill-old' # primary\nX=1\n",
                "export\tOPENAI_API_KEY=new # primary\nX=1\n",
            ),
            (
                "an assignment inside another value is part of that value",
                format!("NOTE=\"a\nOPENAI_API_KEY=old\nb\"\n{SETTLED}"),
                format!("NOTE=\"a\nOPENAI_API_KEY=old\nb\"\n{SETTLED}\nOPENAI_API_KEY=new\n"),
            ),
            // The loader reads no assignment from these two quotes, so only the line that
            // opens the quote is the key's.
            settled_case(
                "an unclosed quote before a quoted line",
                "OPENAI_API_KEY=\"old\nX=\"y\"\n",
                "OPENAI_API_KEY=new\nX=\"y\"\n",
            ),
        ]
    }

    fn matching_cases() -> Vec<Case> {
        vec![
            settled_case(
                "every assignment of the key",
                "OPENAI_API_KEY=a\nX=1\nOPENAI_API_KEY=b\n",
                "OPENAI_API_KEY=new\nX=1\nOPENAI_API_KEY=new\n",
            ),
            (
                "similar names are other keys",
                format!("OPENAI_API_KEY_2=x\nMY_OPENAI_API_KEY=x\n{SETTLED}"),
                format!("OPENAI_API_KEY_2=x\nMY_OPENAI_API_KEY=x\n{SETTLED}\nOPENAI_API_KEY=new\n"),
            ),
            (
                "a commented assignment stays and the key is appended",
                format!("# OPENAI_API_KEY=old\n{SETTLED}"),
                format!("# OPENAI_API_KEY=old\n{SETTLED}\nOPENAI_API_KEY=new\n"),
            ),
        ]
    }

    fn layout_cases() -> Vec<Case> {
        let crlf = |text: String| text.replace('\n', "\r\n");
        vec![
            (
                "CRLF endings stay, appended lines included",
                crlf("X=1\nOPENAI_API_KEY=old # primary\n".to_string()),
                crlf(format!("X=1\nOPENAI_API_KEY=new # primary\n\n{GROUPS}")),
            ),
            (
                "CRLF file that lacks the key",
                crlf("X=1\n".to_string()),
                crlf(format!("X=1\n\nOPENAI_API_KEY=new\n\n{GROUPS}")),
            ),
            (
                "last line without a newline",
                "X=1".to_string(),
                format!("X=1\n\nOPENAI_API_KEY=new\n\n{GROUPS}"),
            ),
            (
                "nothing missing and no final newline",
                format!("{SETTLED}OPENAI_API_KEY=old"),
                format!("{SETTLED}OPENAI_API_KEY=new"),
            ),
            (
                "empty file",
                String::new(),
                format!("OPENAI_API_KEY=new\n\n{GROUPS}"),
            ),
            (
                "file that already ends in a blank line",
                "X=1\n\n".to_string(),
                format!("X=1\n\nOPENAI_API_KEY=new\n\n{GROUPS}"),
            ),
        ]
    }

    fn byte_order_mark_cases() -> Vec<Case> {
        vec![
            settled_case(
                "a key behind the mark",
                "\u{feff}OPENAI_API_KEY=old\n",
                "\u{feff}OPENAI_API_KEY=new\n",
            ),
            (
                "an optional name behind the mark",
                format!("\u{feff}# APP_REDIS_HOST=r\n# APP_REDIS_PORT=r\n{SETTLED_BUT_QUEUE}"),
                format!(
                    "\u{feff}# APP_REDIS_HOST=r\n# APP_REDIS_PORT=r\n{SETTLED_BUT_QUEUE}\
                     \nOPENAI_API_KEY=new\n"
                ),
            ),
            (
                "a file that holds only the mark",
                "\u{feff}".to_string(),
                format!("\u{feff}OPENAI_API_KEY=new\n\n{GROUPS}"),
            ),
        ]
    }

    fn mention_cases() -> Vec<Case> {
        [
            ("set", "APP_REDIS_HOST=r"),
            ("commented without a space", "#APP_REDIS_HOST=r"),
            ("commented export", "# export APP_REDIS_HOST=r"),
            ("spaces before the equals sign", "# APP_REDIS_HOST = r"),
        ]
        .into_iter()
        .map(|(label, line)| {
            let existing = format!("OPENAI_API_KEY=old\n{line}\n{SETTLED_BUT_QUEUE}");
            let expected = format!(
                "OPENAI_API_KEY=new\n{line}\n{SETTLED_BUT_QUEUE}\
                 \n# Optional: queue (Redis)\n# APP_REDIS_PORT=6379\n"
            );
            (label, existing, expected)
        })
        .collect()
    }

    /// Check every case, and that `dotenvy` then reads the new key.
    fn assert_merges(cases: Vec<Case>) {
        let mut failures = Vec::new();
        for (label, existing, expected) in cases {
            let merged = merged_with_a_new_openai_key(&existing);
            if merged != expected {
                failures.push(format!("{label}: expected {expected:?}, got {merged:?}"));
                continue;
            }
            // `dotenvy::from_path` drops the byte-order mark; the iterator does not.
            let text = merged.trim_start_matches('\u{feff}');
            let loaded = dotenvy::from_read_iter(text.as_bytes())
                .filter_map(Result::ok)
                .find(|(name, _)| name == PROVIDER_VARS[0].1)
                .map(|(_, value)| value);
            if loaded.as_deref() != Some("new") {
                failures.push(format!("{label}: dotenvy does not read the new key"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// A key that the file gives back only when it is quoted as `written`.
    const QUOTED_KEYS: [(&str, &str); 9] = [
        ("two words", "'two words'"),
        ("a#b", "'a#b'"),
        ("a #b", "'a #b'"),
        ("pa$$word", "'pa$$word'"),
        ("a\\b", "'a\\b'"),
        ("say\"so\"", "'say\"so\"'"),
        // A single quote, or a backslash in front of the closing quote, needs double quotes.
        ("it's", "\"it's\""),
        ("end\\", "\"end\\\\\""),
        ("'$\\\" #", "\"'\\$\\\\\\\" #\""),
    ];

    /// What the loader of `paladin-cli` says about a file that holds `content` and should give
    /// `key` for the OpenAI variable.
    fn load_problem_of(content: &str, key: &str) -> Option<String> {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join(".env");
        std::fs::write(&path, content).expect("write .env");
        crate::application::cli::env_file::load_problem(&path, &[(PROVIDER_VARS[0].1, key)])
    }

    fn with_key(key: &str, existing: Option<&str>) -> String {
        let keys = HashMap::from([("OpenAI", key.to_string())]);
        EnvTemplate::new().generate(&keys, existing).unwrap()
    }

    #[test]
    fn a_key_with_a_special_character_is_quoted() {
        for (key, written) in QUOTED_KEYS {
            let content = with_key(key, None);

            let line = format!("{}={written}\n", PROVIDER_VARS[0].1);
            assert!(content.contains(&line), "{key:?} gave {content:?}");
        }
    }

    #[test]
    fn a_plain_key_is_written_without_quotes() {
        for key in ["sk-proj-Ab1_2-3", "a.b:c/d+e=f,g;h{i}!@%^&*()[]|<>?~`", "é"] {
            let line = format!("{}={key}\n", PROVIDER_VARS[0].1);

            assert!(with_key(key, None).contains(&line), "{key:?}");
        }
    }

    /// Every key of up to four of these pieces is read back byte for byte, from a new file and
    /// from a merge into a file that already holds the variable, and a second merge changes
    /// nothing.
    #[test]
    fn every_short_key_is_read_back_as_entered() {
        const PIECES: [&str; 9] = ["a", " ", "\t", "#", "'", "\"", "\\", "$", "{"];
        let mut keys = vec![String::new()];
        let mut shorter = 0;
        for _ in 0..4 {
            let longer = keys.len();
            for index in shorter..longer {
                for piece in PIECES {
                    let key = format!("{}{piece}", keys[index]);
                    keys.push(key);
                }
            }
            shorter = longer;
        }
        let existing = [
            "OPENAI_API_KEY=old\nX=1\n",
            "OPENAI_API_KEY='old' # primary\nX=1\n",
            "export OPENAI_API_KEY=\"old\nstill-old\"\nX=1\n",
        ];

        let mut failures = Vec::new();
        for (index, key) in keys.iter().enumerate().skip(1) {
            let merged = with_key(key, Some(existing[index % existing.len()]));
            let wrong = load_problem_of(&with_key(key, None), key).is_some()
                || load_problem_of(&merged, key).is_some()
                || with_key(key, Some(&merged)) != merged;
            if wrong {
                failures.push(key);
            }
        }

        assert!(
            failures.is_empty(),
            "{} keys are not kept, such as {:?}",
            failures.len(),
            &failures[..failures.len().min(8)]
        );
    }

    #[test]
    fn merge_replaces_only_the_value_span() {
        assert_merges(value_cases());
    }

    /// WR-02 (70.1-REVIEW): every way of writing the assignment that the loader accepts is
    /// replaced where it stands, so no old key stays in front of the new one.
    #[test]
    fn merge_replaces_every_assignment_form_the_loader_accepts() {
        const LEAD: [&str; 5] = ["", " ", "\t", " \t ", "\u{a0}"];
        const EXPORT: [&str; 6] = [
            "",
            "export ",
            "export\t",
            "export  ",
            "export \t ",
            "export\u{a0}",
        ];
        const BEFORE_EQUALS: [&str; 4] = ["", " ", "\t", " \t "];
        const AFTER_EQUALS: [&str; 4] = ["", " ", "\t", " \t "];

        let mut failures = Vec::new();
        for lead in LEAD {
            for export in EXPORT {
                for before in BEFORE_EQUALS {
                    for after in AFTER_EQUALS {
                        let line = |value: &str| {
                            format!("{lead}{export}OPENAI_API_KEY{before}={after}{value}\n")
                        };
                        let existing = format!("{}{SETTLED}", line("old"));
                        let accepted = dotenvy::from_read_iter(existing.as_bytes())
                            .next()
                            .and_then(Result::ok);
                        assert_eq!(
                            accepted,
                            Some(("OPENAI_API_KEY".to_string(), "old".to_string())),
                            "{existing:?}"
                        );

                        let merged = merged_with_a_new_openai_key(&existing);

                        if merged != format!("{}{SETTLED}", line("new")) {
                            failures.push(line("old"));
                        }
                    }
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{} forms were not replaced in place, such as {:?}",
            failures.len(),
            &failures[..failures.len().min(5)]
        );
    }

    #[test]
    fn merge_replaces_a_value_that_continues_over_lines() {
        assert_merges(quoted_line_cases());
    }

    #[test]
    fn merge_updates_exactly_the_collected_names() {
        assert_merges(matching_cases());
    }

    #[test]
    fn merge_keeps_line_endings_and_blank_lines_tidy() {
        assert_merges(layout_cases());
    }

    #[test]
    fn merge_matches_a_key_behind_a_byte_order_mark() {
        assert_merges(byte_order_mark_cases());
    }

    #[test]
    fn merge_appends_only_the_optional_settings_not_mentioned() {
        assert_merges(mention_cases());
    }

    #[test]
    fn merge_twice_changes_nothing() {
        let cases = [
            value_cases(),
            matching_cases(),
            quoted_line_cases(),
            layout_cases(),
            byte_order_mark_cases(),
            mention_cases(),
        ];
        for (label, existing, _) in cases.into_iter().flatten() {
            let once = merged_with_a_new_openai_key(&existing);
            let twice = merged_with_a_new_openai_key(&once);

            assert_eq!(twice, once, "{label}");
        }
    }
}
