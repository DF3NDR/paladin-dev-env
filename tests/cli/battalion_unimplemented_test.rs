//! What `battalion run` says about the two types it does not run (A13, 70.1).

use paladin::application::cli::config::battalion_config::BattalionYamlConfig;
use paladin::application::cli::config::loader::load_battalion_config;
use std::process::Command;
use tempfile::TempDir;

#[test]
fn a_type_that_is_not_run_says_what_can_be_done() {
    for (battalion_type, name, service) in [
        ("campaign", "Campaign", "CampaignExecutionService"),
        (
            "chain-of-command",
            "Chain of Command",
            "ChainOfCommandExecutionService",
        ),
    ] {
        let dir = TempDir::new().expect("temp dir");
        let run = |args: &[&str]| {
            Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
                .args(args)
                .current_dir(dir.path())
                .env_clear()
                .env("NO_COLOR", "1")
                .output()
                .expect("run paladin-cli")
        };
        let created = run(&[
            "battalion",
            "new",
            "-n",
            "review",
            "-t",
            battalion_type,
            "-o",
            "battalion.yaml",
        ]);
        assert!(created.status.success());
        let config = load_battalion_config(&dir.path().join("battalion.yaml")).expect("loads");
        assert!(matches!(
            config,
            BattalionYamlConfig::Campaign(_) | BattalionYamlConfig::ChainOfCommand(_)
        ));

        let output = run(&[
            "battalion",
            "run",
            "-c",
            "battalion.yaml",
            "-t",
            battalion_type,
        ]);

        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{stderr}");
        for text in [
            &format!("{name} execution not yet implemented in CLI"),
            "formation, phalanx, conclave and maneuver",
            service,
        ] {
            assert!(stderr.contains(text), "{text:?} is not in:\n{stderr}");
        }
        assert!(!stderr.contains("Task"), "{stderr}");
    }
}
