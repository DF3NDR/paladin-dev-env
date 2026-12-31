//! What `--quiet` leaves (HYG-13).
//!
//! The contract: stdout carries the requested result and nothing else; errors and warnings go to
//! stderr; exit codes do not change.
//!
//! The output mode is process-wide, so these tests start the real binary and never set the mode
//! here. Each child runs in a temporary directory with a cleared environment; the variables go to
//! the child only and this process's environment is never written (HYG-07). `HTTPS_PROXY` points
//! at a closed loopback port and no real key is set, so no request leaves the host.

use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

/// Stands for a credential. Deliberately not shaped like a real key.
const MARKER: &str = "test-key-not-a-secret-70-1-06";

/// Variables `rustc --version` needs to run under rustup. Their values are never printed.
const PASS_THROUGH: [&str; 4] = ["PATH", "HOME", "RUSTUP_HOME", "CARGO_HOME"];

/// The `.env file` row of a directory that holds no `.env`.
const NO_ENV_FILE_ROW: &str = "  ⚠ .env file\n";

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

/// A temporary directory that holds a `.env` file with `content`.
fn dir_with_env(content: &str) -> TempDir {
    let dir = temp_dir();
    std::fs::write(dir.path().join(".env"), content).expect("write .env");
    dir
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Exit code, stdout and stderr of `second` are those of `first`.
fn assert_same_output(first: &Output, second: &Output) {
    assert_eq!(first.status.code(), second.status.code());
    assert_eq!(stdout_of(first), stdout_of(second));
    assert_eq!(stderr_of(first), stderr_of(second));
}

#[test]
fn quiet_setup_check_prints_only_the_row_that_warns() {
    let output = run_cli(temp_dir().path(), &["setup-check", "--quiet"], &[]);

    assert_eq!(stdout_of(&output), NO_ENV_FILE_ROW);
    let stderr = stderr_of(&output);
    assert!(
        stderr.contains("Not found - run 'paladin-cli onboarding' to create"),
        "{stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn quiet_setup_check_prints_nothing_when_all_is_well() {
    let dir = dir_with_env("");

    let output = run_cli(dir.path(), &["setup-check", "--quiet"], &[]);

    assert_eq!(stdout_of(&output), "");
    assert_eq!(stderr_of(&output), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn quiet_setup_check_prints_the_failed_row_and_its_reason() {
    let dir = dir_with_env("");

    let output = run_cli(
        dir.path(),
        &["setup-check", "--quiet"],
        &[("OPENAI_API_KEY", MARKER)],
    );

    assert_eq!(stdout_of(&output), "  ✗ OpenAI (key from environment)\n");
    let stderr = stderr_of(&output);
    assert!(stderr.contains("API validation failed"), "{stderr}");
    assert!(!stderr.contains(MARKER), "value on stderr:\n{stderr}");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn quiet_may_stand_before_the_subcommand() {
    let dir = temp_dir();

    let after = run_cli(dir.path(), &["setup-check", "--quiet"], &[]);
    let before = run_cli(dir.path(), &["--quiet", "setup-check"], &[]);

    assert_eq!(stdout_of(&before), NO_ENV_FILE_ROW);
    assert_same_output(&after, &before);
}

#[test]
fn quiet_wins_over_verbose() {
    let dir = temp_dir();

    let quiet = run_cli(dir.path(), &["setup-check", "--quiet"], &[]);
    let both = run_cli(dir.path(), &["setup-check", "--quiet", "--verbose"], &[]);

    assert_eq!(stdout_of(&both), NO_ENV_FILE_ROW);
    assert_same_output(&quiet, &both);
}

/// D-09 holds with `--quiet`: the row of a malformed file still names the line.
#[test]
fn quiet_setup_check_reports_a_malformed_env_file() {
    let dir = dir_with_env("# one\n# two\nBROKEN line\n");

    let output = run_cli(dir.path(), &["setup-check", "--quiet"], &[]);

    assert_eq!(stdout_of(&output), "  ⚠ .env file (partly loaded)\n");
    let stderr = stderr_of(&output);
    assert!(stderr.contains("Line 3 could not be read"), "{stderr}");
    assert_eq!(output.status.code(), Some(2));
}
