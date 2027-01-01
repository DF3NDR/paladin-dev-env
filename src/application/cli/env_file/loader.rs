//! The `.env` loader. Its rules are documented on the parent module of the library,
//! `paladin::application::cli::env_file`.
//!
//! `src/bin/paladin-server.rs` compiles this file too, so it takes what it needs from this crate
//! out of its parent module and prints nothing.

use super::{EnvLookup, process_env};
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
    /// The 1-based number of the line that stopped the load. With `refused` unset, it is the
    /// first line that could not be parsed: that line and the lines after it were not loaded.
    /// With `refused` set for a `$`, it is the line on which the refused assignment starts.
    pub bad_line: Option<usize>,
    /// Whether the path exists but holds no loadable text: it cannot be read, it is not UTF-8,
    /// or it holds a NUL byte. Nothing was loaded from it.
    pub unreadable: bool,
    /// The names of the variables the file set: those in the file that were not already set.
    pub supplied: BTreeSet<String>,
    /// The variable for which the file is refused, whether or not it is already set: the first
    /// one that starts with `LD_` or `DYLD_`, or whose value holds a `$` that the loader reads
    /// as a variable reference. Nothing was loaded from the file and `supplied` is empty. See
    /// the [module's trust rules](super#trust).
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
    /// let report = EnvFileReport {
    ///     found: true,
    ///     bad_line: Some(2),
    ///     refused: Some("QDRANT_URL".to_string()),
    ///     ..EnvFileReport::default()
    /// };
    /// assert!(report.warning().is_some_and(|text| text.starts_with("Line 2 sets QDRANT_URL ")));
    ///
    /// assert_eq!(EnvFileReport::default().warning(), None);
    /// ```
    pub fn warning(&self) -> Option<String> {
        if self.unreadable {
            return Some("The file could not be read; nothing was loaded from it".to_string());
        }
        if let Some(name) = &self.refused {
            if is_loader_variable(name) {
                return Some(format!(
                    "The file names {name}, a variable that can load code into other programs; \
                     nothing was loaded from it"
                ));
            }
            // Refused and not a loader variable: the value holds a `$`.
            let subject = self.bad_line.map_or_else(
                || format!("The file sets {name}"),
                |line| format!("Line {line} sets {name}"),
            );
            return Some(format!(
                "{subject} with a `$` that is read as a variable reference, which can copy an \
                 exported secret into it; nothing was loaded from the file. Write `\\$`, or put \
                 the value in single quotes, to keep a `$` as text"
            ));
        }
        self.bad_line.map(|line| {
            format!(
                "Line {line} could not be read; that line and the lines after it were not loaded"
            )
        })
    }

    /// The report of a file that exists and from which nothing can be loaded.
    pub(super) fn not_loadable() -> Self {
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
/// that names a variable starting with `LD_` or `DYLD_`, or whose values would expand a
/// variable with `$` (see the [module's trust rules](super#trust)).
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
    let content = match read(path) {
        Ok(content) => content,
        Err(report) => return report,
    };

    // Scan first: once the file is loaded, its names can no longer be told from exported ones.
    let report = inspect(&content, &process_env);
    if report.unreadable || report.refused.is_some() {
        return report;
    }
    // This applies the same prefix the scan accepted, from the same bytes: a second read of the
    // path could hold something else. The error is dropped on purpose: its text holds the
    // failing line, and the report already names that line by number.
    let _ = dotenvy::from_read(content.as_bytes());
    report
}

/// The text of the file at `path`, or the report of a path from which there is none.
pub(super) fn read(path: &Path) -> Result<String, EnvFileReport> {
    std::fs::read_to_string(path).map_err(|error| {
        if error.kind() == ErrorKind::NotFound {
            EnvFileReport::default()
        } else {
            EnvFileReport::not_loadable()
        }
    })
}

/// What [`load`] reports for a file that holds `content`, without setting anything.
pub(super) fn inspect(content: &str, env: EnvLookup<'_>) -> EnvFileReport {
    // Setting a value that holds a NUL byte panics, and the panic message prints the value.
    // Such a file is not text, so none of it is loaded.
    if content.contains('\0') {
        return EnvFileReport::not_loadable();
    }
    scan(content, env)
}

/// Reports what loading `content` would do when `env` is the environment, without setting
/// anything.
pub(super) fn scan(content: &str, env: EnvLookup<'_>) -> EnvFileReport {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut report = EnvFileReport {
        found: true,
        ..EnvFileReport::default()
    };

    let taken = Cell::new(Taken::default());
    let reader = LineByLine {
        rest: content.as_bytes(),
        taken: &taken,
    };
    // Where the last good assignment ended.
    let mut good = Taken::default();
    for item in dotenvy::from_read_iter(reader) {
        match item {
            Ok((name, _)) => {
                let consumed = taken.get();
                // The text of this assignment, with the blank and comment lines before it.
                let text = content.get(good.bytes..consumed.bytes).unwrap_or(content);
                let (skipped, entry) = skip_blank_and_comment_lines(text);
                let line = good.lines + skipped + 1;
                good = consumed;
                if is_loader_variable(&name) {
                    report.supplied.clear();
                    report.refused = Some(name);
                    break;
                }
                if holds_expansion(entry) {
                    report.supplied.clear();
                    report.bad_line = Some(line);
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

/// Splits `text` before its first line that is neither blank nor a comment, and returns the
/// number of lines before that point and the text from it. The parser passes over blank and
/// comment lines only, so that line starts the next assignment.
fn skip_blank_and_comment_lines(text: &str) -> (usize, &str) {
    let mut skipped = 0;
    let mut rest = text;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if !trimmed.is_empty() && !trimmed.starts_with('#') {
            break;
        }
        skipped += 1;
        rest = &rest[line.len()..];
    }
    (skipped, rest)
}

/// Whether `dotenvy` substitutes a variable while it reads `entry`, the text of one assignment
/// that it accepted.
///
/// This follows `parse_value` of `dotenvy` 0.15.7 up to the first `$` it reads as a reference:
/// one outside single quotes, not behind a backslash and not in a comment. Such a `$` is
/// replaced from the environment or dropped, whatever follows it. The tests compare this
/// function with the loader itself.
fn holds_expansion(entry: &str) -> bool {
    // Neither `export` nor a name holds a `=`, so the value starts after the first one.
    let Some((_, value)) = entry.split_once('=') else {
        return false;
    };
    let value = value.trim();
    if value.starts_with('#') {
        return false;
    }

    let mut single = false;
    let mut double = false;
    let mut escaped = false;
    let mut ended = false;
    for c in value.chars() {
        if ended {
            // Only space and a comment may follow an unquoted space.
            if !matches!(c, ' ' | '\t') {
                return false;
            }
        } else if escaped {
            escaped = false;
        } else if single {
            single = c != '\'';
        } else if c == '$' {
            return true;
        } else if c == '\\' {
            escaped = true;
        } else if double {
            double = c != '"';
        } else {
            match c {
                '\'' => single = true,
                '"' => double = true,
                ' ' | '\t' => ended = true,
                _ => {}
            }
        }
    }
    false
}

/// The 1-based number of the line the failing entry starts on, where `good` was consumed by the
/// last good assignment and `failed` by the failure.
///
/// A last line of spaces alone, with no line end, is also an error to the parser and is then the
/// last line consumed.
fn first_line_of_failure(content: &str, good: Taken, failed: Taken) -> usize {
    let (skipped, entry) =
        skip_blank_and_comment_lines(content.get(good.bytes..).unwrap_or_default());
    if entry.is_empty() {
        failed.lines
    } else {
        good.lines + skipped + 1
    }
}

/// How much of a text the parser has consumed.
#[derive(Clone, Copy, Default)]
struct Taken {
    lines: usize,
    bytes: usize,
}

/// Hands the parser one line per `read`, so `taken` counts what it has consumed.
struct LineByLine<'a> {
    rest: &'a [u8],
    taken: &'a Cell<Taken>,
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
        let mut taken = self.taken.get();
        taken.bytes += count;
        if count > 0 && count == line_end {
            taken.lines += 1;
        }
        self.taken.set(taken);
        Ok(count)
    }
}
