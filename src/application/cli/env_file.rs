//! Loading of the `.env` file that `paladin-cli` reads at start.
//!
//! The process environment stays the one place the commands read settings from. The file only
//! fills variables that are not set yet, once, before the runtime starts. [`load`] reads the path
//! it is given and searches nowhere else.
//!
//! Nothing here prints. [`EnvFileReport`] carries variable names and a line number, never a value
//! or the text of a line, so it is safe to show.
//!
//! # Trust
//!
//! A `.env` in a directory that someone else wrote is their input to a process that holds your
//! credentials. It can set every variable that you have not set, including where a request that
//! carries your key is sent.
//!
//! Ruling of the owner, 2026-12-31: a file that names a variable starting with `LD_` or `DYLD_`
//! is refused as a whole, and nothing is loaded from it. These variables steer the dynamic
//! loader, which can load code into the programs that `paladin-cli` starts, and they have no use
//! in this file.
//!
//! What remains, so read the file before you run a command beside it:
//!
//! - A provider base URL such as `OPENAI_BASE_URL`, or a proxy such as `HTTPS_PROXY`, still
//!   applies and can send your exported key to a host the file chose.
//! - Other variables that change which code a started program runs, such as `RUSTUP_TOOLCHAIN`,
//!   `NODE_OPTIONS` or `PYTHONPATH`, are not refused.
//! - Lines after the first one that cannot be parsed are not read. A loader variable there is
//!   not loaded, and does not refuse the lines before it.

use crate::config::env_utils::{EnvLookup, process_env};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

/// What [`load`] did with a `.env` file.
///
/// The report holds variable names and a line number only. It never holds a value or the text of
/// a line, because either can be a secret.
///
/// # Examples
///
/// ```rust
/// use paladin::application::cli::env_file::EnvFileReport;
///
/// let report = EnvFileReport::default();
/// assert!(!report.found);
/// assert_eq!(report.bad_line, None);
/// assert!(!report.unreadable);
/// assert_eq!(report.refused, None);
/// assert!(report.supplied.is_empty());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnvFileReport {
    /// Whether something exists at the path.
    pub found: bool,
    /// The 1-based number of the first line that could not be parsed. That line and the lines
    /// after it were not loaded.
    pub bad_line: Option<usize>,
    /// Whether the path exists but holds no loadable text: it cannot be read, it is not UTF-8,
    /// or it holds a NUL byte. Nothing was loaded from it.
    pub unreadable: bool,
    /// The names of the variables the file set: those in the file that were not already set.
    pub supplied: BTreeSet<String>,
    /// The first variable in the file that starts with `LD_` or `DYLD_`, whether or not it is
    /// already set. The file is then refused: nothing was loaded from it and `supplied` is
    /// empty. See the [module's trust rules](self#trust).
    pub refused: Option<String>,
}

impl EnvFileReport {
    /// What to tell the operator about the file, or `None` when it loaded cleanly or does not
    /// exist.
    ///
    /// The text names no file, so each caller adds the file name. It holds a line number or a
    /// variable name, and never the text of a line or a value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use paladin::application::cli::env_file::EnvFileReport;
    ///
    /// let report = EnvFileReport {
    ///     found: true,
    ///     bad_line: Some(3),
    ///     ..EnvFileReport::default()
    /// };
    /// assert!(report.warning().is_some_and(|text| text.starts_with("Line 3 ")));
    ///
    /// let report = EnvFileReport {
    ///     found: true,
    ///     refused: Some("LD_PRELOAD".to_string()),
    ///     ..EnvFileReport::default()
    /// };
    /// assert!(report.warning().is_some_and(|text| text.contains("LD_PRELOAD")));
    ///
    /// assert_eq!(EnvFileReport::default().warning(), None);
    /// ```
    pub fn warning(&self) -> Option<String> {
        if self.unreadable {
            return Some("The file could not be read; nothing was loaded from it".to_string());
        }
        if let Some(name) = &self.refused {
            return Some(format!(
                "The file names {name}, a variable that can load code into other programs; \
                 nothing was loaded from it"
            ));
        }
        self.bad_line.map(|line| {
            format!(
                "Line {line} could not be read; that line and the lines after it were not loaded"
            )
        })
    }

    /// The report of a file that exists and from which nothing can be loaded.
    fn not_loadable() -> Self {
        Self {
            found: true,
            unreadable: true,
            ..Self::default()
        }
    }
}

/// Loads `path` into the process environment and reports what happened.
///
/// A variable that is already set keeps its value, even when that value is empty. Where the file
/// names a variable twice, the first occurrence wins. Loading stops at the first line that cannot
/// be parsed, and the lines before it stay loaded. A path that does not exist is not an error.
/// A file that cannot be read, is not UTF-8 or holds a NUL byte loads nothing, and so does one
/// that names a variable starting with `LD_` or `DYLD_` (see the
/// [module's trust rules](self#trust)).
///
/// Only `path` is read: no parent directory is searched.
///
/// Writing process variables while other threads run is unsound, so call this before any thread
/// exists.
///
/// # Examples
///
/// ```rust
/// use paladin::application::cli::env_file::{EnvFileReport, load};
/// use std::path::Path;
///
/// let report = load(Path::new("no-such-directory/.env"));
/// assert_eq!(report, EnvFileReport::default());
/// ```
pub fn load(path: &Path) -> EnvFileReport {
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => return EnvFileReport::default(),
        Err(_) => return EnvFileReport::not_loadable(),
    };

    // Setting a value that holds a NUL byte panics, and the panic message prints the value.
    // Such a file is not text, so none of it is loaded.
    if content.contains('\0') {
        return EnvFileReport::not_loadable();
    }

    // Scan first: once the file is loaded, its names can no longer be told from exported ones.
    let report = scan(&content, &process_env);
    if report.refused.is_some() {
        return report;
    }
    // This applies the same prefix the scan accepted, from the same bytes: a second read of the
    // path could hold something else. The error is dropped on purpose: its text holds the
    // failing line, and the report already names that line by number.
    let _ = dotenvy::from_read(content.as_bytes());
    report
}

/// Reports what loading `content` would do when `env` is the environment, without setting
/// anything.
fn scan(content: &str, env: EnvLookup<'_>) -> EnvFileReport {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut report = EnvFileReport {
        found: true,
        ..EnvFileReport::default()
    };

    let taken = Cell::new(0);
    let reader = LineByLine {
        rest: content.as_bytes(),
        taken: &taken,
    };
    // The number of lines the last good assignment ended on.
    let mut good = 0;
    for item in dotenvy::from_read_iter(reader) {
        match item {
            Ok((name, _)) => {
                good = taken.get();
                if is_loader_variable(&name) {
                    report.supplied.clear();
                    report.refused = Some(name);
                    break;
                }
                if env(&name).is_none() {
                    report.supplied.insert(name);
                }
            }
            // The error's text is not looked at: it holds the line's content, which can be a
            // secret, and for a bad value it holds only the value, so it cannot locate the line.
            Err(dotenvy::Error::LineParse(..)) => {
                report.bad_line = Some(first_line_of_failure(content, good, taken.get()));
                break;
            }
            Err(_) => {
                report.unreadable = true;
                break;
            }
        }
    }
    report
}

/// Whether the dynamic loader of Linux (`LD_`) or macOS (`DYLD_`) reads a variable of this
/// name. The loaders match names case-sensitively, so this does too.
fn is_loader_variable(name: &str) -> bool {
    name.starts_with("LD_") || name.starts_with("DYLD_")
}

/// The 1-based number of the line the failing entry starts on, where `good` lines were consumed
/// by the last good assignment and `taken` lines by the failure.
///
/// The parser passes over blank and comment lines only, so the failing entry starts on the first
/// other line after the last good assignment. A last line of spaces alone, with no line end, is
/// also an error to the parser and is then the last line consumed.
fn first_line_of_failure(content: &str, good: usize, taken: usize) -> usize {
    content
        .lines()
        .skip(good)
        .position(|line| {
            let line = line.trim_start();
            !line.is_empty() && !line.starts_with('#')
        })
        .map_or(taken, |index| good + index + 1)
}

/// Hands the parser one line per `read`, so `taken` counts the lines it has consumed.
struct LineByLine<'a> {
    rest: &'a [u8],
    taken: &'a Cell<usize>,
}

impl Read for LineByLine<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let line_end = self
            .rest
            .iter()
            .position(|&byte| byte == b'\n')
            .map_or(self.rest.len(), |newline| newline + 1);
        let count = line_end.min(buf.len());
        let (chunk, rest) = self.rest.split_at(count);
        buf[..count].copy_from_slice(chunk);
        self.rest = rest;
        if count > 0 && count == line_end {
            self.taken.set(self.taken.get() + 1);
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::cli::templates::env::EnvTemplate;

    /// A lookup in which exactly the names of `set` are set.
    fn env_with<'a>(set: &'a [&'a str]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| set.contains(&name).then(String::new)
    }

    fn scan_in_empty_env(content: &str) -> EnvFileReport {
        scan(content, &env_with(&[]))
    }

    fn supplied(report: &EnvFileReport) -> Vec<&str> {
        report.supplied.iter().map(String::as_str).collect()
    }

    /// The file the onboarding wizard writes is one this loader reads in full.
    #[test]
    fn a_file_written_by_the_wizard_loads_in_full() {
        let keys = std::collections::HashMap::from([(
            "OPENAI_API_KEY".to_string(),
            "test-key-not-a-secret".to_string(),
        )]);
        let content = EnvTemplate::new()
            .generate(&keys, None)
            .expect("generate .env content");

        let report = scan_in_empty_env(&content);

        assert_eq!(report.bad_line, None);
        assert_eq!(supplied(&report), ["OPENAI_API_KEY"]);
    }

    #[test]
    fn names_already_set_are_not_supplied() {
        let report = scan("SCAN_ALPHA=1\nSCAN_BRAVO=2\n", &env_with(&["SCAN_ALPHA"]));

        assert_eq!(supplied(&report), ["SCAN_BRAVO"]);
    }

    #[test]
    fn a_repeated_name_appears_once() {
        let report = scan_in_empty_env("SCAN_ALPHA=1\nSCAN_ALPHA=2\n");

        assert_eq!(supplied(&report), ["SCAN_ALPHA"]);
        assert_eq!(report.bad_line, None);
    }

    #[test]
    fn a_leading_byte_order_mark_is_ignored() {
        let report = scan_in_empty_env("\u{feff}SCAN_ALPHA=1\n");

        assert_eq!(supplied(&report), ["SCAN_ALPHA"]);
        assert_eq!(report.bad_line, None);
    }

    #[test]
    fn an_empty_text_gives_no_names() {
        let report = scan_in_empty_env("");

        assert!(report.supplied.is_empty());
        assert_eq!(report.bad_line, None);
        assert!(!report.unreadable);
    }

    #[test]
    fn a_loader_variable_refuses_the_whole_file() {
        for (line, name) in [
            ("LD_PRELOAD=x", "LD_PRELOAD"),
            ("LD_LIBRARY_PATH=", "LD_LIBRARY_PATH"),
            ("export LD_AUDIT=x", "LD_AUDIT"),
            ("  DYLD_INSERT_LIBRARIES = x", "DYLD_INSERT_LIBRARIES"),
        ] {
            let report = scan_in_empty_env(&format!("SCAN_ALPHA=1\n{line}\nSCAN_BRAVO=2\n"));

            assert_eq!(report.refused.as_deref(), Some(name), "{line}");
            assert!(report.supplied.is_empty(), "{line}");
        }
    }

    #[test]
    fn the_first_loader_variable_is_the_one_named() {
        let report = scan_in_empty_env("DYLD_LIBRARY_PATH=a\nLD_PRELOAD=b\n");

        assert_eq!(report.refused.as_deref(), Some("DYLD_LIBRARY_PATH"));
    }

    /// The rule is about what the file names, not about what it would change.
    #[test]
    fn an_exported_loader_variable_still_refuses_the_file() {
        let report = scan("LD_PRELOAD=x\nSCAN_ALPHA=1\n", &env_with(&["LD_PRELOAD"]));

        assert_eq!(report.refused.as_deref(), Some("LD_PRELOAD"));
        assert!(report.supplied.is_empty());
    }

    #[test]
    fn a_name_that_is_not_a_loader_variable_is_not_refused() {
        for content in [
            "LDAP_URL=x\n",
            "LDFLAGS=x\n",
            "DYLDX=x\n",
            "OLD_LD_PATH=x\n",
            "ld_preload=x\n",
            "# LD_PRELOAD=x\n",
            "SCAN_ALPHA=LD_PRELOAD\n",
            "SCAN_ALPHA=\"one\nLD_PRELOAD=x\"\n",
        ] {
            assert_eq!(scan_in_empty_env(content).refused, None, "{content:?}");
        }
    }

    /// Nothing after the first bad line is loaded, so a loader variable there changes nothing.
    #[test]
    fn a_loader_variable_after_a_bad_line_is_never_loaded_and_does_not_refuse() {
        let report = scan_in_empty_env("SCAN_ALPHA=1\nBROKEN LINE\nLD_PRELOAD=x\n");

        assert_eq!(report.refused, None);
        assert_eq!(report.bad_line, Some(2));
        assert_eq!(supplied(&report), ["SCAN_ALPHA"]);
    }

    /// A directory, such as a virtual environment named `.env`, is reported rather than
    /// passed over in silence. Nothing is read, so nothing is set.
    #[test]
    fn a_directory_at_the_path_is_not_loadable() {
        let dir = tempfile::tempdir().expect("temp dir");

        assert_eq!(load(dir.path()), EnvFileReport::not_loadable());
    }

    #[test]
    fn a_line_without_an_assignment_is_named_by_number() {
        let report = scan_in_empty_env("# comment\n\nSCAN_ALPHA=1\nBROKEN LINE\nSCAN_BRAVO=2\n");

        assert_eq!(report.bad_line, Some(4));
        assert_eq!(supplied(&report), ["SCAN_ALPHA"]);
    }

    /// The parser reports only the value of such a line, not the line.
    #[test]
    fn a_line_with_a_bad_value_is_named_by_number() {
        let report = scan_in_empty_env("SCAN_ALPHA=1\nSCAN_BRAVO=two words\n");

        assert_eq!(report.bad_line, Some(2));
    }

    #[test]
    fn a_repeated_line_text_does_not_give_an_earlier_line() {
        // Line 2 is inside a quoted value and reads like the bad line 4.
        let report = scan_in_empty_env("SCAN_ALPHA=\"a\nBROKEN LINE\nz\"\nBROKEN LINE\n");

        assert_eq!(report.bad_line, Some(4));
    }

    #[test]
    fn an_unterminated_quote_is_named_by_the_line_that_opens_it() {
        let report = scan_in_empty_env("SCAN_ALPHA=1\n\nSCAN_BRAVO=\"open\nmore\n");

        assert_eq!(report.bad_line, Some(3));
    }

    #[test]
    fn a_last_line_of_spaces_without_a_line_end_is_named_by_number() {
        let report = scan_in_empty_env("SCAN_ALPHA=1\n ");

        assert_eq!(report.bad_line, Some(2));
        assert_eq!(supplied(&report), ["SCAN_ALPHA"]);
    }
}
