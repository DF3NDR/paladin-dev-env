//! The file `agent new` writes loads and gives back the name, or the name is refused (N2, 70.1).

use super::generated_paladin_test::paladin_cli;
use paladin::application::cli::config::load_paladin_config;
use std::path::Path;
use std::process::Output;
use tempfile::TempDir;

const PROVIDERS: [&str; 3] = ["openai", "deepseek", "anthropic"];

fn agent_new(dir: &Path, name: &str, provider: &str) -> Output {
    paladin_cli(
        dir,
        &[
            "agent",
            "new",
            "-n",
            name,
            "-p",
            provider,
            "-o",
            "paladin.yaml",
        ],
        &[],
    )
}

/// The command refuses `name` with `reason`, and writes nothing.
fn assert_refused(name: &str, reason: &str) {
    for provider in PROVIDERS {
        let dir = TempDir::new().expect("temp dir");

        let output = agent_new(dir.path(), name, provider);

        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{name:?}: {stderr}");
        assert!(stderr.contains("Invalid field value"), "{stderr}");
        assert!(stderr.contains("'name'"), "{stderr}");
        assert!(stderr.contains(reason), "{stderr}");
        // The name itself is not echoed to the terminal.
        assert!(name.is_empty() || !stderr.contains(name), "{stderr}");
        assert!(
            !dir.path().join("paladin.yaml").exists(),
            "{name:?} {provider}"
        );
    }
}

/// The command writes a file that loads, and the loaded name is `name`.
fn assert_round_trips(name: &str, provider: &str) {
    let dir = TempDir::new().expect("temp dir");

    let output = agent_new(dir.path(), name, provider);

    assert!(
        output.status.success(),
        "{name:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let path = dir.path().join("paladin.yaml");
    let config = load_paladin_config(&path).unwrap_or_else(|error| panic!("{name:?}: {error}"));
    assert_eq!(config.name, name, "{provider}");
    // The name added no key and cut no line of the prompt.
    assert_eq!(config.provider.provider_type, provider, "{name:?}");
    assert!(
        config
            .system_prompt
            .ends_with("considerate in your communication.\n"),
        "{name:?}: {:?}",
        config.system_prompt
    );
}

/// The same names `battalion new` refuses: a YAML file may not hold them.
#[test]
fn a_name_with_del_or_a_c1_control_is_refused_and_nothing_is_written() {
    for name in ["a\u{7f}b", "a\u{80}b", "a\u{85}b", "a\u{9b}b", "a\u{9f}b"] {
        assert_refused(name, "DEL or a C1 control character");
    }
}

/// The loader requires a name, so a file with an empty one does not load.
#[test]
fn an_empty_name_is_refused_and_nothing_is_written() {
    assert_refused("", "must not be empty");
}

#[test]
fn a_name_that_needs_quoting_loads_as_given() {
    for name in [
        "a\"b",
        "\"",
        "a\\b",
        "a\\nb",
        "ends with \\",
        "a: b",
        "a #b",
        "# b",
        "'a'",
        "[a]",
        "{a}",
        "${HOME}",
        "  padded  ",
        " ",
    ] {
        assert_round_trips(name, "openai");
    }
}

/// A line break or a control character must not end the comment or the prompt line early.
#[test]
fn a_name_with_a_line_break_or_a_control_character_loads_as_given() {
    for name in [
        "a\nb",
        "a\nmodel: other",
        "a\r\nb",
        "a\rb",
        "a\tb",
        "a\u{1}b",
        "a\u{1b}b",
        "a\u{2028} b",
        "a \u{2029}b",
        "a\u{feff}b",
        "a\u{fffe}b",
        "a\u{ffff}b",
    ] {
        assert_round_trips(name, "openai");
    }
}

#[test]
fn an_ordinary_name_loads_as_given_for_every_provider() {
    for provider in PROVIDERS {
        for name in ["my-assistant", "Ünïcode 名", "a~b", "a\u{a0}b", "a\"b: #c"] {
            assert_round_trips(name, provider);
        }
    }
}
