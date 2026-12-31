//! `paladin-cli` loads `./.env` at start (HYG-12, D-06 to D-09).
//!
//! Each test runs the real binary in a temporary directory with a cleared environment. The
//! variables go to the child process only: this process's environment is never written (HYG-07).
//! `HTTPS_PROXY` points at a closed loopback port, so a provider request for a configured key
//! fails at once and no request leaves the host.

use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

/// Stands for a credential. Deliberately not shaped like a real key.
const MARKER: &str = "test-key-not-a-secret-70-1-03";

/// The row text of a provider whose variable is unset or empty.
const OPENAI_NOT_CONFIGURED: &str = "OPENAI_API_KEY not configured";

/// Variables `rustc --version` needs to run under rustup. Their values are never printed.
const PASS_THROUGH: [&str; 4] = ["PATH", "HOME", "RUSTUP_HOME", "CARGO_HOME"];

/// Runs `paladin-cli` in `dir` with `NO_COLOR`, the closed proxy, the toolchain variables and
/// `extra_env`, and nothing else.
fn run_cli(dir: &Path, args: &[&str], extra_env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_paladin-cli"));
    command
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("NO_COLOR", "1")
        .env("HTTPS_PROXY", "http://127.0.0.1:9");
    for name in PASS_THROUGH {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command.envs(extra_env.iter().copied());
    command.output().expect("run paladin-cli")
}

fn temp_dir() -> TempDir {
    tempfile::tempdir().expect("temp dir")
}

fn write_env(dir: &Path, content: &str) {
    std::fs::write(dir.join(".env"), content).expect("write .env");
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_marker_in_neither_stream(output: &Output) {
    for (stream, text) in [("stdout", stdout_of(output)), ("stderr", stderr_of(output))] {
        assert!(!text.contains(MARKER), "value on {stream}:\n{text}");
    }
}

/// D-06: a key that exists only in `./.env` is used.
#[test]
fn a_key_that_is_only_in_the_env_file_reaches_setup_check() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("OPENAI_API_KEY={MARKER}\n"));

    let output = run_cli(dir.path(), &["setup-check"], &[]);
    let stdout = stdout_of(&output);

    assert!(!stdout.contains(OPENAI_NOT_CONFIGURED), "{stdout}");
    assert_marker_in_neither_stream(&output);
}

/// D-07: an exported variable wins over the file, even when its value is empty.
#[test]
fn an_exported_empty_value_wins_over_the_env_file() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("OPENAI_API_KEY={MARKER}\n"));

    let output = run_cli(dir.path(), &["setup-check"], &[("OPENAI_API_KEY", "")]);
    let stdout = stdout_of(&output);

    assert!(stdout.contains(OPENAI_NOT_CONFIGURED), "{stdout}");
    assert_marker_in_neither_stream(&output);
}

/// D-08: only the working directory's `.env` is read, never a parent's.
#[test]
fn an_env_file_in_a_parent_directory_is_ignored() {
    let parent = temp_dir();
    write_env(parent.path(), &format!("OPENAI_API_KEY={MARKER}\n"));
    let child = parent.path().join("child");
    std::fs::create_dir(&child).expect("create child dir");

    let output = run_cli(&child, &["setup-check"], &[]);
    let stdout = stdout_of(&output);

    assert!(stdout.contains(OPENAI_NOT_CONFIGURED), "{stdout}");
    assert_marker_in_neither_stream(&output);
}

/// `--version` exits during argument parsing, so it never touches the file.
#[test]
fn version_does_not_touch_a_malformed_env_file() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("BROKEN {MARKER}\n"));

    let output = run_cli(dir.path(), &["--version"], &[]);

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout_of(&output).starts_with("paladin-cli "),
        "{}",
        stdout_of(&output)
    );
    assert_eq!(stderr_of(&output), "");
}
