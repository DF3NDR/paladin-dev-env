//! The type lists of `battalion new --help` and `battalion run --help` (A12, 70.1).

use std::process::Command;

/// The help text of `paladin-cli battalion <subcommand>`.
fn help_of(subcommand: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
        .args(["battalion", subcommand, "--help"])
        .env_clear()
        .env("NO_COLOR", "1")
        .output()
        .expect("run paladin-cli");
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn battalion_new_help_names_all_six_types_and_those_run_executes() {
    let help = help_of("new");

    assert!(
        help.contains("formation, phalanx, campaign, chain-of-command, conclave or maneuver"),
        "{help}"
    );
    assert!(
        help.contains("`battalion run` executes formation, phalanx, conclave and maneuver"),
        "{help}"
    );
}

#[test]
fn battalion_run_help_names_the_types_it_executes() {
    let help = help_of("run");

    assert!(
        help.contains("formation, phalanx, conclave or maneuver"),
        "{help}"
    );
    assert!(
        help.contains("campaign and chain-of-command are not run"),
        "{help}"
    );
}
