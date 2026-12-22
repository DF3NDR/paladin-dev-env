//! `paladin-cli arsenal list` with non-Unicode environment variables (CR-01, 69-REVIEW).
//!
//! `arsenal list` calls `Settings::new()`, which reads the process environment. Each test runs
//! the real binary and requires that no part of a bad value reaches stdout or stderr.
//!
//! The variables go to the child process only (D-10): each child gets a cleared environment plus
//! the one variable under test, and this process's environment is never written.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::process::{Command, Output};

/// Stands for a credential. Deliberately not shaped like a real key.
const MARKER: &str = "test-key-not-a-secret-cr01";

/// The marker, then a byte that is not valid UTF-8, then more text.
fn non_unicode_value() -> OsString {
    let mut bytes = MARKER.as_bytes().to_vec();
    bytes.push(0xFF);
    bytes.extend_from_slice(b"-tail");
    OsString::from_vec(bytes)
}

/// Runs `paladin-cli arsenal list` over a minimal config with no MCP server, in an environment
/// that holds only the variable `name`.
fn arsenal_list_with(name: OsString, value: OsString) -> Output {
    let dir = tempfile::tempdir().expect("temp dir");
    std::fs::write(
        dir.path().join("config.yml"),
        "llm_type: openai\nllm_url: http://localhost\nllm_api_key: \"\"\n\
         server:\n  host: 127.0.0.1\n  port: 1111\nsources: []\nmax_file_size: 1\n\
         arsenal:\n  default_timeout_seconds: 30\n  max_concurrent_tools: 5\n  mcp_servers: []\n",
    )
    .expect("write config");

    Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
        .args(["arsenal", "list"])
        .current_dir(dir.path())
        .env_clear()
        .env(name, value)
        .output()
        .expect("run paladin-cli")
}

/// Fails if the marker is in either stream. Called before the exit code is checked, so a failing
/// run shows the leak itself.
fn assert_marker_absent(output: &Output) {
    for (stream, bytes) in [("stdout", &output.stdout), ("stderr", &output.stderr)] {
        let text = String::from_utf8_lossy(bytes);
        assert!(!text.contains(MARKER), "value on {stream}:\n{text}");
    }
}

fn assert_exit_code(output: &Output, expected: i32) {
    assert_eq!(
        output.status.code(),
        Some(expected),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_non_unicode_provider_key_neither_leaks_nor_stops_the_command() {
    let output = arsenal_list_with("OPENAI_API_KEY".into(), non_unicode_value());

    assert_marker_absent(&output);
    assert_exit_code(&output, 0);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("No MCP servers configured"), "{stdout}");
}

#[test]
fn a_non_unicode_app_variable_is_refused_by_name_only() {
    let output = arsenal_list_with("APP_MINIO_SECRET_KEY".into(), non_unicode_value());

    assert_marker_absent(&output);
    assert_exit_code(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("APP_MINIO_SECRET_KEY"), "{stderr}");
}

#[test]
fn a_non_unicode_variable_name_is_skipped() {
    let name = OsString::from_vec(b"APP_\xFF".to_vec());
    let output = arsenal_list_with(name, MARKER.into());

    assert_marker_absent(&output);
    assert_exit_code(&output, 0);
}
