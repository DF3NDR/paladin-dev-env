//! `battalion run` can send requests to OpenAI only, so it refuses a Paladin entry that names
//! another provider (Phase 70.1 follow-up, owner ruling of 2026-12-31). Before, such a request
//! went to OpenAI.
//!
//! The tests start the real binary in a temporary directory with a cleared environment. Every
//! provider's base URL points at a loopback listener that only counts connections, so "no
//! request" is observed and no request leaves the host.

use std::io::Write;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

/// Stand for a system prompt, a key and an input line. None may show in a refusal.
const PROMPT: &str = "system-prompt-marker-70-1";
const KEY: &str = "test-key-not-a-secret-70-1";
const INPUT: &str = "input-line-marker-70-1";

/// The types `battalion run` executes.
const RUNNING_TYPES: &[&str] = &["formation", "phalanx", "conclave", "maneuver"];

const SUPPORTS: &str = "`battalion run` supports only `openai` for now";

/// The three forms of a Paladin entry.
#[derive(Debug, Clone, Copy)]
enum Form {
    File,
    Inline,
    Plain,
}

const FORMS: &[Form] = &[Form::File, Form::Inline, Form::Plain];

/// One entry in `form`; the `file:` form writes its Paladin file into `dir`.
fn entry(dir: &Path, form: Form, name: &str, provider: &str) -> Value {
    // Each provider's own model, so that nothing but the provider can refuse the entry.
    let model = match provider {
        "anthropic" => "claude-sonnet-4-6",
        "deepseek" => "deepseek-chat",
        _ => "gpt-4o-mini",
    };
    let paladin = json!({
        "name": name,
        "system_prompt": PROMPT,
        "model": model,
        "provider": { "type": provider },
    });
    match form {
        Form::Plain => paladin,
        Form::Inline => json!({ "inline": paladin }),
        Form::File => {
            let file = format!("{name}.yaml");
            std::fs::write(dir.join(&file), paladin.to_string()).expect("write Paladin file");
            json!({ "file": file })
        }
    }
}

/// A configuration of `battalion_type` with the entries `one` and `two`; a Conclave takes
/// `third` as its aggregator.
fn config(battalion_type: &str, one: Value, two: Value, third: Value) -> Value {
    match battalion_type {
        "conclave" => json!({
            "type": "conclave", "name": "t", "experts": [one, two], "aggregator": third,
        }),
        "maneuver" => json!({
            "type": "maneuver", "name": "t", "flow": "one -> two", "paladins": [one, two],
        }),
        "campaign" => json!({
            "type": "campaign", "name": "t", "start_node": "a",
            "nodes": [{ "id": "a", "paladin": one }, { "id": "b", "paladin": two }],
            "edges": [{ "from": "a", "to": "b" }],
        }),
        "chain-of-command" => json!({
            "type": "chain-of-command", "name": "t", "commander": one, "delegates": [two],
        }),
        other => json!({ "type": other, "name": "t", "paladins": [one, two] }),
    }
}

/// A loopback base URL, and whether anything has connected to it. A connection is dropped at
/// once, so that a request that should not be made fails fast instead of waiting for an answer.
fn counting_listener() -> (String, Arc<AtomicBool>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!(
        "http://{}/v1",
        listener.local_addr().expect("local address")
    );
    let connected = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&connected);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            seen.store(true, Ordering::SeqCst);
            drop(stream);
        }
    });
    (url, connected)
}

/// Writes `config` (JSON is YAML) into `dir` and runs it. With `keys`, every provider's key is
/// set. Returns the output and whether any provider base URL was connected to.
fn run(dir: &Path, battalion_type: &str, config: &Value, keys: bool) -> (Output, bool) {
    std::fs::write(dir.join("battalion.yaml"), config.to_string()).expect("write config");
    let (url, connected) = counting_listener();

    let mut command = Command::new(env!("CARGO_BIN_EXE_paladin-cli"));
    command
        .args(["battalion", "run", "-c", "battalion.yaml"])
        .args(["-t", battalion_type])
        .current_dir(dir)
        .env_clear()
        .env("HOME", dir)
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for provider in ["OPENAI", "ANTHROPIC", "DEEPSEEK"] {
        command.env(format!("{provider}_BASE_URL"), &url);
        if keys {
            command.env(format!("{provider}_API_KEY"), KEY);
        }
    }
    let mut child = command.spawn().expect("run paladin-cli");
    // A command that stops before it reads closes the pipe; that is not the test's failure.
    let _ = child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(format!("{INPUT}\n").as_bytes());
    let output = child.wait_with_output().expect("wait for paladin-cli");
    (output, connected.load(Ordering::SeqCst))
}

/// The run is refused as a user error that names `entry` and `provider`, with nothing on
/// standard output, no request, and no prompt, key or input in the message.
fn assert_refused((output, connected): (Output, bool), entry: &str, provider: &str, what: &str) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!connected, "{what}: a request was made:\n{stderr}");
    assert_eq!(output.status.code(), Some(1), "{what}:\n{stderr}");
    let expected = format!("{entry} names provider \"{provider}\". {SUPPORTS}");
    assert!(
        stderr.contains(&expected),
        "{what}: expected `{expected}`:\n{stderr}"
    );
    assert_eq!(stdout, "", "{what}");
    for secret in [PROMPT, KEY, INPUT] {
        assert!(!stderr.contains(secret), "{what}: {secret} in:\n{stderr}");
    }
}

#[test]
fn another_provider_is_refused_in_every_running_type_and_entry_form() {
    for battalion_type in RUNNING_TYPES {
        for &form in FORMS {
            // With and without keys: the refusal comes before the key check.
            for keys in [false, true] {
                let directory = tempfile::tempdir().expect("temp dir");
                let dir = directory.path();
                let config = config(
                    battalion_type,
                    entry(dir, form, "one", "openai"),
                    entry(dir, form, "two", "anthropic"),
                    entry(dir, form, "three", "openai"),
                );
                let what = format!("{battalion_type}, {form:?}, keys: {keys}");
                assert_refused(
                    run(dir, battalion_type, &config, keys),
                    "Paladin 2 (\"two\")",
                    "anthropic",
                    &what,
                );
            }
        }
    }
}

#[test]
fn the_aggregator_of_a_conclave_is_checked() {
    for &form in FORMS {
        let directory = tempfile::tempdir().expect("temp dir");
        let dir = directory.path();
        let config = config(
            "conclave",
            entry(dir, form, "one", "openai"),
            entry(dir, form, "two", "openai"),
            entry(dir, form, "three", "deepseek"),
        );
        assert_refused(
            run(dir, "conclave", &config, false),
            "The aggregator (\"three\")",
            "deepseek",
            &format!("{form:?}"),
        );
    }
}

/// The loader does not validate an inline Paladin, so a name it has never heard of gets here.
#[test]
fn an_unknown_or_differently_spelled_provider_is_refused() {
    for provider in ["gemini", "OpenAI"] {
        let directory = tempfile::tempdir().expect("temp dir");
        let dir = directory.path();
        let config = config(
            "formation",
            entry(dir, Form::Plain, "one", provider),
            entry(dir, Form::Plain, "two", "openai"),
            Value::Null,
        );
        assert_refused(
            run(dir, "formation", &config, true),
            "Paladin 1 (\"one\")",
            provider,
            provider,
        );
    }
}

/// The loader refuses an unknown name in a `file:` entry, with a list that `agent run` accepts
/// and `battalion run` does not. The refusal here is the Battalion's.
#[test]
fn an_unknown_provider_in_a_file_entry_is_answered_with_the_battalion_rule() {
    for battalion_type in RUNNING_TYPES {
        let directory = tempfile::tempdir().expect("temp dir");
        let dir = directory.path();
        let config = config(
            battalion_type,
            entry(dir, Form::File, "one", "openai"),
            entry(dir, Form::File, "two", "gemini"),
            entry(dir, Form::File, "three", "openai"),
        );

        let (output, connected) = run(dir, battalion_type, &config, false);

        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!connected, "{battalion_type}");
        assert_eq!(output.status.code(), Some(1), "{battalion_type}:\n{stderr}");
        for text in ["Paladin 2 (file \"two.yaml\")", SUPPORTS] {
            assert!(stderr.contains(text), "{battalion_type}: {text}:\n{stderr}");
        }
        assert!(!stderr.contains("deepseek"), "{battalion_type}:\n{stderr}");
    }
}

/// An `openai` battalion gets as far as it did: to the OpenAI key.
#[test]
fn an_openai_battalion_still_asks_for_the_openai_key() {
    for battalion_type in RUNNING_TYPES {
        for &form in FORMS {
            let directory = tempfile::tempdir().expect("temp dir");
            let dir = directory.path();
            let config = config(
                battalion_type,
                entry(dir, form, "one", "openai"),
                entry(dir, form, "two", "openai"),
                entry(dir, form, "three", "openai"),
            );
            let (output, connected) = run(dir, battalion_type, &config, false);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let what = format!("{battalion_type}, {form:?}");
            assert!(!connected, "{what}");
            assert!(
                stderr.contains("Missing API key") && stderr.contains("OPENAI_API_KEY"),
                "{what}:\n{stderr}"
            );
        }
    }
}

/// These two do not run at all, so there is nothing to refuse.
#[test]
fn a_type_that_does_not_run_says_so_as_before() {
    for battalion_type in ["campaign", "chain-of-command"] {
        let directory = tempfile::tempdir().expect("temp dir");
        let dir = directory.path();
        let config = config(
            battalion_type,
            entry(dir, Form::Plain, "one", "anthropic"),
            entry(dir, Form::Plain, "two", "anthropic"),
            Value::Null,
        );
        let (output, connected) = run(dir, battalion_type, &config, false);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!connected, "{battalion_type}");
        assert!(
            stderr.contains("not yet implemented in CLI"),
            "{battalion_type}:\n{stderr}"
        );
    }
}
