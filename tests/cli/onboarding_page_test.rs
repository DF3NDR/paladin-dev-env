//! The onboarding page compared with the wizard it describes (gap G-70-8-WR08, DOCS-11).
//!
//! The wizard needs a terminal, so it is not driven here. Its prompt, option and "Next Steps"
//! texts are read from the source of `onboarding.rs` and looked up on the page. The option list
//! has to be the same, in the same order.
//!
//! Merge is not read from the source but run: `EnvTemplate::generate` merges over an existing
//! file, and the page has to say that something is lost exactly when it is lost. The merge
//! currently drops comments and unknown `_API_KEY` entries, which is a known defect. When it is
//! fixed, the two-way test fails until the page and the two sentences below are corrected.
//!
//! Every file the page tells the reader to copy has to exist.
//!
//! Skip rule: a tree without `docs/` (the Docker test image) has no page to check. A tree with
//! `docs/` but without the page fails.

use paladin::application::cli::templates::env::EnvTemplate;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const PAGE: &str = "docs/src/appendix/cli-onboarding.md";
const WIZARD: &str = "src/application/cli/commands/onboarding.rs";

/// The sentence of the page that says what Merge does to comments.
const LOSES_COMMENTS: &str = "Merge drops every comment in the existing file.";

/// The sentence of the page that says what Merge does to the keys of other providers.
const LOSES_OTHER_KEYS: &str = "Merge drops every other name that ends in `_API_KEY`.";

/// The prompt calls whose first argument is a text the user reads.
const PROMPT_CALLS: [&str; 3] = [
    "PromptBuilder::confirm(",
    "PromptBuilder::select(",
    "PromptBuilder::multi_select(",
];

/// The page, or `None` in a tree without `docs/`.
fn page() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs").is_dir() {
        eprintln!("skipped: this tree has no docs/ directory");
        return None;
    }
    Some(fs::read_to_string(root.join(PAGE)).expect("the onboarding page"))
}

/// The wizard's source without its test module.
fn wizard_source() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = fs::read_to_string(root.join(WIZARD)).expect("the wizard source");
    let end = source.find("mod tests {").unwrap_or(source.len());
    source[..end].to_string()
}

/// The text with every run of white space as one space, so that line wrapping does not matter.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The string literals of a piece of source that holds no escaped quote.
fn literals(source: &str) -> Vec<&str> {
    source.split('"').skip(1).step_by(2).collect()
}

/// The first argument of every prompt call that is a string literal.
fn prompt_texts(source: &str) -> Vec<&str> {
    let mut texts = Vec::new();
    for call in PROMPT_CALLS {
        for (start, _) in source.match_indices(call) {
            let argument = source[start + call.len()..].trim_start();
            if let Some(text) = argument.strip_prefix('"') {
                texts.push(&text[..text.find('"').expect("a closed literal")]);
            }
        }
    }
    texts
}

/// The string literals between `open` and the next `]`.
fn list_after<'a>(source: &'a str, open: &str) -> Vec<&'a str> {
    let start = source.find(open).expect("the list in the wizard source") + open.len();
    let rest = &source[start..];
    let list = &rest[rest.find('[').expect("the start of the list")..];
    literals(&list[..list.find(']').expect("the end of the list")])
}

/// The text of every fenced block of a page.
fn fenced_blocks(page: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut open: Option<String> = None;
    for line in page.lines() {
        if line.trim_start().starts_with("```") {
            match open.take() {
                Some(block) => blocks.push(block),
                None => open = Some(String::new()),
            }
        } else if let Some(block) = open.as_mut() {
            block.push_str(line);
            block.push('\n');
        }
    }
    blocks
}

#[test]
fn onboarding_page_names_every_prompt_of_the_wizard() {
    let Some(page) = page() else { return };
    let source = wizard_source();

    let prompts = prompt_texts(&source);
    assert!(
        prompts.len() >= 4,
        "only {} prompt texts found in {WIZARD}: {prompts:?}",
        prompts.len()
    );

    let page = one_line(&page);
    let missing: Vec<&&str> = prompts.iter().filter(|p| !page.contains(*p)).collect();
    assert!(missing.is_empty(), "prompts not on {PAGE}: {missing:?}");
}

#[test]
fn onboarding_page_lists_the_env_choices_in_the_order_of_the_wizard() {
    let Some(page) = page() else { return };
    let source = wizard_source();
    let prompt = "How should we proceed?";

    let options = list_after(&source, "PromptBuilder::select(");
    assert_eq!(options.len(), 3, "the options of {WIZARD}: {options:?}");

    let block = fenced_blocks(&page)
        .into_iter()
        .find(|block| block.contains(prompt))
        .unwrap_or_else(|| panic!("no block of {PAGE} holds {prompt:?}"));
    let listed: Vec<&str> = block
        .lines()
        .skip_while(|line| !line.contains(prompt))
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    assert_eq!(listed, options, "the choices under {prompt:?} on {PAGE}");
}

#[test]
fn onboarding_page_shows_the_next_steps_of_the_wizard() {
    let Some(page) = page() else { return };
    let source = wizard_source();

    let mut lines = list_after(&source, "formatter.box_message(");
    lines.retain(|line| *line != "Next Steps:");
    assert_eq!(lines.len(), 4, "the next steps of {WIZARD}: {lines:?}");

    let page = one_line(&page);
    let missing: Vec<&&str> = lines.iter().filter(|l| !page.contains(*l)).collect();
    assert!(missing.is_empty(), "next steps not on {PAGE}: {missing:?}");
}

#[test]
fn onboarding_page_says_what_merge_loses_and_nothing_else() {
    let Some(page) = page() else { return };
    let comment = "# a comment the reader wrote";
    let existing =
        format!("{comment}\nFOURTH_PROVIDER_API_KEY=inert-fourth\nCUSTOM_VAR=inert-custom\n");
    let keys = HashMap::from([("OpenAI", "inert-openai".to_string())]);

    let merged = EnvTemplate::new()
        .generate(&keys, Some(&existing))
        .expect("the merge");
    assert!(
        merged.contains("CUSTOM_VAR=inert-custom") && merged.contains("OPENAI_API_KEY="),
        "the merge did not read the existing file:\n{merged}"
    );

    let page = one_line(&page);
    for (sentence, lost) in [
        (LOSES_COMMENTS, !merged.contains(comment)),
        (
            LOSES_OTHER_KEYS,
            !merged.contains("FOURTH_PROVIDER_API_KEY="),
        ),
    ] {
        assert_eq!(
            page.contains(sentence),
            lost,
            "{PAGE} says {sentence:?}: {}; the merge loses it: {lost}. Correct the page and the \
             sentence in this test together.",
            page.contains(sentence)
        );
    }
}

#[test]
fn onboarding_page_copies_only_files_that_exist() {
    let Some(page) = page() else { return };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let lines = page.lines().map(str::trim);
    let inline = page.split('`').skip(1).step_by(2);
    let commands: Vec<&str> = lines
        .chain(inline)
        .filter_map(|text| text.strip_prefix("$ ").unwrap_or(text).strip_prefix("cp "))
        .collect();
    assert!(!commands.is_empty(), "no cp command on {PAGE}");

    let mut missing = Vec::new();
    for command in commands {
        let paths: Vec<&str> = command
            .split_whitespace()
            .take_while(|word| !word.starts_with('#'))
            .filter(|word| !word.starts_with('-'))
            .collect();
        let sources = paths.split_last().map_or(&[][..], |(_, sources)| sources);
        missing.extend(
            sources
                .iter()
                .filter(|source| **source != ".env" && !root.join(source).is_file())
                .map(|source| source.to_string()),
        );
    }
    assert!(
        missing.is_empty(),
        "{PAGE} copies files that do not exist: {missing:?}"
    );
}
