//! Loading of the `.env` file that `paladin-cli` reads at start.
//!
//! The process environment stays the one place the commands read settings from. The file only
//! fills variables that are not set yet, once, before the runtime starts. [`load`] reads the path
//! it is given and searches nowhere else.
//!
//! Nothing here prints. [`EnvFileReport`] carries variable names and a line number, never a value
//! or the text of a line, so it is safe to show.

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
}

impl EnvFileReport {
    /// What to tell the operator about the file, or `None` when it loaded cleanly or does not
    /// exist.
    ///
    /// The text names no file, so each caller adds the file name. It holds a line number and
    /// never the text of a line or a value.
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
    /// assert_eq!(EnvFileReport::default().warning(), None);
    /// ```
    pub fn warning(&self) -> Option<String> {
        if self.unreadable {
            return Some("The file could not be read; nothing was loaded from it".to_string());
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
/// A file that cannot be read, is not UTF-8 or holds a NUL byte loads nothing.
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
