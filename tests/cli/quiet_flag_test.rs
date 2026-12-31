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
