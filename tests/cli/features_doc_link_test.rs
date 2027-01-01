//! Every documentation path `paladin-cli features` names is in the repository (A17, 70.1).

use std::path::Path;
use std::process::Command;

/// The id mdbook gives a heading: lower case, letters, digits, `_` and `-` kept, white space
/// turned into `-`, everything else dropped.
fn heading_id(heading: &str) -> String {
    heading
        .trim()
        .chars()
        .filter_map(|c| match c {
            c if c.is_alphanumeric() || c == '_' || c == '-' => Some(c.to_ascii_lowercase()),
            c if c.is_whitespace() => Some('-'),
            _ => None,
        })
        .collect()
}

#[test]
fn every_documentation_link_names_a_file_and_a_heading_that_exist() {
    let output = Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
        .args(["features", "--format", "json"])
        .env_clear()
        .env("NO_COLOR", "1")
        .output()
        .expect("run paladin-cli");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json = &stdout[stdout.find('[').expect("a JSON list")..];
    let features: Vec<serde_json::Value> = serde_json::Deserializer::from_str(json)
        .into_iter::<Vec<serde_json::Value>>()
        .next()
        .expect("a JSON list")
        .expect("valid JSON");

    let links: Vec<&str> = features
        .iter()
        .filter_map(|feature| feature["doc_link"].as_str())
        .collect();
    assert!(links.len() > 20, "{links:?}");

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut missing = Vec::new();
    for link in links {
        let (path, anchor) = match link.split_once('#') {
            Some((path, anchor)) => (path, Some(anchor)),
            None => (link, None),
        };
        let Ok(text) = std::fs::read_to_string(root.join(path)) else {
            missing.push(link);
            continue;
        };
        if let Some(anchor) = anchor {
            let found = text
                .lines()
                .filter(|line| line.starts_with('#'))
                .any(|line| heading_id(line.trim_start_matches('#')) == anchor);
            if !found {
                missing.push(link);
            }
        }
    }
    assert!(missing.is_empty(), "not in the repository: {missing:#?}");
}
