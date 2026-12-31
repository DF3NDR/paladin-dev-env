//! `paladin-cli setup-check` output as a first-time user sees it (DOCS-12, D-12, D-13, D-15).
//!
//! Each test runs the real binary in an empty temporary directory with a cleared environment. The
//! variables go to the child process only: this process's environment is never written (HYG-07).
//! No test sets a provider key or a service URL that can be reached, so no request leaves the host.

use std::process::{Command, Output};
use tempfile::TempDir;

/// Stands for a credential. Deliberately not shaped like a real key.
const MARKER: &str = "test-key-not-a-secret-dogf-70-02";

/// The section headings in the order the command prints them (D-12).
const HEADINGS: [&str; 4] = ["System:", "Environment:", "LLM Provider:", "Service:"];

/// What each provider and service row says when its variable is not set (D-13).
const NOT_CONFIGURED: [&str; 5] = [
    "OPENAI_API_KEY not configured",
    "ANTHROPIC_API_KEY not configured",
    "DEEPSEEK_API_KEY not configured",
    "REDIS_URL not configured",
    "QDRANT_URL not configured",
];

/// The documentation page whose output sample is the keyless snapshot (D-15).
const DOCS_PAGE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/docs/src/appendix/cli-setup-check.md"
);

/// Variables `rustc --version` needs to run under rustup. Their values are never printed.
const PASS_THROUGH: [&str; 4] = ["PATH", "HOME", "RUSTUP_HOME", "CARGO_HOME"];

/// Runs `paladin-cli setup-check` in `dir` with `NO_COLOR`, the toolchain variables and
/// `extra_env`, and nothing else.
fn run_setup_check(dir: &TempDir, args: &[&str], extra_env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_paladin-cli"));
    command
        .arg("setup-check")
        .args(args)
        .current_dir(dir.path())
        .env_clear()
        .env("NO_COLOR", "1");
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

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Replaces the two values that differ between machines and releases: the CLI version and the
/// `rustc --version` text. Everything else, trailing spaces included, is kept.
pub(super) fn normalise(stdout: &str) -> String {
    const VERSION: &str = "Paladin CLI v";
    const TOOLCHAIN: &str = "Rust Toolchain (";

    stdout
        .split('\n')
        .map(|line| {
            if let Some(at) = line.find(VERSION) {
                let start = at + VERSION.len();
                let rest = &line[start..];
                let end = rest.find(' ').unwrap_or(rest.len());
                format!("{}[VERSION]{}", &line[..start], &rest[end..])
            } else if let (Some(at), Some(close)) = (line.find(TOOLCHAIN), line.rfind(')')) {
                let start = at + TOOLCHAIN.len();
                format!("{}[RUSTC VERSION]{}", &line[..start], &line[close..])
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Each heading appears exactly once, in the fixed order, and a row follows it.
fn assert_sections_in_order(stdout: &str) {
    let lines: Vec<&str> = stdout.lines().collect();
    let positions: Vec<usize> = HEADINGS
        .iter()
        .map(|heading| {
            let found: Vec<usize> = (0..lines.len()).filter(|&i| lines[i] == *heading).collect();
            assert_eq!(found.len(), 1, "heading {heading:?} in:\n{stdout}");
            found[0]
        })
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "section order is not {HEADINGS:?}:\n{stdout}"
    );
    for (heading, &at) in HEADINGS.iter().zip(&positions) {
        let next = lines.get(at + 1).copied().unwrap_or_default();
        assert!(
            next.starts_with("  "),
            "no row under {heading:?}:\n{stdout}"
        );
    }
}

fn assert_not_configured_rows(stdout: &str) {
    for text in NOT_CONFIGURED {
        assert_eq!(stdout.matches(text).count(), 1, "{text:?} in:\n{stdout}");
    }
}

/// The page holds `sample` as one whole `text` block, so it matches line for line.
fn assert_docs_contain_sample(sample: &str) {
    let page = std::fs::read_to_string(DOCS_PAGE).expect("read cli-setup-check.md");
    let block = format!("```text\n{}\n```", sample.trim_end());
    assert!(
        page.contains(&block),
        "docs/src/appendix/cli-setup-check.md does not show the current keyless output:\n{block}"
    );
}

#[test]
fn keyless_run_prints_ordered_sections_and_the_docs_show_them() {
    let output = run_setup_check(&temp_dir(), &[], &[]);
    let stdout = stdout_of(&output);

    assert_eq!(output.status.code(), Some(2), "{stdout}");
    assert_sections_in_order(&stdout);
    assert_not_configured_rows(&stdout);
    let sample = normalise(&stdout);
    insta::assert_snapshot!("setup_check_keyless", sample);
    assert_docs_contain_sample(&sample);
}

#[test]
fn keyless_verbose_run_prints_the_same_rows_and_a_skip_count() {
    let output = run_setup_check(&temp_dir(), &["--verbose"], &[]);
    let stdout = stdout_of(&output);

    assert_eq!(output.status.code(), Some(2), "{stdout}");
    assert_sections_in_order(&stdout);
    assert_not_configured_rows(&stdout);
    assert!(stdout.contains("\n  Skipped: 5\n"), "{stdout}");
    insta::assert_snapshot!("setup_check_keyless_verbose", normalise(&stdout));
}

#[test]
fn five_runs_in_the_same_environment_print_the_same_stdout() {
    let dir = temp_dir();
    let first = stdout_of(&run_setup_check(&dir, &[], &[]));
    for run in 2..=5 {
        let next = stdout_of(&run_setup_check(&dir, &[], &[]));
        assert_eq!(first, next, "run {run} differs from run 1");
    }
}

#[test]
fn an_empty_env_file_and_no_keys_exits_zero() {
    let dir = temp_dir();
    std::fs::write(dir.path().join(".env"), "").expect("write .env");

    let output = run_setup_check(&dir, &[], &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout_of(&output));
}

#[test]
fn a_failing_service_exits_one_without_printing_its_value() {
    let url = format!("valkey://:{MARKER}@host");

    let output = run_setup_check(&temp_dir(), &[], &[("REDIS_URL", &url)]);

    for (stream, bytes) in [("stdout", &output.stdout), ("stderr", &output.stderr)] {
        let text = String::from_utf8_lossy(bytes);
        assert!(!text.contains(MARKER), "value on {stream}:\n{text}");
    }
    assert_eq!(output.status.code(), Some(1), "{}", stdout_of(&output));
}

#[test]
fn printed_lines_have_no_trailing_space_and_name_paladin_cli() {
    let stdout = stdout_of(&run_setup_check(&temp_dir(), &[], &[]));

    for line in stdout.lines() {
        assert!(!line.ends_with(' '), "trailing space in {line:?}");
    }
    for bare in ["'paladin onboarding'", "'paladin setup-check'"] {
        assert!(!stdout.contains(bare), "{bare} in:\n{stdout}");
    }
    assert!(stdout.contains("'paladin-cli onboarding'"), "{stdout}");
    assert!(stdout.contains("'paladin-cli setup-check'"), "{stdout}");
}

#[test]
fn the_docs_sample_is_the_keyless_output() {
    let stdout = stdout_of(&run_setup_check(&temp_dir(), &[], &[]));

    assert_docs_contain_sample(&normalise(&stdout));
}
