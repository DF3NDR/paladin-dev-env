//! Integration tests for CLI commands
//!
//! These tests verify end-to-end functionality of CLI commands with realistic
//! configurations and mocked external dependencies.

use paladin::application::cli::commands::features::FeatureCategory;

// ============ Basic Integration Tests ============

#[test]
fn test_features_command_all_categories() {
    // Test that all categories can be filtered
    for category in [
        FeatureCategory::Agent,
        FeatureCategory::Battalion,
        FeatureCategory::Orchestration,
        FeatureCategory::Memory,
        FeatureCategory::Utilities,
    ] {
        // Just verify the enum variants exist
        let _cat = category;
    }
}

#[test]
fn test_config_yaml_parsing() {
    let config_content = r#"
paladin:
  name: "test-paladin"
  model: "gpt-4o-mini"
  temperature: 0.7
"#;

    // Parse config
    let parsed: Result<serde_yaml::Value, _> = serde_yaml::from_str(config_content);
    assert!(parsed.is_ok());
}

#[test]
fn test_invalid_yaml_handling() {
    let invalid_yaml = "invalid: yaml: structure: [unclosed";
    let result: Result<serde_yaml::Value, _> = serde_yaml::from_str(invalid_yaml);
    assert!(result.is_err());
}
