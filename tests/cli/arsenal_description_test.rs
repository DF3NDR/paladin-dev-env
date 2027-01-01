//! `arsenal list` and `arsenal test` cut a long tool description between characters.
//!
//! The text comes from the MCP server. Both commands cut it at a fixed byte, and panicked when
//! that byte was inside a character. The server here is the test MCP server of this repository
//! with one description replaced.

use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

/// A description of 40 two-byte characters: byte 47 and byte 65 are both inside one.
fn long_description() -> String {
    "é".repeat(40)
}

/// The test MCP server with [`long_description`] on its `echo` tool, written to `dir`.
fn server_in(dir: &Path) -> String {
    let source = include_str!("../mcp_test_server.py");
    let plain = "\"Echoes the input back\"";
    assert!(source.contains(plain), "the test server changed");
    let path = dir.join("server.py");
    let script = source.replace(plain, &format!("\"{}\"", long_description()));
    std::fs::write(&path, script).expect("write server.py");
    path.to_str().expect("UTF-8 path").to_owned()
}

fn run_cli(dir: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_paladin-cli"));
    command
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("NO_COLOR", "1");
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    command.output().expect("run paladin-cli")
}

/// The command succeeds and prints the `echo` description cut to `kept` characters.
fn assert_cut_to(output: &Output, kept: usize) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "stdout: {stdout}\nstderr: {stderr}"
    );
    let expected = format!("{}...", "é".repeat(kept));
    assert!(stdout.contains(&expected), "{stdout}");
    assert!(!stdout.contains(&"é".repeat(kept + 1)), "{stdout}");
}

#[test]
fn arsenal_list_cuts_a_description_between_characters() {
    let dir = TempDir::new().expect("temp dir");
    let script = server_in(dir.path());
    std::fs::write(
        dir.path().join("config.yml"),
        format!(
            "llm_type: openai\nllm_url: http://localhost\nllm_api_key: \"\"\n\
             server:\n  host: 127.0.0.1\n  port: 1111\nsources: []\nmax_file_size: 1\n\
             arsenal:\n  default_timeout_seconds: 30\n  max_concurrent_tools: 5\n  \
             mcp_servers:\n    - name: \"stub\"\n      server_type: \"stdio\"\n      \
             command: \"python3\"\n      args: [{}]\n",
            serde_json::to_string(&script).expect("quote")
        ),
    )
    .expect("write config.yml");

    // 47 bytes hold 23 two-byte characters.
    assert_cut_to(&run_cli(dir.path(), &["arsenal", "list"]), 23);
}

#[test]
fn arsenal_test_cuts_a_description_between_characters() {
    let dir = TempDir::new().expect("temp dir");
    let command = format!("python3 {}", server_in(dir.path()));

    // 65 bytes hold 32 two-byte characters.
    assert_cut_to(
        &run_cli(dir.path(), &["arsenal", "test", "--mcp-stdio", &command]),
        32,
    );
}
