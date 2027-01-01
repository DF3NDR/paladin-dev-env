//! A Paladin file `agent new -p anthropic` writes runs with `agent run` (Phase 70.1, owner
//! ruling of 2027-01-01). Before, it named a retired model and a temperature the builder
//! refuses.
//!
//! The tests start the real binary in a temporary directory with a cleared environment.
//! `ANTHROPIC_BASE_URL` names a loopback stand-in, so no request leaves the host and the key is
//! not one.

use std::path::Path;
use std::process::{Command, Output, Stdio};

use mockito::Matcher;
use serde_json::{Value, json};
use tempfile::TempDir;

/// Runs `paladin-cli` in `dir` with only `vars` and what every run needs.
pub(crate) fn paladin_cli(dir: &Path, args: &[&str], vars: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_paladin-cli"));
    command
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("HOME", dir)
        .env("NO_COLOR", "1")
        .stdin(Stdio::null());
    for (name, value) in vars {
        command.env(name, value);
    }
    command.output().expect("run paladin-cli")
}

#[test]
fn a_generated_anthropic_paladin_runs() {
    let dir = TempDir::new().expect("temp dir");
    let generated = paladin_cli(
        dir.path(),
        &[
            "agent",
            "new",
            "-n",
            "assistant",
            "-p",
            "anthropic",
            "-o",
            "assistant.yaml",
        ],
        &[],
    );
    assert!(generated.status.success(), "{generated:?}");

    let yaml = std::fs::read_to_string(dir.path().join("assistant.yaml")).expect("generated file");
    let file: Value = serde_yaml::from_str(&yaml).expect("YAML");

    let mut server = mockito::Server::new();
    let reply = json!({
        "id": "msg_1",
        "type": "message",
        "role": "assistant",
        "model": file["model"],
        "content": [{ "type": "text", "text": "stand-in reply" }],
        "stop_reason": "end_turn",
        "usage": { "input_tokens": 1, "output_tokens": 1 },
    });
    // What reaches the wire: the file's model, the one temperature that model accepts, and a
    // message. `top_p` is checked below.
    let mock = server
        .mock("POST", "/v1/messages")
        .match_body(Matcher::PartialJson(json!({
            "model": file["model"],
            "temperature": 1.0,
            "messages": [{ "role": "user" }],
        })))
        .match_request(|request| {
            request
                .utf8_lossy_body()
                .is_ok_and(|body| !body.contains("\"top_p\""))
        })
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(reply.to_string())
        .expect_at_least(1)
        .create();

    let base_url = format!("{}/v1", server.url());
    let run = paladin_cli(
        dir.path(),
        &["agent", "run", "-c", "assistant.yaml", "-i", "hello"],
        &[
            ("ANTHROPIC_BASE_URL", base_url.as_str()),
            ("ANTHROPIC_API_KEY", "test-key-not-a-secret-70-1"),
        ],
    );

    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "stdout: {stdout}\nstderr: {stderr}");
    assert!(stdout.contains("stand-in reply"), "{stdout}");
    mock.assert();
}
