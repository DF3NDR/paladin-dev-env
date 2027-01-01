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
