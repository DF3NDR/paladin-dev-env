//! Errors are coloured only for a terminal that wants colour (A14, 70.1).

use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

/// The escape character that starts every ANSI colour code.
const ESCAPE: char = '\u{1b}';

/// A run that fails: the configuration file is not there.
const FAILING: [&str; 6] = ["agent", "run", "-c", "missing.yaml", "-i", "hello"];

fn assert_plain_error(output: &Output) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.contains("Error: "), "{stderr:?}");
    assert!(!stderr.contains(ESCAPE), "{stderr:?}");
}

#[test]
fn an_error_on_a_standard_error_that_is_no_terminal_holds_no_colour_codes() {
    let dir = TempDir::new().expect("temp dir");
    for no_color in [None, Some("1")] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_paladin-cli"));
        command.args(FAILING).current_dir(dir.path()).env_clear();
        if let Some(value) = no_color {
            command.env("NO_COLOR", value);
        }

        assert_plain_error(&command.output().expect("run paladin-cli"));
    }
}

/// What a terminal receives from the failing run, with `NO_COLOR` set or not. util-linux
/// `script` gives the command a terminal, so this is covered on Linux alone.
#[cfg(target_os = "linux")]
fn on_a_terminal(no_color: Option<&str>) -> String {
    let dir = TempDir::new().expect("temp dir");
    let mut command = Command::new("script");
    command
        .args(["-q", "-e", "-c"])
        .arg("exec \"$PALADIN_CLI\" agent run -c missing.yaml -i hello")
        .arg("/dev/null")
        .current_dir(dir.path())
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("SHELL", "/bin/sh")
        .env("PALADIN_CLI", env!("CARGO_BIN_EXE_paladin-cli"))
        .stdin(Stdio::null());
    if let Some(value) = no_color {
        command.env("NO_COLOR", value);
    }
    let output = command.output().expect("run script");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[cfg(target_os = "linux")]
#[test]
fn an_error_on_a_terminal_is_coloured_unless_no_color_is_set() {
    let coloured = on_a_terminal(None);
    assert!(
        coloured.contains("\u{1b}[31mError:\u{1b}[0m"),
        "{coloured:?}"
    );

    let plain = on_a_terminal(Some("1"));
    assert!(plain.contains("Error: "), "{plain:?}");
    assert!(!plain.contains(ESCAPE), "{plain:?}");
}
