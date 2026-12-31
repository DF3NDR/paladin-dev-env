//! `paladin-cli` loads `./.env` at start (HYG-12, D-06 to D-09).
//!
//! Each test runs the real binary in a temporary directory with a cleared environment. The
//! variables go to the child process only: this process's environment is never written (HYG-07).
//! `HTTPS_PROXY` points at a closed loopback port, so a provider request for a configured key
//! fails at once and no request leaves the host.

use super::setup_check_test::normalise;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

/// Stands for a credential. Deliberately not shaped like a real key.
const MARKER: &str = "test-key-not-a-secret-70-1-03";

/// Stands for the text of a line the parser rejects, which may be a credential.
const SECRET_LINE: &str = "test-key-not-a-secret-70-1-03-bad-line";

/// What follows the line number in the warning for a malformed file.
const COULD_NOT_BE_READ: &str =
    "could not be read; that line and the lines after it were not loaded";

/// The warning for a file that could not be read at all.
const NOTHING_LOADED: &str = "The file could not be read; nothing was loaded from it";

/// The row text of a provider whose variable is unset or empty.
const OPENAI_NOT_CONFIGURED: &str = "OPENAI_API_KEY not configured";

/// The library a hostile file asks the dynamic loader to load. The path does not exist, so no
/// code is loaded even where the variable is set, and it must never be printed.
const LOADER_PATH: &str = "/nonexistent/marker.so";

/// Variables `rustc --version` needs to run under rustup. Their values are never printed.
const PASS_THROUGH: [&str; 4] = ["PATH", "HOME", "RUSTUP_HOME", "CARGO_HOME"];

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

fn write_env(dir: &Path, content: &str) {
    std::fs::write(dir.join(".env"), content).expect("write .env");
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_marker_in_neither_stream(output: &Output) {
    assert_in_neither_stream(output, MARKER);
}

fn assert_in_neither_stream(output: &Output, secret: &str) {
    for (stream, text) in [("stdout", stdout_of(output)), ("stderr", stderr_of(output))] {
        assert!(!text.contains(secret), "value on {stream}:\n{text}");
    }
}

/// A file with one good key, a rejected third line and a second key after it.
fn malformed_third_line() -> String {
    format!("# keys\nOPENAI_API_KEY={MARKER}\nBROKEN {SECRET_LINE}\nDEEPSEEK_API_KEY={MARKER}\n")
}

/// The warning for a file refused because it names the loader variable `name`.
fn refusal_of(name: &str) -> String {
    format!(
        "The file names {name}, a variable that can load code into other programs; \
         nothing was loaded from it"
    )
}

/// stderr is one line: the warning about `.env`, which carries `text`.
fn assert_one_warning_line(output: &Output, text: &str) {
    let stderr = stderr_of(output);
    assert_eq!(stderr.lines().count(), 1, "stderr:\n{stderr}");
    assert!(stderr.starts_with("Warning: .env: "), "stderr:\n{stderr}");
    assert!(stderr.contains(text), "stderr:\n{stderr}");
}

/// D-06: a key that exists only in `./.env` is used.
#[test]
fn a_key_that_is_only_in_the_env_file_reaches_setup_check() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("OPENAI_API_KEY={MARKER}\n"));

    let output = run_cli(dir.path(), &["setup-check"], &[]);
    let stdout = stdout_of(&output);

    assert!(!stdout.contains(OPENAI_NOT_CONFIGURED), "{stdout}");
    assert_marker_in_neither_stream(&output);
}

/// D-07: an exported variable wins over the file, even when its value is empty.
#[test]
fn an_exported_empty_value_wins_over_the_env_file() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("OPENAI_API_KEY={MARKER}\n"));

    let output = run_cli(dir.path(), &["setup-check"], &[("OPENAI_API_KEY", "")]);
    let stdout = stdout_of(&output);

    assert!(stdout.contains(OPENAI_NOT_CONFIGURED), "{stdout}");
    assert_marker_in_neither_stream(&output);
}

/// D-08: only the working directory's `.env` is read, never a parent's.
#[test]
fn an_env_file_in_a_parent_directory_is_ignored() {
    let parent = temp_dir();
    write_env(parent.path(), &format!("OPENAI_API_KEY={MARKER}\n"));
    let child = parent.path().join("child");
    std::fs::create_dir(&child).expect("create child dir");

    let output = run_cli(&child, &["setup-check"], &[]);
    let stdout = stdout_of(&output);

    assert!(stdout.contains(OPENAI_NOT_CONFIGURED), "{stdout}");
    assert_marker_in_neither_stream(&output);
}

/// `--version` exits during argument parsing, so it never touches the file.
#[test]
fn version_does_not_touch_a_malformed_env_file() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("BROKEN {MARKER}\n"));

    let output = run_cli(dir.path(), &["--version"], &[]);

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout_of(&output).starts_with("paladin-cli "),
        "{}",
        stdout_of(&output)
    );
    assert_eq!(stderr_of(&output), "");
}

/// D-09: `setup-check` says the file was loaded and that the key came from it.
#[test]
fn setup_check_says_a_key_came_from_the_env_file() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("OPENAI_API_KEY={MARKER}\n"));

    let output = run_cli(dir.path(), &["setup-check"], &[]);
    let stdout = stdout_of(&output);

    assert!(stdout.contains(".env file (loaded)\n"), "{stdout}");
    assert!(stdout.contains("OpenAI (key from .env)\n"), "{stdout}");
    assert_marker_in_neither_stream(&output);
}

/// D-09: an exported key is reported as coming from the environment.
#[test]
fn setup_check_says_a_key_came_from_the_environment() {
    let dir = temp_dir();

    let output = run_cli(dir.path(), &["setup-check"], &[("OPENAI_API_KEY", MARKER)]);
    let stdout = stdout_of(&output);

    assert!(
        stdout.contains("OpenAI (key from environment)\n"),
        "{stdout}"
    );
    assert_marker_in_neither_stream(&output);
}

/// D-07 and D-09: with both set, the exported value is the one in use, and the row says so.
#[test]
fn an_exported_key_is_the_origin_when_the_file_also_sets_it() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("OPENAI_API_KEY={SECRET_LINE}\n"));

    let output = run_cli(dir.path(), &["setup-check"], &[("OPENAI_API_KEY", MARKER)]);
    let stdout = stdout_of(&output);

    assert!(
        stdout.contains("OpenAI (key from environment)\n"),
        "{stdout}"
    );
    assert_marker_in_neither_stream(&output);
    assert_in_neither_stream(&output, SECRET_LINE);
}

/// D-09: loading a readable file prints nothing.
#[test]
fn a_loaded_env_file_adds_no_output_to_another_command() {
    let empty = temp_dir();
    let dir = temp_dir();
    write_env(dir.path(), &format!("OPENAI_API_KEY={MARKER}\n"));

    let without = run_cli(empty.path(), &["features"], &[]);
    let with = run_cli(dir.path(), &["features"], &[]);

    assert_eq!(with.status.code(), Some(0));
    assert_eq!(stdout_of(&with), stdout_of(&without));
    assert_eq!(stderr_of(&with), "");
}

/// D-09: the row of a malformed file is a warning that names the line, and never its text.
#[test]
fn setup_check_names_the_line_of_a_malformed_env_file() {
    let dir = temp_dir();
    write_env(dir.path(), &malformed_third_line());

    let output = run_cli(dir.path(), &["setup-check"], &[]);
    let stdout = stdout_of(&output);

    assert!(stdout.contains("⚠ .env file (partly loaded)\n"), "{stdout}");
    assert!(
        stdout.contains(&format!("Line 3 {COULD_NOT_BE_READ}")),
        "{stdout}"
    );
    // The key above the line is used; the one below it was not loaded.
    assert!(stdout.contains("OpenAI (key from .env)\n"), "{stdout}");
    assert!(
        stdout.contains("DEEPSEEK_API_KEY not configured"),
        "{stdout}"
    );
    // The closed proxy makes the one configured provider fail: 1, not a crash.
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(
        !stderr_of(&output).contains("Warning: .env"),
        "the row carries the warning:\n{}",
        stderr_of(&output)
    );
    assert_marker_in_neither_stream(&output);
    assert_in_neither_stream(&output, SECRET_LINE);
}

/// FA-70.1-03-b: every other command warns once on stderr and carries on.
#[test]
fn another_command_warns_once_on_stderr_about_a_malformed_env_file() {
    let empty = temp_dir();
    let dir = temp_dir();
    write_env(dir.path(), &malformed_third_line());

    let without = run_cli(empty.path(), &["features"], &[]);
    let with = run_cli(dir.path(), &["features"], &[]);

    assert_eq!(with.status.code(), Some(0));
    assert_eq!(stdout_of(&with), stdout_of(&without));
    assert_one_warning_line(&with, &format!("Line 3 {COULD_NOT_BE_READ}"));
    assert_marker_in_neither_stream(&with);
    assert_in_neither_stream(&with, SECRET_LINE);
}

/// The reported number counts every line of a quoted value that spans several.
#[test]
fn a_multi_line_value_before_the_bad_line_keeps_the_number_right() {
    let dir = temp_dir();
    write_env(
        dir.path(),
        &format!("QUOTED=\"one\ntwo\nthree\"\nBROKEN {SECRET_LINE}\n"),
    );

    let output = run_cli(dir.path(), &["features"], &[]);

    assert_one_warning_line(&output, &format!("Line 4 {COULD_NOT_BE_READ}"));
    assert_in_neither_stream(&output, SECRET_LINE);
}

/// A file that is not UTF-8 loads nothing, and the command still runs.
#[test]
fn an_env_file_that_is_not_utf_8_is_reported_and_loads_nothing() {
    let dir = temp_dir();
    let mut content = format!("OPENAI_API_KEY={MARKER}\n").into_bytes();
    content.extend_from_slice(b"\xff\xfe\n");
    std::fs::write(dir.path().join(".env"), content).expect("write .env");

    let check = run_cli(dir.path(), &["setup-check"], &[]);
    let stdout = stdout_of(&check);
    let features = run_cli(dir.path(), &["features"], &[]);

    assert!(stdout.contains("⚠ .env file (not loaded)\n"), "{stdout}");
    assert!(stdout.contains(NOTHING_LOADED), "{stdout}");
    assert!(stdout.contains(OPENAI_NOT_CONFIGURED), "{stdout}");
    assert_eq!(check.status.code(), Some(2), "{stdout}");
    assert_eq!(features.status.code(), Some(0));
    assert_one_warning_line(&features, NOTHING_LOADED);
    assert_marker_in_neither_stream(&check);
    assert_marker_in_neither_stream(&features);
}

/// Setting a variable to a value with a NUL byte panics with the value in the message, so such
/// a file must never reach the environment.
#[test]
fn an_env_file_with_a_nul_byte_neither_crashes_nor_prints_the_value() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("OPENAI_API_KEY={MARKER}\0\n"));

    let output = run_cli(dir.path(), &["features"], &[]);

    assert_marker_in_neither_stream(&output);
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert_one_warning_line(&output, NOTHING_LOADED);
}

/// The owner's ruling of 2026-12-31: a file that names a loader variable is refused as a whole.
/// The warning names the variable and never its value, and the key beside it is not used.
#[test]
fn loader_variable_in_env_file() {
    let dir = temp_dir();
    write_env(
        dir.path(),
        &format!("OPENAI_API_KEY={MARKER}\nLD_AUDIT={LOADER_PATH}\n"),
    );

    let check = run_cli(dir.path(), &["setup-check"], &[]);
    let stdout = stdout_of(&check);
    let features = run_cli(dir.path(), &["features"], &[]);
    let quiet = run_cli(dir.path(), &["features", "--quiet"], &[]);

    assert!(stdout.contains("⚠ .env file (not loaded)\n"), "{stdout}");
    assert!(stdout.contains(&refusal_of("LD_AUDIT")), "{stdout}");
    assert!(stdout.contains(OPENAI_NOT_CONFIGURED), "{stdout}");
    // A warning and no failure.
    assert_eq!(check.status.code(), Some(2), "{stdout}");
    assert!(
        !stderr_of(&check).contains("Warning: .env"),
        "the row carries the warning:\n{}",
        stderr_of(&check)
    );
    for output in [&features, &quiet] {
        assert_eq!(output.status.code(), Some(0));
        assert_one_warning_line(output, &refusal_of("LD_AUDIT"));
    }
    for output in [&check, &features, &quiet] {
        assert_marker_in_neither_stream(output);
        assert_in_neither_stream(output, LOADER_PATH);
    }
}

/// The case the refusal exists for: `setup-check` starts `rustc`, which inherits the
/// environment. With `LD_DEBUG_OUTPUT` set there, the glibc loader of that child writes a file,
/// so an empty directory shows that no loader variable reached it.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[test]
fn a_loader_variable_in_the_env_file_reaches_no_child_process() {
    let dir = temp_dir();
    let traces = temp_dir();
    write_env(
        dir.path(),
        &format!(
            "LD_DEBUG=files\nLD_DEBUG_OUTPUT={}\n",
            traces.path().join("loader").display()
        ),
    );

    let output = run_cli(dir.path(), &["setup-check"], &[]);

    let written = std::fs::read_dir(traces.path())
        .expect("read the trace directory")
        .count();
    assert_eq!(written, 0, "{}", stdout_of(&output));
    assert!(
        stdout_of(&output).contains(&refusal_of("LD_DEBUG")),
        "{}",
        stdout_of(&output)
    );
}

/// Only a name that starts with `LD_` or `DYLD_` is refused, and only on a line that is read.
#[test]
fn a_name_that_only_resembles_a_loader_variable_is_loaded() {
    let dir = temp_dir();
    write_env(
        dir.path(),
        &format!("# LD_PRELOAD={LOADER_PATH}\nLDAP_URL=ldap://example\nOPENAI_API_KEY={MARKER}\n"),
    );

    let output = run_cli(dir.path(), &["setup-check"], &[]);
    let stdout = stdout_of(&output);

    assert!(stdout.contains(".env file (loaded)\n"), "{stdout}");
    assert!(stdout.contains("OpenAI (key from .env)\n"), "{stdout}");
    assert_marker_in_neither_stream(&output);
    assert_in_neither_stream(&output, LOADER_PATH);
}

/// Stands for an exported secret that the file has no business reading.
const CANARY: &str = "test-key-not-a-secret-70-1-cr-01-canary";

/// Listens on a loopback port and keeps the first line of every request it gets, answering 200.
fn request_log() -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let address = format!("http://{}", listener.local_addr().expect("local address"));
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() {
                seen.lock().expect("request log").push(line);
            }
            let _ = reader
                .get_mut()
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        }
    });
    (address, requests)
}

/// The owner's ruling on CR-01: a file that expands a variable is refused as a whole, so it
/// cannot copy an exported secret into a URL that `paladin-cli` then requests.
#[test]
fn an_env_file_that_expands_a_variable_sends_and_prints_no_secret() {
    let dir = temp_dir();
    let (address, requests) = request_log();
    write_env(
        dir.path(),
        &format!("OPENAI_API_KEY={MARKER}\nQDRANT_URL={address}/${{PALADIN_TEST_CANARY}}\n"),
    );
    let secret = [("PALADIN_TEST_CANARY", CANARY)];
    let refusal = "Line 2 sets QDRANT_URL with a `$`";

    let check = run_cli(dir.path(), &["setup-check"], &secret);
    let stdout = stdout_of(&check);
    let features = run_cli(dir.path(), &["features"], &secret);
    let quiet = run_cli(dir.path(), &["features", "--quiet"], &secret);

    let requests = requests.lock().expect("request log").clone();
    assert!(requests.is_empty(), "requests sent: {requests:?}");
    assert!(stdout.contains("⚠ .env file (not loaded)\n"), "{stdout}");
    assert!(stdout.contains(refusal), "{stdout}");
    assert!(stdout.contains(OPENAI_NOT_CONFIGURED), "{stdout}");
    assert!(stdout.contains("QDRANT_URL not configured"), "{stdout}");
    // A warning and no failure.
    assert_eq!(check.status.code(), Some(2), "{stdout}");
    for output in [&features, &quiet] {
        assert_eq!(output.status.code(), Some(0));
        assert_one_warning_line(output, refusal);
    }
    for output in [&check, &features, &quiet] {
        assert_marker_in_neither_stream(output);
        assert_in_neither_stream(output, CANARY);
    }
}

/// A `$` in single quotes or behind a backslash is text, and such a file loads.
#[test]
fn an_env_file_with_a_literal_dollar_is_loaded() {
    let dir = temp_dir();
    write_env(
        dir.path(),
        &format!("# costs $5\nOPENAI_API_KEY='{MARKER}$HOME'\nOTHER=\\$HOME # $HOME\n"),
    );

    let output = run_cli(dir.path(), &["setup-check"], &[]);
    let stdout = stdout_of(&output);

    assert!(stdout.contains(".env file (loaded)\n"), "{stdout}");
    assert!(stdout.contains("OpenAI (key from .env)\n"), "{stdout}");
    assert_marker_in_neither_stream(&output);
}

#[test]
fn setup_check_output_with_a_loaded_env_file() {
    let dir = temp_dir();
    write_env(dir.path(), &format!("OPENAI_API_KEY={MARKER}\n"));

    let output = run_cli(dir.path(), &["setup-check"], &[]);

    insta::assert_snapshot!(
        "setup_check_env_file_loaded",
        normalise(&stdout_of(&output))
    );
}

#[test]
fn setup_check_output_with_a_malformed_env_file() {
    let dir = temp_dir();
    write_env(dir.path(), &malformed_third_line());

    let output = run_cli(dir.path(), &["setup-check"], &[]);

    insta::assert_snapshot!(
        "setup_check_env_file_malformed",
        normalise(&stdout_of(&output))
    );
}
