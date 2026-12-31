//! What `--quiet` leaves (HYG-13).
//!
//! The contract: stdout carries the requested result and nothing else; errors and warnings go to
//! stderr; exit codes do not change.
//!
//! The output mode is process-wide, so these tests start the real binary and never set the mode
//! here. Each child runs in a temporary directory with a cleared environment; the variables go to
//! the child only and this process's environment is never written (HYG-07). `HTTPS_PROXY` points
//! at a closed loopback port and no real key is set, so no request leaves the host. The runs that
//! need an answer from a provider get one from a local stand-in, through `OPENAI_BASE_URL`.

use paladin::application::cli::config::load_battalion_config;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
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
    cli_command(dir, args, extra_env)
        .output()
        .expect("run paladin-cli")
}

/// The command [`run_cli`] runs.
fn cli_command(dir: &Path, args: &[&str], extra_env: &[(&str, &str)]) -> Command {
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
    command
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

/// Runs `args`, then `args` with `--quiet`, each in a directory of its own, and returns both
/// runs with their directories.
fn normal_and_quiet(args: &[&str]) -> (Output, TempDir, Output, TempDir) {
    let (normal_dir, quiet_dir) = (temp_dir(), temp_dir());
    let normal = run_cli(normal_dir.path(), args, &[]);
    let quiet_args: Vec<&str> = args.iter().copied().chain(["--quiet"]).collect();
    let quiet = run_cli(quiet_dir.path(), &quiet_args, &[]);
    (normal, normal_dir, quiet, quiet_dir)
}

#[test]
fn quiet_features_prints_the_table_and_nothing_else() {
    for args in [&["features"][..], &["features", "--category", "battalion"]] {
        let (normal, _a, quiet, _b) = normal_and_quiet(args);
        let table = stdout_of(&quiet);

        assert_eq!(quiet.status.code(), Some(0), "{args:?}");
        assert_eq!(stderr_of(&quiet), "", "{args:?}");
        assert!(table.starts_with('┌'), "{args:?}:\n{table}");
        assert!(table.trim_end().ends_with('┘'), "{args:?}:\n{table}");
        assert!(table.contains("Description"), "{args:?}:\n{table}");
        assert!(table.contains("Chain of Command"), "{args:?}:\n{table}");
        for noise in [
            "Usage:",
            "Status Legend",
            "Paladin Features",
            "Documentation:",
            "Filtered by category",
        ] {
            assert!(!table.contains(noise), "{noise:?} in {args:?}:\n{table}");
        }
        // The normal run shows the same table.
        assert!(stdout_of(&normal).contains(&table), "{args:?}");
    }
}

#[test]
fn features_json_is_the_same_with_quiet() {
    let (normal, _a, quiet, _b) = normal_and_quiet(&["features", "--format", "json"]);

    assert_same_output(&normal, &quiet);
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout_of(&quiet)).expect("features --format json is JSON");
    assert!(parsed.as_array().is_some_and(|list| !list.is_empty()));
}

/// D-09: the warning about a malformed `.env` is not silenced.
#[test]
fn quiet_keeps_the_malformed_env_file_warning() {
    let dir = dir_with_env("BROKEN line\n");

    let output = run_cli(dir.path(), &["features", "--quiet"], &[]);

    let stderr = stderr_of(&output);
    assert!(stderr.starts_with("Warning: .env: Line 1 "), "{stderr}");
    assert!(
        !stdout_of(&output).contains("Warning"),
        "{}",
        stdout_of(&output)
    );
}

const COUNCIL: [&str; 7] = [
    "council",
    "--topic",
    "Releases",
    "--participants",
    "2",
    "--max-rounds",
    "1",
];

/// The statements of a council run, without the mark the formatter puts in front of them.
fn statements(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .map(|line| line.trim_start_matches('ℹ').trim_start())
        .filter(|line| line.starts_with("As the ") || line.starts_with("🗣️"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn quiet_council_prints_every_statement_and_the_summary() {
    let (normal, _a, quiet, _b) = normal_and_quiet(&COUNCIL);
    let stdout = stdout_of(&quiet);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stderr_of(&quiet), "");
    assert_eq!(statements(&stdout).len(), 4, "{stdout}");
    assert_eq!(statements(&stdout), statements(&stdout_of(&normal)));
    for result in ["Round 1", "Discussion Topic: Releases", "Conclusion:"] {
        assert!(stdout.contains(result), "{result:?} in:\n{stdout}");
    }
    for noise in ["Configuration", "Discussion ━━", "completed!", "ℹ"] {
        assert!(!stdout.contains(noise), "{noise:?} in:\n{stdout}");
    }
}

/// The saved transcript without its two time stamps.
fn transcript(dir: &TempDir) -> String {
    std::fs::read_to_string(dir.path().join("transcript.md"))
        .expect("read the transcript")
        .lines()
        .filter(|line| !line.starts_with("Started: ") && !line.starts_with("Ended: "))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn quiet_council_saves_the_same_transcript_without_saying_so() {
    let args: Vec<&str> = COUNCIL
        .iter()
        .copied()
        .chain(["--save", "transcript.md"])
        .collect();

    let (normal, normal_dir, quiet, quiet_dir) = normal_and_quiet(&args);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr_of(&quiet));
    assert_eq!(transcript(&quiet_dir), transcript(&normal_dir));
    assert!(stdout_of(&normal).contains("transcript.md"));
    assert!(
        !stdout_of(&quiet).contains("transcript.md"),
        "{}",
        stdout_of(&quiet)
    );
}

const MUSTER: [&str; 6] = [
    "muster",
    "--task",
    "Process this",
    "--no-review",
    "--output",
    "battalion.yaml",
];

#[test]
fn quiet_muster_writes_the_file_and_only_warns() {
    let (_normal, _a, quiet, quiet_dir) = normal_and_quiet(&MUSTER);

    assert_eq!(stdout_of(&quiet), "");
    let stderr = stderr_of(&quiet);
    assert!(stderr.contains("Using template fallback"), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(quiet_dir.path().join("battalion.yaml").is_file());
    assert_eq!(quiet.status.code(), Some(0));
}

#[test]
fn features_output_without_a_flag() {
    let output = run_cli(temp_dir().path(), &["features"], &[]);

    insta::assert_snapshot!("features_normal", stdout_of(&output));
}

#[test]
fn council_output_without_a_flag() {
    let output = run_cli(temp_dir().path(), &COUNCIL, &[]);

    insta::assert_snapshot!("council_normal", stdout_of(&output));
}

#[test]
fn muster_output_without_a_flag() {
    let output = run_cli(temp_dir().path(), &MUSTER, &[]);

    insta::assert_snapshot!("muster_normal", stdout_of(&output));
}

/// The wizard needs a terminal, and a child with captured streams has none: it stops at the
/// first prompt, after everything that comes before it.
#[test]
fn quiet_onboarding_without_a_terminal_prints_only_the_error() {
    let (normal, _a, quiet, _b) = normal_and_quiet(&["onboarding"]);

    assert_eq!(quiet.status.code(), Some(2), "{}", stderr_of(&quiet));
    assert_eq!(quiet.status.code(), normal.status.code());
    assert_eq!(stdout_of(&quiet), "");
    assert!(stderr_of(&quiet).contains("not a terminal"));
    assert_eq!(stderr_of(&quiet), stderr_of(&normal));
    assert!(stdout_of(&normal).contains("This wizard will help you:"));
}

// Commands that print directly (plan 70.1-07).

/// A local provider. Each pair is a text the request body holds and the answer to it.
fn mock_provider(answers: &[(&str, &str)]) -> mockito::ServerGuard {
    let mut server = mockito::Server::new();
    for (in_request, answer) in answers {
        let body = serde_json::json!({
            "id": "chatcmpl-quiet-flag-test",
            "object": "chat.completion",
            "created": 1,
            "model": "gpt-4o-mini",
            "choices": [{
                "index": 0,
                "message": { "role": "assistant", "content": answer },
                "finish_reason": "stop"
            }],
            "usage": { "prompt_tokens": 5, "completion_tokens": 3, "total_tokens": 8 }
        });
        server
            .mock("POST", "/chat/completions")
            .match_body(mockito::Matcher::Regex((*in_request).to_owned()))
            .with_header("content-type", "application/json")
            .with_body(body.to_string())
            .create();
    }
    server
}

/// Runs `args` against `provider` with [`MARKER`] as the key and `stdin` piped in. The key must
/// be in neither stream.
fn run_with_provider(
    dir: &Path,
    args: &[&str],
    provider: &mockito::ServerGuard,
    stdin: &str,
) -> Output {
    let url = provider.url();
    let env = [
        ("OPENAI_BASE_URL", url.as_str()),
        ("OPENAI_API_KEY", MARKER),
    ];
    let mut child = cli_command(dir, args, &env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run paladin-cli");
    // A command that stops before it reads closes the pipe; that is not the test's failure.
    let _ = child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(stdin.as_bytes());
    let output = child.wait_with_output().expect("wait for paladin-cli");
    for (stream, text) in [
        ("stdout", stdout_of(&output)),
        ("stderr", stderr_of(&output)),
    ] {
        assert!(!text.contains(MARKER), "value on {stream}:\n{text}");
    }
    output
}

const AGENT_YAML: &str = "name: quiet-agent\n\
    system_prompt: \"You are role-solo.\"\n\
    model: gpt-4o-mini\n\
    max_loops: 1\n\
    provider:\n  type: openai\n";

/// `agent run` on [`AGENT_YAML`], with `extra` behind it.
fn agent_run(extra: &[&str]) -> (Output, TempDir) {
    let dir = temp_dir();
    std::fs::write(dir.path().join("agent.yaml"), AGENT_YAML).expect("write agent.yaml");
    let provider = mock_provider(&[("role-solo", "forty-two")]);
    let args: Vec<&str> = ["agent", "run", "-c", "agent.yaml", "-i", "Q"]
        .into_iter()
        .chain(extra.iter().copied())
        .collect();
    let output = run_with_provider(dir.path(), &args, &provider, "");
    (output, dir)
}

#[test]
fn quiet_agent_run_prints_the_answer_and_one_newline() {
    for extra in [&["--quiet"][..], &["--quiet", "--verbose"]] {
        let (output, _dir) = agent_run(extra);

        assert_eq!(stdout_of(&output), "forty-two\n", "{extra:?}");
        assert_eq!(stderr_of(&output), "", "{extra:?}");
        assert_eq!(output.status.code(), Some(0), "{extra:?}");
    }
}

#[test]
fn agent_run_without_a_flag_prints_the_rulers_and_the_answer() {
    let (output, _dir) = agent_run(&[]);

    let ruler = "─".repeat(60);
    assert_eq!(
        stdout_of(&output),
        format!("\n{ruler}\nforty-two\n{ruler}\n")
    );
    assert_eq!(stderr_of(&output), "");
}

#[test]
fn quiet_agent_run_with_output_writes_the_file_and_prints_nothing() {
    let (output, dir) = agent_run(&["--output", "result.json", "--quiet"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert_eq!(stdout_of(&output), "");
    let written = std::fs::read_to_string(dir.path().join("result.json")).expect("result.json");
    let result: serde_json::Value = serde_json::from_str(&written).expect("result is JSON");
    assert_eq!(result["output"], "forty-two");
}

#[test]
fn quiet_agent_run_without_a_key_reports_the_error_as_before() {
    let dir = temp_dir();
    std::fs::write(dir.path().join("agent.yaml"), AGENT_YAML).expect("write agent.yaml");
    let args = ["agent", "run", "-c", "agent.yaml", "-i", "Q"];

    let normal = run_cli(dir.path(), &args, &[]);
    let quiet = run_cli(dir.path(), &[&args[..], &["--quiet"]].concat(), &[]);

    assert_eq!(stdout_of(&quiet), "");
    assert!(
        stderr_of(&quiet).contains("OPENAI_API_KEY"),
        "{}",
        stderr_of(&quiet)
    );
    assert_eq!(stderr_of(&quiet), stderr_of(&normal));
    assert_eq!(quiet.status.code(), normal.status.code());
    assert_ne!(quiet.status.code(), Some(0));
}

#[test]
fn quiet_agent_new_writes_the_file_and_prints_nothing() {
    let (normal, _a, quiet, quiet_dir) =
        normal_and_quiet(&["agent", "new", "--name", "a", "--output", "agent.yaml"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr_of(&quiet));
    assert_eq!(stdout_of(&quiet), "");
    assert!(quiet_dir.path().join("agent.yaml").is_file());
    assert!(stdout_of(&normal).contains("Created Paladin template"));
}

/// One battalion entry that holds its fields directly, as the lines of a YAML mapping.
fn entry_lines(name: &str) -> [String; 6] {
    [
        format!("name: {name}"),
        format!("system_prompt: \"You are role-{name}.\""),
        "model: gpt-4o-mini".to_owned(),
        "max_loops: 1".to_owned(),
        "provider:".to_owned(),
        "  type: openai".to_owned(),
    ]
}

/// A battalion file of `kind`, with the Paladins `one` and `two` (and an aggregator for a
/// Conclave). `flow` is used by a Maneuver only.
fn battalion_yaml(kind: &str, flow: &str) -> String {
    let list = |names: &[&str]| -> String {
        names
            .iter()
            .map(|name| format!("  - {}\n", entry_lines(name).join("\n    ")))
            .collect()
    };
    let head = format!("type: {kind}\nname: quiet-{kind}\n");
    match kind {
        "conclave" => format!(
            "{head}experts:\n{}aggregator:\n  {}\n",
            list(&["one", "two"]),
            entry_lines("aggregator").join("\n  ")
        ),
        "maneuver" => format!(
            "{head}flow: \"{flow}\"\nvisualize: ascii\npaladins:\n{}",
            list(&["one", "two"])
        ),
        _ => format!("{head}paladins:\n{}", list(&["one", "two"])),
    }
}

/// Writes [`battalion_yaml`] to `dir/battalion.yaml`.
fn write_battalion(dir: &Path, kind: &str, flow: &str) -> PathBuf {
    let path = dir.join("battalion.yaml");
    std::fs::write(&path, battalion_yaml(kind, flow)).expect("write battalion.yaml");
    path
}

/// The fixtures of these tests load with the loader `battalion run` and `maneuver` use, so a
/// fixture that stops loading is named as such.
#[test]
fn battalion_fixtures_load() {
    for kind in ["formation", "phalanx", "conclave", "maneuver"] {
        let dir = temp_dir();
        let path = write_battalion(dir.path(), kind, "one -> two");

        let loaded =
            load_battalion_config(&path).unwrap_or_else(|error| panic!("{kind} fixture: {error}"));

        assert_eq!(loaded.battalion_type(), kind);
    }
}

/// `maneuver validate` on a fixture with `flow`, without and with `--quiet`.
fn validate_flow(flow: &str) -> (Output, Output) {
    let dir = temp_dir();
    write_battalion(dir.path(), "maneuver", flow);
    let args = ["maneuver", "validate", "-c", "battalion.yaml"];
    let normal = run_cli(dir.path(), &args, &[]);
    let quiet = run_cli(dir.path(), &[&args[..], &["--quiet"]].concat(), &[]);
    (normal, quiet)
}

#[test]
fn quiet_maneuver_validate_prints_the_verdict_only() {
    let (normal, quiet) = validate_flow("one -> two");

    assert_eq!(stdout_of(&quiet), "✓ Configuration is valid\n");
    assert_eq!(stderr_of(&quiet), "");
    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout_of(&normal).lines().count(), 3);
}

/// An invalid flow, and a flow that names a Paladin the file lacks. Without the flag the second
/// one prints a check mark before the error.
#[test]
fn quiet_maneuver_validate_reports_a_bad_flow_on_stderr_only() {
    for (flow, in_error) in [
        ("one -> ", "Invalid flow expression"),
        ("one -> three", "three"),
    ] {
        let (normal, quiet) = validate_flow(flow);

        assert_eq!(stdout_of(&quiet), "", "{flow}");
        assert!(
            stderr_of(&quiet).contains(in_error),
            "{flow}: {}",
            stderr_of(&quiet)
        );
        assert_eq!(stderr_of(&quiet), stderr_of(&normal), "{flow}");
        assert_eq!(quiet.status.code(), normal.status.code(), "{flow}");
        assert_ne!(quiet.status.code(), Some(0), "{flow}");
    }
}

#[test]
fn quiet_maneuver_visualize_prints_the_diagram_only() {
    let dir = temp_dir();
    write_battalion(dir.path(), "maneuver", "one -> two");
    let args = [
        "maneuver",
        "visualize",
        "-c",
        "battalion.yaml",
        "--format",
        "mermaid",
        "--quiet",
    ];

    let shown = run_cli(dir.path(), &args, &[]);
    let saved = run_cli(
        dir.path(),
        &[&args[..], &["--output", "flow.mmd"]].concat(),
        &[],
    );

    let diagram = std::fs::read_to_string(dir.path().join("flow.mmd")).expect("flow.mmd");
    assert!(!diagram.is_empty());
    assert_eq!(stdout_of(&shown), format!("{diagram}\n"));
    assert_eq!(stdout_of(&saved), "");
    assert_eq!(stderr_of(&saved), "");
    assert_eq!(saved.status.code(), Some(0));
}

#[test]
fn quiet_graph_export_writes_the_file_and_prints_nothing() {
    let graph = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("crates/paladin-battalion/tests/fixtures/graph_docs/linear.json");
    let golden = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("crates/paladin-battalion/tests/golden/export/linear.mermaid");
    let graph = graph.to_str().expect("UTF-8 path");

    let (normal, _a, quiet, quiet_dir) = normal_and_quiet(&[
        "graph",
        "export",
        graph,
        "--format",
        "mermaid",
        "--out",
        "diagram.mmd",
    ]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr_of(&quiet));
    assert_eq!(stdout_of(&quiet), "");
    assert_eq!(
        std::fs::read_to_string(quiet_dir.path().join("diagram.mmd")).expect("diagram.mmd"),
        std::fs::read_to_string(golden).expect("golden")
    );
    assert_eq!(stdout_of(&normal), "wrote diagram to diagram.mmd\n");
}

/// The answers of the stand-in provider to the Paladins of [`battalion_yaml`].
const ANSWERS: [(&str, &str); 3] = [
    ("role-one", "answer from one"),
    ("role-two", "answer from two"),
    ("role-aggregator", "the synthesis"),
];

/// The types that read their input from standard input, each with the prompt it shows and what
/// `--quiet` leaves on stdout.
const PIPED_TYPES: [(&str, &str, &str); 3] = [
    (
        "formation",
        "Enter input for Formation:",
        "answer from two\n",
    ),
    (
        "phalanx",
        "Enter input for Phalanx:",
        "Paladin 1:\nanswer from one\nPaladin 2:\nanswer from two\n",
    ),
    (
        "conclave",
        "Enter task for expert analysis:",
        "the synthesis\n",
    ),
];

/// `battalion run` of `kind` with `Q` piped in and `extra` behind the arguments.
fn battalion_run(kind: &str, extra: &[&str]) -> (Output, TempDir) {
    let dir = temp_dir();
    write_battalion(dir.path(), kind, "one -> two");
    let provider = mock_provider(&ANSWERS);
    let args: Vec<&str> = ["battalion", "run", "-c", "battalion.yaml", "-t", kind]
        .into_iter()
        .chain(extra.iter().copied())
        .collect();
    let output = run_with_provider(dir.path(), &args, &provider, "Q\n");
    (output, dir)
}

/// The stdout of a run of `kind` without a flag, which must succeed.
fn normal_battalion_stdout(kind: &str) -> String {
    let (output, _dir) = battalion_run(kind, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert_eq!(stderr_of(&output), "");
    stdout_of(&output)
}

// The output without a flag holds no time and no figure that changes between runs.

#[test]
fn formation_output_without_a_flag() {
    insta::assert_snapshot!("formation_normal", normal_battalion_stdout("formation"));
}

#[test]
fn phalanx_output_without_a_flag() {
    insta::assert_snapshot!("phalanx_normal", normal_battalion_stdout("phalanx"));
}

#[test]
fn conclave_output_without_a_flag() {
    insta::assert_snapshot!("conclave_normal", normal_battalion_stdout("conclave"));
}

#[test]
fn quiet_battalion_run_prints_the_result_only() {
    for (kind, prompt, result) in PIPED_TYPES {
        for extra in [&["--quiet"][..], &["--quiet", "--verbose"]] {
            let (output, _dir) = battalion_run(kind, extra);

            assert_eq!(output.status.code(), Some(0), "{kind} {extra:?}");
            assert_eq!(stdout_of(&output), result, "{kind} {extra:?}");
            // The prompt, and nothing else.
            assert_eq!(
                stderr_of(&output).trim(),
                format!("? {prompt}"),
                "{kind} {extra:?}"
            );
        }
    }
}

#[test]
fn quiet_battalion_run_with_output_writes_the_file_and_prints_nothing() {
    for (kind, _, _) in PIPED_TYPES {
        let (output, dir) = battalion_run(kind, &["--output", "result.json", "--quiet"]);

        assert_eq!(output.status.code(), Some(0), "{kind}");
        assert_eq!(stdout_of(&output), "", "{kind}");
        let written = std::fs::read_to_string(dir.path().join("result.json"))
            .unwrap_or_else(|error| panic!("{kind}: {error}"));
        let parsed: serde_json::Value = serde_json::from_str(&written).expect("result is JSON");
        assert!(parsed.is_object(), "{kind}: {written}");
        assert!(written.contains("answer from two"), "{kind}: {written}");
    }
}

#[test]
fn quiet_battalion_new_writes_the_file_and_prints_nothing() {
    let (normal, _a, quiet, quiet_dir) = normal_and_quiet(&[
        "battalion",
        "new",
        "--name",
        "b",
        "--type",
        "formation",
        "--output",
        "new.yaml",
    ]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr_of(&quiet));
    assert_eq!(stdout_of(&quiet), "");
    assert!(quiet_dir.path().join("new.yaml").is_file());
    assert!(stdout_of(&normal).contains("Created Battalion template"));
}

/// A Maneuver asks for its input on a terminal, and a child with captured streams has none: the
/// run stops at the prompt, after the diagram the file asks for.
fn maneuver_run(extra: &[&str]) -> Output {
    battalion_run("maneuver", extra).0
}

#[test]
fn maneuver_output_without_a_flag() {
    insta::assert_snapshot!("maneuver_normal", stdout_of(&maneuver_run(&[])));
}

#[test]
fn quiet_maneuver_run_without_a_terminal_prints_only_the_error() {
    let normal = maneuver_run(&[]);
    let quiet = maneuver_run(&["--quiet"]);

    assert_eq!(stdout_of(&quiet), "");
    assert!(
        stderr_of(&quiet).contains("require a TTY"),
        "{}",
        stderr_of(&quiet)
    );
    assert_eq!(stderr_of(&quiet), stderr_of(&normal));
    assert_eq!(quiet.status.code(), Some(1));
    assert_eq!(normal.status.code(), Some(1));
}

/// The command line of the MCP server the integration tests use, as separate words.
fn mcp_test_server() -> (&'static str, String) {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/mcp_test_server.py");
    ("python3", script.to_str().expect("UTF-8 path").to_owned())
}

/// A server entry of `config.yml` that runs `command` with `args`.
fn server_entry(name: &str, server_type: &str, command: &str, args: &[&str]) -> String {
    let quoted = |text: &str| serde_json::to_string(text).expect("quote");
    let args: Vec<String> = args.iter().map(|arg| quoted(arg)).collect();
    format!(
        "    - name: {}\n      server_type: {}\n      command: {}\n      args: [{}]\n",
        quoted(name),
        quoted(server_type),
        quoted(command),
        args.join(", ")
    )
}

/// A directory with a `config.yml` whose arsenal holds `servers` (see [`server_entry`]).
fn dir_with_servers(servers: &[String]) -> TempDir {
    let dir = temp_dir();
    let list = if servers.is_empty() {
        " []\n".to_owned()
    } else {
        format!("\n{}", servers.concat())
    };
    std::fs::write(
        dir.path().join("config.yml"),
        format!(
            "llm_type: openai\nllm_url: http://localhost\nllm_api_key: \"\"\n\
             server:\n  host: 127.0.0.1\n  port: 1111\nsources: []\nmax_file_size: 1\n\
             arsenal:\n  default_timeout_seconds: 30\n  max_concurrent_tools: 5\n  \
             mcp_servers:{list}"
        ),
    )
    .expect("write config.yml");
    dir
}

/// One server that answers and one whose program does not exist.
fn dir_with_a_good_and_a_broken_server() -> TempDir {
    let (python, script) = mcp_test_server();
    dir_with_servers(&[
        server_entry("good", "stdio", python, &[&script]),
        server_entry("broken", "stdio", "/nonexistent/mcp-server", &[]),
    ])
}

/// `arsenal list` in `dir`, without and with `--quiet`.
fn arsenal_list(dir: &TempDir) -> (Output, Output) {
    let normal = run_cli(dir.path(), &["arsenal", "list"], &[]);
    let quiet = run_cli(dir.path(), &["arsenal", "list", "--quiet"], &[]);
    assert_eq!(quiet.status.code(), normal.status.code());
    (normal, quiet)
}

#[test]
fn arsenal_list_output_without_a_flag() {
    let (normal, _quiet) = arsenal_list(&dir_with_a_good_and_a_broken_server());

    insta::assert_snapshot!("arsenal_list_normal", stdout_of(&normal));
}

#[test]
fn quiet_arsenal_list_prints_the_table_and_keeps_the_failed_server() {
    let (_normal, quiet) = arsenal_list(&dir_with_a_good_and_a_broken_server());
    let stdout = stdout_of(&quiet);
    let rows: Vec<&str> = stdout.lines().collect();

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr_of(&quiet));
    assert_eq!(rows.len(), 4, "{stdout}");
    assert!(rows[0].starts_with("Tool Name"), "{stdout}");
    for (row, name, status) in [
        (rows[1], "echo", "connected"),
        (rows[2], "calculator", "connected"),
        (rows[3], "<broken>", "failed"),
    ] {
        assert!(row.starts_with(name), "{stdout}");
        assert!(row.ends_with(status), "{stdout}");
    }
    assert!(
        stderr_of(&quiet).contains("Connection failed"),
        "{}",
        stderr_of(&quiet)
    );
}

#[test]
fn quiet_arsenal_list_reports_an_unknown_server_type_on_stderr() {
    let dir = dir_with_servers(&[server_entry("odd", "carrier-pigeon", "true", &[])]);

    let (_normal, quiet) = arsenal_list(&dir);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr_of(&quiet));
    assert_eq!(stdout_of(&quiet), "");
    let stderr = stderr_of(&quiet);
    // There is no row for such a server, so the notice has to name it.
    assert!(
        stderr.contains("Unknown server type: carrier-pigeon (server 'odd')"),
        "{stderr}"
    );
}

#[test]
fn quiet_arsenal_list_with_no_server_prints_the_notice_on_stderr() {
    let (normal, quiet) = arsenal_list(&dir_with_servers(&[]));

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr_of(&quiet));
    assert_eq!(stdout_of(&quiet), "");
    assert_eq!(stderr_of(&quiet), "⚠ No MCP servers configured.\n");
    assert!(stdout_of(&normal).contains("To add MCP servers"));
}

#[test]
fn quiet_arsenal_test_prints_the_tool_list() {
    let (python, script) = mcp_test_server();
    let command = format!("{python} {script}");

    let output = run_cli(
        temp_dir().path(),
        &["arsenal", "test", "--mcp-stdio", &command, "--quiet"],
        &[],
    );
    let stdout = stdout_of(&output);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert!(stdout.starts_with("Tool Name"), "{stdout}");
    for result in ["echo", "calculator", "\"message\""] {
        assert!(stdout.contains(result), "{result:?} in:\n{stdout}");
    }
    for noise in [
        "Testing MCP",
        "Connected",
        "Discover",
        "Summary",
        "Latency",
        "schema (",
        "═",
        "─",
    ] {
        assert!(!stdout.contains(noise), "{noise:?} in:\n{stdout}");
    }
}

#[test]
fn quiet_arsenal_test_reports_a_failed_connection_on_stderr() {
    for transport in [
        ["--mcp-stdio", "/nonexistent/mcp-server"],
        ["--mcp-streamable-http", "http://127.0.0.1:9/mcp"],
    ] {
        let dir = temp_dir();
        let args = [&["arsenal", "test"][..], &transport[..]].concat();

        let normal = run_cli(dir.path(), &args, &[]);
        let quiet = run_cli(dir.path(), &[&args[..], &["--quiet"]].concat(), &[]);

        assert_eq!(stdout_of(&quiet), "", "{transport:?}");
        assert!(
            stderr_of(&quiet).contains("Connection failed after"),
            "{transport:?}: {}",
            stderr_of(&quiet)
        );
        assert_eq!(quiet.status.code(), normal.status.code(), "{transport:?}");
        assert_ne!(quiet.status.code(), Some(0), "{transport:?}");
    }
}
