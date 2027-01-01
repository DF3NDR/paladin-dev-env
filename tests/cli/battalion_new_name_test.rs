//! `battalion new` refuses a name that would give a file that does not load (A11, 70.1).

use paladin::application::cli::config::load_battalion_config;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

const TYPES: [&str; 6] = [
    "formation",
    "phalanx",
    "campaign",
    "chain-of-command",
    "conclave",
    "maneuver",
];

fn battalion_new(dir: &Path, name: &str, battalion_type: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
        .args([
            "battalion",
            "new",
            "-n",
            name,
            "-t",
            battalion_type,
            "-o",
            "battalion.yaml",
        ])
        .current_dir(dir)
        .env_clear()
        .env("NO_COLOR", "1")
        .output()
        .expect("run paladin-cli")
}

/// DEL and the C1 controls stay as they are in the quoted name, and YAML may not hold them.
#[test]
fn a_name_with_del_or_a_c1_control_is_refused_and_nothing_is_written() {
    for name in ["a\u{7f}b", "a\u{80}b", "a\u{9b}b", "a\u{9f}b"] {
        for battalion_type in TYPES {
            let dir = TempDir::new().expect("temp dir");

            let output = battalion_new(dir.path(), name, battalion_type);

            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1), "{name:?}: {stderr}");
            assert!(stderr.contains("Invalid field value"), "{stderr}");
            assert!(stderr.contains("'name'"), "{stderr}");
            assert!(stderr.contains("DEL or a C1 control character"), "{stderr}");
            // The name itself is not echoed to the terminal.
            assert!(!stderr.contains(name), "{stderr}");
            assert!(
                !dir.path().join("battalion.yaml").exists(),
                "{name:?} {battalion_type}"
            );
        }
    }
}

/// The names next to the refused range, and the controls that are escaped, still load.
#[test]
fn other_names_give_a_file_that_loads() {
    for name in ["a~b", "a\u{a0}b", "a\tb", "a\nb", "a\"b\\c", "Ünïcode 名"] {
        let dir = TempDir::new().expect("temp dir");

        let output = battalion_new(dir.path(), name, "formation");

        assert!(
            output.status.success(),
            "{name:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        load_battalion_config(&dir.path().join("battalion.yaml"))
            .unwrap_or_else(|error| panic!("{name:?}: {error}"));
    }
}
