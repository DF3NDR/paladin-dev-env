//! The debug build of `paladin-server` loads `./.env` as `paladin-cli` does (A3, 70.1).
//!
//! Each test runs the real binary in a temporary directory with a cleared environment and no
//! configuration file, so the binary loads `.env` and then stops at the missing configuration,
//! before it opens a port. A release build reads no `.env`, so these tests exist in debug builds
//! only.
#![cfg(all(feature = "web-server", debug_assertions))]

use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

/// Stands for a credential. Deliberately not shaped like a real key.
const MARKER: &str = "test-key-not-a-secret-70-1-a3";

/// Runs `paladin-server` in `dir` with a cleared environment.
fn run_server(dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_paladin-server"))
        .arg("no-such-config.yml")
        .current_dir(dir)
        .env_clear()
        .env("PRIOR_SECRET", MARKER)
        .output()
        .expect("run paladin-server")
}

fn dir_with_env(content: &str) -> TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    std::fs::write(dir.path().join(".env"), content).expect("write .env");
    dir
}

/// The run stops at the configuration (exit 1, no panic) and neither stream holds the marker.
/// Returns standard error.
fn stopped_stderr(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!stdout.contains(MARKER), "value on stdout:\n{stdout}");
    assert!(!stderr.contains(MARKER), "value on stderr:\n{stderr}");
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    stderr
}

/// Standard error holds `warning` on a line about `.env`.
fn assert_stops_with_warning(output: &Output, warning: &str) {
    let stderr = stopped_stderr(output);
    let line = stderr
        .lines()
        .find(|line| line.starts_with("Warning: .env: "))
        .unwrap_or_else(|| panic!("no warning about .env:\n{stderr}"));
    assert!(line.contains(warning), "{line}");
}

#[test]
fn a_nul_byte_is_refused_without_a_panic_or_the_value() {
    let dir = dir_with_env(&format!("OPENAI_API_KEY={MARKER}\0\n"));

    assert_stops_with_warning(&run_server(dir.path()), "nothing was loaded from it");
}

#[test]
fn a_loader_variable_refuses_the_file() {
    let dir = dir_with_env("LD_PRELOAD=/nonexistent/marker.so\n");

    assert_stops_with_warning(&run_server(dir.path()), "The file names LD_PRELOAD,");
}

#[test]
fn a_value_that_expands_a_variable_refuses_the_file() {
    let dir = dir_with_env("COPY=${PRIOR_SECRET}\n");

    assert_stops_with_warning(&run_server(dir.path()), "Line 1 sets COPY ");
}

/// A debug build still applies the file: with `RUST_LOG=off` the failure is not logged.
#[test]
fn a_file_that_loads_is_applied_before_the_logger_starts() {
    let without = tempfile::tempdir().expect("temp dir");
    assert!(
        stopped_stderr(&run_server(without.path())).contains("failed to start"),
        "the failure is logged without a .env"
    );

    let dir = dir_with_env("RUST_LOG=off\n");

    assert_eq!(stopped_stderr(&run_server(dir.path())), "");
}

/// Only the working directory's `.env` is read.
#[test]
fn a_parent_directory_is_not_searched() {
    let parent = dir_with_env(&format!("OPENAI_API_KEY={MARKER}\0\n"));
    let child = parent.path().join("child");
    std::fs::create_dir(&child).expect("create child dir");

    let stderr = stopped_stderr(&run_server(&child));

    assert!(!stderr.contains(".env"), "{stderr}");
}
