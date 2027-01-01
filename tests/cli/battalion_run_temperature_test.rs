//! A `temperature` a Battalion entry does not write is not a request (Phase 70.1, owner ruling
//! of 2027-01-01). `battalion run` handed the builder 0.7 for such an entry, and the builder
//! refused it on a model that takes only one temperature. `agent_run_temperature_test` is the
//! same rule for `agent run`.
//!
//! The tests start the real binary in a temporary directory with a cleared environment. The
//! provider's base URL names a loopback stand-in, so no request leaves the host and the key is
//! not one.
//!
//! A Formation, a Phalanx and a Conclave read their input line from a pipe. A Maneuver asks for
//! it on a terminal only, so util-linux `script` gives it one, and it is covered on Linux alone.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use mockito::{Matcher, Server};
use serde_json::{Value, json};
use tempfile::TempDir;

use super::agent_run_temperature_test::{KEY, OPENAI, reply, sends};

/// The types `battalion run` executes. All of them build their Paladins the same way.
const RUNNING_TYPES: &[&str] = &["formation", "phalanx", "conclave", "maneuver"];

/// The running types this platform can feed an input line to.
const TYPES_THAT_CAN_BE_FED: &[&str] = if cfg!(target_os = "linux") {
    RUNNING_TYPES
} else {
    &["formation", "phalanx", "conclave"]
};

/// Takes one temperature only.
const FIXED: &str = "gpt-5-mini";
/// Takes a range.
const RANGE: &str = "gpt-4o-mini";

const REFUSAL: &str = "model 'gpt-5-mini' on provider 'openai' does not accept parameter \
                       'temperature' = 0.7: it takes only 1";

/// The three forms of a Paladin entry.
#[derive(Debug, Clone, Copy)]
enum Form {
    File,
    Inline,
    Plain,
}

const FORMS: &[Form] = &[Form::File, Form::Inline, Form::Plain];

/// One Paladin: its model, the `temperature` it writes, and the `temperature` its request must
/// carry (`None`: the key is absent).
#[derive(Debug, Clone, Copy)]
struct Member {
    model: &'static str,
    writes: Option<f64>,
    sends: Option<f64>,
}

const fn member(model: &'static str, writes: Option<f64>, sends: Option<f64>) -> Member {
    Member {
        model,
        writes,
        sends,
    }
}

/// The names of the two entries, and of a Conclave's aggregator.
const NAMES: [&str; 3] = ["one", "two", "three"];

/// Stands for the Paladin in its system prompt, so that each request can be told apart.
fn marker(name: &str) -> String {
    format!("system-prompt-of-{name}")
}

/// One entry in `form`; the `file:` form writes its Paladin file into `dir`.
fn entry(dir: &Path, form: Form, name: &str, paladin: Member) -> Value {
    let mut fields = json!({
        "name": name,
        "system_prompt": marker(name),
        "model": paladin.model,
        "max_loops": 1,
        "provider": { "type": "openai" },
    });
    if let Some(temperature) = paladin.writes {
        fields["temperature"] = json!(temperature);
    }
    match form {
        Form::Plain => fields,
        Form::Inline => json!({ "inline": fields }),
        Form::File => {
            let file = format!("{name}.yaml");
            std::fs::write(dir.join(&file), fields.to_string()).expect("write Paladin file");
            json!({ "file": file })
        }
    }
}

/// Writes a Battalion of `battalion_type` into `dir` (JSON is YAML). A Conclave takes the third
/// member as its aggregator; the other types have the first two.
fn write_battalion(dir: &Path, battalion_type: &str, form: Form, cast: [Member; 3]) {
    let [one, two, three] = [0, 1, 2].map(|i| entry(dir, form, NAMES[i], cast[i]));
    let config = match battalion_type {
        "conclave" => json!({
            "type": "conclave", "name": "t", "experts": [one, two], "aggregator": three,
        }),
        "maneuver" => json!({
            "type": "maneuver", "name": "t", "flow": "one -> two", "paladins": [one, two],
        }),
        other => json!({ "type": other, "name": "t", "paladins": [one, two] }),
    };
    std::fs::write(dir.join("battalion.yaml"), config.to_string()).expect("write config");
}

/// The environment of a run against the stand-in at `url`.
fn prepare(command: &mut Command, dir: &Path, url: &str) {
    command
        .current_dir(dir)
        .env_clear()
        .env("HOME", dir)
        .env("NO_COLOR", "1")
        .env(OPENAI.base_url_var, format!("{url}/v1"))
        .env(OPENAI.key_var, KEY)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
}

/// Runs the Battalion in `dir` and gives it one line of input: on a pipe, or for a Maneuver on
/// a terminal, where `script` puts both output streams on standard output.
fn run_with_input(dir: &Path, battalion_type: &str, url: &str) -> Output {
    let mut command = if battalion_type == "maneuver" {
        let mut script = Command::new("script");
        script
            .args(["-q", "-e", "-c"])
            .arg("exec \"$PALADIN_CLI\" battalion run -c battalion.yaml -t maneuver")
            .arg("/dev/null");
        prepare(&mut script, dir, url);
        script.env("PALADIN_CLI", env!("CARGO_BIN_EXE_paladin-cli"));
        script
    } else {
        let mut cli = Command::new(env!("CARGO_BIN_EXE_paladin-cli"));
        cli.args(["battalion", "run", "-c", "battalion.yaml"])
            .args(["-t", battalion_type]);
        prepare(&mut cli, dir, url);
        cli
    };
    let mut child = command
        .stdin(Stdio::piped())
        .spawn()
        .expect("run paladin-cli");
    let mut stdin = child.stdin.take().expect("stdin is piped");
    // A command that stops before it reads closes the pipe; that is not the test's failure.
    let _ = stdin.write_all(b"hello\n");
    // Held open until the command ends, so that the terminal does not see an end of input.
    let output = child.wait_with_output().expect("wait for paladin-cli");
    drop(stdin);
    output
}

/// Every Paladin of the run sends the `temperature` its member expects, in every running type
/// and entry form.
fn assert_every_request(cast: [Member; 3]) {
    for battalion_type in TYPES_THAT_CAN_BE_FED {
        for &form in FORMS {
            let what = format!("{battalion_type}, {form:?}, {cast:?}");
            let directory = TempDir::new().expect("temp dir");
            write_battalion(directory.path(), battalion_type, form, cast);

            let mut server = Server::new();
            let members = if *battalion_type == "conclave" { 3 } else { 2 };
            let mocks: Vec<_> = (0..members)
                .map(|i| {
                    let (expected, system) = (cast[i].sends, marker(NAMES[i]));
                    server
                        .mock("POST", OPENAI.path)
                        .match_body(Matcher::PartialJson(json!({ "model": cast[i].model })))
                        .match_request(move |request| {
                            is_from(request, &system) && sends(request, expected)
                        })
                        .with_status(200)
                        .with_header("content-type", "application/json")
                        .with_body(reply(&OPENAI, cast[i].model).to_string())
                        .expect_at_least(1)
                        .create()
                })
                .collect();

            let run = run_with_input(directory.path(), battalion_type, &server.url());

            let shown = format!(
                "{}{}",
                String::from_utf8_lossy(&run.stdout),
                String::from_utf8_lossy(&run.stderr)
            );
            assert!(run.status.success(), "{what}:\n{shown}");
            for mock in mocks {
                assert!(mock.matched(), "{what}: {mock}\n{shown}");
            }
        }
    }
}

/// Whether the request is the Paladin's whose system prompt is `system`: a message starts with
/// it.
fn is_from(request: &mockito::Request, system: &str) -> bool {
    let Ok(body) = request.utf8_lossy_body() else {
        return false;
    };
    let Ok(body) = serde_json::from_str::<Value>(&body) else {
        return false;
    };
    body["messages"].as_array().is_some_and(|messages| {
        messages.iter().any(|message| {
            message["content"]
                .as_str()
                .is_some_and(|content| content.starts_with(system))
        })
    })
}

#[test]
fn entries_without_a_temperature_run_on_a_fixed_temperature_model() {
    let unwritten = member(FIXED, None, None);
    assert_every_request([unwritten, unwritten, unwritten]);
}

/// A model that takes a range still gets the 0.7 it got before, next to one that gets none.
#[test]
fn entries_without_a_temperature_keep_the_default_on_a_range_model() {
    let fixed = member(FIXED, None, None);
    let range = member(RANGE, None, Some(0.7));
    assert_every_request([fixed, range, range]);
    assert_every_request([range, fixed, fixed]);
}

/// Which entry writes a `temperature` is known entry by entry.
#[test]
fn a_written_temperature_is_sent_as_written_by_the_entry_that_writes_it() {
    let written = member(RANGE, Some(0.2), Some(0.2));
    let fixed = member(FIXED, None, None);
    let range = member(RANGE, None, Some(0.7));
    assert_every_request([written, fixed, range]);
    assert_every_request([fixed, written, written]);
}

/// Writing the default value is still a request, and the model's refusal stands. It comes
/// before the input prompt, so no terminal is needed.
#[test]
fn a_written_temperature_the_model_refuses_is_still_refused() {
    let unwritten = member(FIXED, None, None);
    let refused = member(FIXED, Some(0.7), None);
    for battalion_type in RUNNING_TYPES {
        // The second entry, and for a Conclave the aggregator too.
        let mut casts = vec![[unwritten, refused, unwritten]];
        if *battalion_type == "conclave" {
            casts.push([unwritten, unwritten, refused]);
        }
        for cast in casts {
            for &form in FORMS {
                let what = format!("{battalion_type}, {form:?}, {cast:?}");
                let directory = TempDir::new().expect("temp dir");
                let dir = directory.path();
                write_battalion(dir, battalion_type, form, cast);

                let mut server = Server::new();
                let mock = server
                    .mock("POST", Matcher::Any)
                    .with_status(200)
                    .expect(0)
                    .create();

                let mut command = Command::new(env!("CARGO_BIN_EXE_paladin-cli"));
                prepare(&mut command, dir, &server.url());
                let run = command
                    .args(["battalion", "run", "-c", "battalion.yaml"])
                    .args(["-t", battalion_type])
                    .stdin(Stdio::null())
                    .output()
                    .expect("run paladin-cli");

                let stderr = String::from_utf8_lossy(&run.stderr);
                assert!(!run.status.success(), "{what}: {run:?}");
                assert!(stderr.contains(REFUSAL), "{what}:\n{stderr}");
                mock.assert();
            }
        }
    }
}
