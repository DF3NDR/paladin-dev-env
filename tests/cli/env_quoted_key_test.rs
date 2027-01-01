//! A key the onboarding wizard writes reaches the provider as it was entered (A4, 70.1).
//!
//! The `.env` comes from the template the wizard uses. The real binary loads it and sends the
//! key to a local stand-in, which accepts only the entered bytes.

use super::agent_run_temperature_test::{OPENAI, reply};
use mockito::{Matcher, Server};
use paladin::application::cli::templates::env::EnvTemplate;
use std::collections::HashMap;
use std::process::Command;
use tempfile::TempDir;

/// Keys that hold each character that an unquoted value loses. Not shaped like real keys.
const KEYS: [&str; 3] = [
    "test key #70-1 a4",
    "test$key\\70-1\"a4\"",
    "test'key$70-1\\",
];

#[test]
fn a_quoted_key_is_sent_as_entered() {
    for key in KEYS {
        let dir = TempDir::new().expect("temp dir");
        let mut server = Server::new();
        let mock = server
            .mock("POST", OPENAI.path)
            .match_header("authorization", Matcher::Exact(format!("Bearer {key}")))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(reply(&OPENAI, "gpt-4o-mini").to_string())
            .expect(1)
            .create();
        let env = EnvTemplate::new()
            .generate(
                &HashMap::from([("OpenAI", key.to_string())]),
                Some("OPENAI_API_KEY=old\n"),
            )
            .expect("generate .env content");
        std::fs::write(dir.path().join(".env"), env).expect("write .env");
        std::fs::write(
            dir.path().join("assistant.yaml"),
            "name: \"assistant\"\nsystem_prompt: \"You are a helpful assistant\"\n\
             model: \"gpt-4o-mini\"\nmax_loops: 1\nprovider:\n  type: openai\n",
        )
        .expect("write file");

        let run = Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
            .args(["agent", "run", "-c", "assistant.yaml", "-i", "hello"])
            .current_dir(dir.path())
            .env_clear()
            .env("NO_COLOR", "1")
            .env("OPENAI_BASE_URL", format!("{}/v1", server.url()))
            .output()
            .expect("run paladin-cli");

        let stderr = String::from_utf8_lossy(&run.stderr);
        assert!(run.status.success(), "{stderr}");
        mock.assert();
    }
}
