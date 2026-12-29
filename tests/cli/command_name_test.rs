//! What the built binary calls itself (DOCS-11, D-10, D-22).
//!
//! The installed command is `paladin-cli`; `paladin` is the daemon binary. Each test runs the real
//! `paladin-cli` in an empty temporary directory with a cleared environment, so no configuration on
//! the host is read and no request leaves it.

use std::process::{Command, Output};
use tempfile::TempDir;

/// Runs `paladin-cli` with `args` in an empty directory, with `NO_COLOR` set and nothing else.
fn run_cli(args: &[&str]) -> Output {
    let dir = TempDir::new().expect("temp dir");
    Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
        .args(args)
        .current_dir(dir.path())
        .env_clear()
        .env("NO_COLOR", "1")
        .output()
        .expect("run paladin-cli")
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn version_names_the_installed_command() {
    let output = run_cli(&["--version"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout_of(&output),
        format!("paladin-cli {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_usage_names_the_installed_command() {
    let output = run_cli(&["--help"]);
    let stdout = stdout_of(&output);

    assert_eq!(output.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains("Usage: paladin-cli "), "{stdout}");
}

#[test]
fn features_examples_can_be_typed_as_written() {
    let output = run_cli(&["features"]);
    let stdout = stdout_of(&output);

    assert_eq!(output.status.code(), Some(0), "{stdout}");
    assert!(
        stdout.contains("paladin-cli features --category"),
        "{stdout}"
    );
    assert!(!stdout.contains("paladin features"), "{stdout}");
}
