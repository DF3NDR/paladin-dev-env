//! What `muster` says on its two streams (A6, A9, A15, 70.1).
//!
//! `muster` calls no model, so the runs need no key and send nothing.

use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

/// Runs `paladin-cli muster` in `dir` with a cleared environment.
fn muster(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
        .arg("muster")
        .args(["--task", "Review a document", "--no-review"])
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("NO_COLOR", "1")
        .output()
        .expect("run paladin-cli")
}

fn temp_dir() -> TempDir {
    tempfile::tempdir().expect("temp dir")
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// `--provider` and `--model` change nothing, and one line on standard error says so, with
/// `--quiet` too.
#[test]
fn an_ignored_flag_is_named_on_standard_error() {
    for (flags, named) in [
        (&["--provider", "anthropic"][..], "--provider has no effect"),
        (&["--model", "some-model"], "--model has no effect"),
        (
            &["--provider", "openai", "--model", "some-model"],
            "--provider and --model have no effect",
        ),
    ] {
        for quiet in [&[][..], &["--quiet"]] {
            let dir = temp_dir();
            let args = [flags, quiet, &["-o", "team.yaml"]].concat();

            let output = muster(dir.path(), &args);

            assert!(output.status.success(), "{}", stderr_of(&output));
            let stderr = stderr_of(&output);
            let warnings: Vec<&str> = stderr
                .lines()
                .filter(|line| line.contains("no effect"))
                .collect();
            assert_eq!(
                warnings,
                [format!("Warning: {named}: muster does not call a model")],
                "{args:?}"
            );
            assert!(!stdout_of(&output).contains("no effect"), "{args:?}");
            let written = std::fs::read_to_string(dir.path().join("team.yaml")).expect("file");
            assert!(written.contains("type: openai"), "{written}");
            assert!(!written.contains("some-model"), "{written}");
        }
    }
}

#[test]
fn a_run_without_those_flags_warns_of_nothing() {
    let dir = temp_dir();

    let output = muster(dir.path(), &["-o", "team.yaml"]);

    assert!(output.status.success(), "{}", stderr_of(&output));
    assert!(!stderr_of(&output).contains("no effect"));
}

/// The run hint of `stdout`, without its `paladin-cli` word.
fn hinted_arguments(stdout: &str) -> &str {
    stdout
        .lines()
        .find_map(|line| line.split_once("To run this battalion: paladin-cli "))
        .map(|(_, arguments)| arguments)
        .unwrap_or_else(|| panic!("no run hint:\n{stdout}"))
}

/// The run hint can be pasted into a POSIX shell: the shell reads the saved path as one word.
#[cfg(unix)]
#[test]
fn the_run_hint_quotes_a_path_for_the_shell() {
    for path in [
        "my team.yaml",
        "it's a team.yaml",
        "team;touch pasted.yaml",
        "$HOME-`id`.yaml",
        "plain-team_1.yaml",
    ] {
        let dir = temp_dir();
        let output = muster(dir.path(), &["-o", path]);
        assert!(output.status.success(), "{}", stderr_of(&output));
        let stdout = stdout_of(&output);
        let arguments = hinted_arguments(&stdout);

        // The words the shell makes of the arguments, one on each line.
        let words = Command::new("sh")
            .args(["-c", &format!("printf '%s\\n' {arguments}")])
            .current_dir(dir.path())
            .env_clear()
            .output()
            .expect("run sh");

        assert_eq!(
            stdout_of(&words),
            format!("battalion\nrun\n-c\n{path}\n-t\nformation\n"),
            "{arguments}"
        );
        assert!(!dir.path().join("pasted.yaml").exists(), "{arguments}");
        if path.starts_with("plain") {
            assert!(arguments.contains(&format!("-c {path} -t")), "{arguments}");
        }
    }
}

/// The one file in `dir`.
fn only_file_in(dir: &Path) -> String {
    let names: Vec<String> = std::fs::read_dir(dir)
        .expect("read dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .into_string()
                .expect("name")
        })
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    names[0].clone()
}

/// The default file name holds the time, so under `--quiet` the path is the result: it is all
/// that standard output holds.
#[test]
fn a_quiet_run_without_output_prints_the_path_it_wrote() {
    let dir = temp_dir();

    let output = muster(dir.path(), &["--quiet"]);

    assert!(output.status.success(), "{}", stderr_of(&output));
    let name = only_file_in(dir.path());
    assert!(name.starts_with("muster_"), "{name}");
    assert_eq!(stdout_of(&output), format!("{name}\n"));
}

/// The run that stops at `--execute` has written the file too.
#[test]
fn a_quiet_run_that_cannot_execute_still_prints_the_path() {
    let dir = temp_dir();

    let output = muster(dir.path(), &["--quiet", "--execute"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(&output));
    assert_eq!(
        stdout_of(&output),
        format!("{}\n", only_file_in(dir.path()))
    );
}

#[test]
fn a_quiet_run_with_output_prints_nothing() {
    let dir = temp_dir();

    let output = muster(dir.path(), &["--quiet", "-o", "team.yaml"]);

    assert!(output.status.success(), "{}", stderr_of(&output));
    assert_eq!(stdout_of(&output), "");
}
