//! A `temperature` a Paladin file does not write is not a request (Phase 70.1, owner ruling of
//! 2027-01-01). `agent run` handed the builder 0.7 for such a file, and the builder refused it on
//! a model that takes only one temperature.
//!
//! The tests start the real binary in a temporary directory with a cleared environment. The
//! provider's base URL names a loopback stand-in, so no request leaves the host and the key is
//! not one.

use mockito::{Matcher, Server, ServerGuard};
use serde_json::{Value, json};
use tempfile::TempDir;

use super::generated_paladin_test::paladin_cli;

pub(crate) const KEY: &str = "test-key-not-a-secret-70-1";

/// What a stand-in needs to answer one provider.
pub(crate) struct Provider {
    pub(crate) name: &'static str,
    pub(crate) base_url_var: &'static str,
    pub(crate) key_var: &'static str,
    pub(crate) path: &'static str,
}

const ANTHROPIC: Provider = Provider {
    name: "anthropic",
    base_url_var: "ANTHROPIC_BASE_URL",
    key_var: "ANTHROPIC_API_KEY",
    path: "/v1/messages",
};

pub(crate) const OPENAI: Provider = Provider {
    name: "openai",
    base_url_var: "OPENAI_BASE_URL",
    key_var: "OPENAI_API_KEY",
    path: "/v1/chat/completions",
};

pub(crate) fn reply(provider: &Provider, model: &str) -> Value {
    if provider.name == "anthropic" {
        json!({
            "id": "msg_1",
            "type": "message",
            "role": "assistant",
            "model": model,
            "content": [{ "type": "text", "text": "stand-in reply" }],
            "stop_reason": "end_turn",
            "usage": { "input_tokens": 1, "output_tokens": 1 },
        })
    } else {
        json!({
            "id": "chatcmpl-1",
            "object": "chat.completion",
            "created": 0,
            "model": model,
            "choices": [{
                "index": 0,
                "message": { "role": "assistant", "content": "stand-in reply" },
                "finish_reason": "stop",
            }],
            "usage": { "prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2 },
        })
    }
}

/// Whether the request body's `temperature` is `expected`; `None` means the key is absent. A
/// body that names `top_p` never matches, because no file here sets it.
pub(crate) fn sends(request: &mockito::Request, expected: Option<f64>) -> bool {
    let Ok(body) = request.utf8_lossy_body() else {
        return false;
    };
    let Ok(body) = serde_json::from_str::<Value>(&body) else {
        return false;
    };
    if body.get("top_p").is_some() {
        return false;
    }
    match expected {
        None => body.get("temperature").is_none(),
        Some(value) => body
            .get("temperature")
            .and_then(Value::as_f64)
            .is_some_and(|sent| (sent - value).abs() < 1e-6),
    }
}

/// A hand-written Paladin file, with `temperature_line` as the only thing said about it.
fn paladin_file(provider: &Provider, model: &str, temperature_line: &str) -> String {
    format!(
        "name: \"assistant\"\n\
         system_prompt: \"You are a helpful assistant\"\n\
         model: \"{model}\"\n\
         {temperature_line}\n\
         max_loops: 1\n\
         provider:\n  type: {}\n",
        provider.name
    )
}

/// Runs `agent run` on the file against `server`.
fn agent_run(server: &ServerGuard, provider: &Provider, yaml: &str) -> std::process::Output {
    let dir = TempDir::new().expect("temp dir");
    std::fs::write(dir.path().join("assistant.yaml"), yaml).expect("write file");
    let base_url = format!("{}/v1", server.url());
    paladin_cli(
        dir.path(),
        &["agent", "run", "-c", "assistant.yaml", "-i", "hello"],
        &[
            (provider.base_url_var, base_url.as_str()),
            (provider.key_var, KEY),
        ],
    )
}

/// The run succeeds and the request it sends carries `expected` as `temperature`.
fn assert_runs_sending(
    provider: &Provider,
    model: &str,
    temperature_line: &str,
    expected: Option<f64>,
) {
    let mut server = Server::new();
    let mock = server
        .mock("POST", provider.path)
        .match_body(Matcher::PartialJson(json!({ "model": model })))
        .match_request(move |request| sends(request, expected))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(reply(provider, model).to_string())
        .expect_at_least(1)
        .create();

    let run = agent_run(
        &server,
        provider,
        &paladin_file(provider, model, temperature_line),
    );

    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "stdout: {stdout}\nstderr: {stderr}");
    assert!(stdout.contains("stand-in reply"), "{stdout}");
    mock.assert();
}

#[test]
fn a_file_without_a_temperature_runs_on_a_fixed_temperature_anthropic_model() {
    assert_runs_sending(&ANTHROPIC, "claude-haiku-5-5", "", None);
}

#[test]
fn a_file_without_a_temperature_runs_on_a_fixed_temperature_openai_model() {
    assert_runs_sending(&OPENAI, "gpt-5-mini", "", None);
}

/// A model that takes a range still gets the 0.7 it got before.
#[test]
fn a_file_without_a_temperature_keeps_the_default_on_a_range_model() {
    assert_runs_sending(&OPENAI, "gpt-4o-mini", "", Some(0.7));
}

#[test]
fn a_written_temperature_is_sent_as_written() {
    assert_runs_sending(&OPENAI, "gpt-4o-mini", "temperature: 0.2", Some(0.2));
}

/// Writing the default value is still a request, and the model's refusal stands.
#[test]
fn a_written_temperature_the_model_refuses_is_still_refused() {
    let mut server = Server::new();
    let mock = server
        .mock("POST", Matcher::Any)
        .with_status(200)
        .expect(0)
        .create();

    let run = agent_run(
        &server,
        &ANTHROPIC,
        &paladin_file(&ANTHROPIC, "claude-haiku-5-5", "temperature: 0.7"),
    );

    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(!run.status.success(), "{run:?}");
    assert!(
        stderr.contains(
            "model 'claude-haiku-5-5' on provider 'anthropic' does not accept parameter \
             'temperature' = 0.7: it takes only 1"
        ),
        "{stderr}"
    );
    mock.assert();
}
