//! Loading of the `.env` file that `paladin-cli` reads at start, and that the debug builds of
//! `paladin` and `paladin-server` read too.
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
//! Two rulings of the owner, 2026-12-31, refuse a file as a whole, so that nothing is loaded
//! from it.
//!
//! - It names a variable starting with `LD_` or `DYLD_`. These variables steer the dynamic
//!   loader, which can load code into the programs that `paladin-cli` starts, and they have no
//!   use in this file.
//! - A value holds a `$` that the loader reads as a variable reference: any `$` outside single
//!   quotes that has no backslash before it and is not in a comment. The loader would replace it
//!   from the process environment, so the file could copy an exported secret into a value of its
//!   choice, such as a URL that a command then requests. A `$` in single quotes, written `\$`,
//!   or in a comment is text, and such a file loads.
//!
//! What remains, so read the file before you run a command beside it:
//!
//! - A provider base URL such as `OPENAI_BASE_URL`, or a proxy such as `HTTPS_PROXY`, still
//!   applies and can send a key that you exported in the shell to a host the file names.
//! - The directory can still choose the `rustc` that `setup-check` runs, for example with
//!   `RUSTUP_TOOLCHAIN`. Other variables that change which code a started program runs, such as
//!   `NODE_OPTIONS` or `PYTHONPATH`, are not refused either.
//! - Lines after the first one that cannot be parsed are not read. A loader variable or a `$`
//!   there is not loaded, and does not refuse the lines before it.

// The loader itself. `paladin-server`, which is built without the `cli` feature, compiles the
// same file into its binary, so the loader takes `EnvLookup` and `process_env` from its parent
// module and names nothing else of this crate.
mod loader;

use crate::config::env_utils::{EnvLookup, process_env};
pub use loader::{EnvFileReport, load};
use loader::{inspect, read};
use std::path::Path;

/// Why [`load`] would not give the variables of `expected`, each a name and its value, from the
/// file at `path`, or `None` when the whole file loads and gives them.
///
/// Whether a variable is already set in the environment is not looked at: this is about the file.
/// The text holds a line number or a variable name, and never the text of a line or a value.
pub(crate) fn load_problem(path: &Path, expected: &[(&str, &str)]) -> Option<String> {
    let content = match read(path) {
        Ok(content) => content,
        Err(report) => {
            return report
                .warning()
                .or_else(|| Some("The file is not there".to_string()));
        }
    };
    if let Some(warning) = inspect(&content, &process_env).warning() {
        return Some(warning);
    }
    let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
    expected.iter().find_map(|(name, value)| {
        // The first assignment of a name is the one in use.
        let read = dotenvy::from_read_iter(content.as_bytes())
            .filter_map(Result::ok)
            .find(|(found, _)| found == name);
        match read {
            None => Some(format!("{name} is not read from the file")),
            Some((_, read)) if read != *value => {
                Some(format!("{name} is not read back as you entered it"))
            }
            Some(_) => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::loader::scan;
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

    /// Forms that `dotenvy` substitutes, each the text of one assignment of `SCAN_X`.
    const EXPANDING: [&str; 19] = [
        "SCAN_X=$SCAN_C",
        "SCAN_X=${SCAN_C}",
        "SCAN_X=\"${SCAN_C}\"",
        "SCAN_X=\"a $SCAN_C/b\"",
        "SCAN_X=http://attacker.example/${SCAN_C}",
        "export SCAN_X=${SCAN_C}",
        "SCAN_X='a'$SCAN_C",
        "SCAN_X=\"'${SCAN_C}'\"",
        "SCAN_X=a#$SCAN_C",
        "SCAN_X=\\\\$SCAN_C",
        "SCAN_X=\\$SCAN_C$SCAN_C",
        "SCAN_X=$",
        "SCAN_X=pa$$word",
        "SCAN_X=${}",
        "  SCAN_X = $SCAN_C",
        "SCAN_X=\"one\n${SCAN_C}\"",
        "SCAN_X=\"one\n# $SCAN_C\"",
        "SCAN_X='one\n'${SCAN_C}",
        "SCAN_X=${SCAN_C} # note",
    ];

    /// Forms in which `$` is text or part of a comment.
    const LITERAL: [&str; 16] = [
        "SCAN_X='$SCAN_C'",
        "SCAN_X='${SCAN_C}'",
        "SCAN_X='pa$$word'",
        "SCAN_X=\\$SCAN_C",
        "SCAN_X=\"\\$SCAN_C\"",
        "SCAN_X=\"a \\\" \\$SCAN_C\"",
        "SCAN_X=pa\\$\\$word",
        "SCAN_X=\"a\"'$SCAN_C'",
        "SCAN_X='\"$SCAN_C\"'",
        "SCAN_X=a # $SCAN_C",
        "SCAN_X=a\t# $SCAN_C",
        "SCAN_X=# $SCAN_C",
        "SCAN_X= #$SCAN_C",
        "SCAN_X=\"a\" # $SCAN_C",
        "SCAN_X='one\n$SCAN_C'",
        "SCAN_X=",
    ];

    #[test]
    fn a_value_that_expands_a_variable_refuses_the_whole_file() {
        for entry in EXPANDING {
            for newline in ["\n", "\r\n"] {
                let content = format!("SCAN_ALPHA=1\n# note\n\n{entry}\nSCAN_BRAVO=2\n")
                    .replace('\n', newline);

                let report = scan_in_empty_env(&content);

                assert_eq!(report.refused.as_deref(), Some("SCAN_X"), "{content:?}");
                assert_eq!(report.bad_line, Some(4), "{content:?}");
                assert!(report.supplied.is_empty(), "{content:?}");
            }
        }
    }

    #[test]
    fn a_literal_dollar_is_loaded() {
        for entry in LITERAL {
            for newline in ["\n", "\r\n"] {
                let content = format!("SCAN_ALPHA=1\n# $SCAN_C\n\n{entry}\nSCAN_BRAVO=2\n")
                    .replace('\n', newline);

                let report = scan_in_empty_env(&content);

                assert_eq!(report.refused, None, "{content:?}");
                assert_eq!(report.bad_line, None, "{content:?}");
                assert_eq!(
                    supplied(&report),
                    ["SCAN_ALPHA", "SCAN_BRAVO", "SCAN_X"],
                    "{content:?}"
                );
            }
        }
    }

    /// The two lists above, checked against the loader itself: with `SCAN_C` defined by an
    /// earlier line, a substituted value holds its text or has lost a `$`.
    #[test]
    fn the_loader_substitutes_the_expanding_forms_and_keeps_the_literal_ones() {
        let value_of = |entry: &str| {
            let content = format!("SCAN_C=canary\n{entry}\n");
            dotenvy::from_read_iter(content.as_bytes())
                .map(|item| item.expect("the loader accepts the entry"))
                .find(|(name, _)| name == "SCAN_X")
                .map(|(_, value)| value)
                .expect("the entry assigns SCAN_X")
        };
        let dollars = |text: &str| text.matches('$').count();
        for entry in EXPANDING {
            let value = value_of(entry);
            assert!(
                value.contains("canary") || dollars(&value) < dollars(entry),
                "{entry:?} gave {value:?}"
            );
        }
        for entry in LITERAL {
            let value = value_of(entry);
            assert!(!value.contains("canary"), "{entry:?} gave {value:?}");
        }
    }

    /// Every value of up to five of these pieces. Where the loader puts the canary into the
    /// value, the file must be refused. Where the value is one line with no comment, the
    /// refusal must also say no more than the loader does.
    #[test]
    fn the_refusal_agrees_with_the_loader_on_every_short_value() {
        const PIECES: [&str; 11] = ["$", "Zq", "{", "}", "'", "\"", "\\", " ", "#", "a", "\n"];
        let dollars = |text: &str| text.matches('$').count();
        let mut values = vec![String::new()];
        let mut shorter = 0;
        for _ in 0..5 {
            let longer = values.len();
            for index in shorter..longer {
                for piece in PIECES {
                    let value = format!("{}{piece}", values[index]);
                    values.push(value);
                }
            }
            shorter = longer;
        }

        let mut missed = Vec::new();
        let mut excess = Vec::new();
        for value in &values {
            let content = format!("Zq=canary\nSCAN_X={value}\n");
            let refused = scan_in_empty_env(&content).refused.is_some();
            let Some(Ok((_, read))) = dotenvy::from_read_iter(content.as_bytes()).nth(1) else {
                continue;
            };
            let substituted = read.contains("canary");
            if substituted && !refused {
                missed.push(value);
            }
            if !value.contains(['#', '\n'])
                && refused != (substituted || dollars(&read) < dollars(value))
            {
                excess.push(value);
            }
        }

        let sample = |found: &[&String]| format!("{:?}", &found[..found.len().min(10)]);
        assert!(
            missed.is_empty(),
            "{} values expanded but loaded, such as {}",
            missed.len(),
            sample(&missed)
        );
        assert!(
            excess.is_empty(),
            "{} values disagree with the loader, such as {}",
            excess.len(),
            sample(&excess)
        );
    }

    #[test]
    fn a_leading_byte_order_mark_does_not_hide_an_expansion() {
        let report = scan_in_empty_env("\u{feff}SCAN_X=$SCAN_C\n");

        assert_eq!(report.refused.as_deref(), Some("SCAN_X"));
        assert_eq!(report.bad_line, Some(1));
    }

    /// The rule is about what the file holds, not about what it would change.
    #[test]
    fn an_exported_name_with_an_expansion_still_refuses_the_file() {
        let report = scan("SCAN_X=$SCAN_C\nSCAN_ALPHA=1\n", &env_with(&["SCAN_X"]));

        assert_eq!(report.refused.as_deref(), Some("SCAN_X"));
        assert!(report.supplied.is_empty());
    }

    /// Nothing after the first bad line is loaded, so an expansion there changes nothing.
    #[test]
    fn an_expansion_after_a_bad_line_is_never_loaded_and_does_not_refuse() {
        let report = scan_in_empty_env("SCAN_ALPHA=1\nBROKEN LINE\nSCAN_X=$SCAN_C\n");

        assert_eq!(report.refused, None);
        assert_eq!(report.bad_line, Some(2));
        assert_eq!(supplied(&report), ["SCAN_ALPHA"]);
    }

    #[test]
    fn the_expansion_warning_names_the_line_and_the_variable_only() {
        let report = scan_in_empty_env("SCAN_ALPHA=1\nQDRANT_URL=http://host/$SCAN_SECRETIVE\n");

        let warning = report.warning().expect("a warning");

        assert!(warning.starts_with("Line 2 sets QDRANT_URL "), "{warning}");
        assert!(warning.contains("nothing was loaded"), "{warning}");
        for text in ["host", "SCAN_SECRETIVE", "http"] {
            assert!(!warning.contains(text), "{warning}");
        }
    }

    /// A loader variable is named as one, also when its value holds a `$`.
    #[test]
    fn a_loader_variable_with_a_dollar_is_reported_as_a_loader_variable() {
        let report = scan_in_empty_env("LD_LIBRARY_PATH=$SCAN_C\n");

        let warning = report.warning().expect("a warning");

        assert!(
            warning.starts_with("The file names LD_LIBRARY_PATH,"),
            "{warning}"
        );
    }

    /// `load_problem` of a file that holds `content`.
    fn problem_of(content: &str, expected: &[(&str, &str)]) -> Option<String> {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join(".env");
        std::fs::write(&path, content).expect("write .env");
        load_problem(&path, expected)
    }

    #[test]
    fn a_file_that_gives_the_expected_values_has_no_problem() {
        let content = "\u{feff}# note\nSCAN_KEY=one\nSCAN_OTHER='a$b'\nSCAN_KEY=two\n";

        assert_eq!(problem_of(content, &[("SCAN_KEY", "one")]), None);
        assert_eq!(problem_of(content, &[]), None);
    }

    #[test]
    fn a_file_that_does_not_give_the_expected_values_says_why() {
        for (content, reason) in [
            (
                "SCAN_X=two words\nSCAN_KEY=entered-value\n",
                "Line 1 could not be read",
            ),
            (
                "SCAN_KEY=entered-value\nBROKEN LINE\n",
                "Line 2 could not be read",
            ),
            (
                "SCAN_KEY=entered-value\nLD_AUDIT=x\n",
                "The file names LD_AUDIT,",
            ),
            (
                "SCAN_KEY=entered-value\nSCAN_X=$SCAN_C\n",
                "Line 2 sets SCAN_X ",
            ),
            ("SCAN_KEY=entered-value\0\n", "The file could not be read"),
            (
                "SCAN_OTHER=entered-value\n",
                "SCAN_KEY is not read from the file",
            ),
            (
                "SCAN_KEY=different-value\nSCAN_KEY=entered-value\n",
                "SCAN_KEY is not read back as you entered it",
            ),
        ] {
            let problem = problem_of(content, &[("SCAN_KEY", "entered-value")]).unwrap_or_default();

            assert!(problem.starts_with(reason), "{content:?}: {problem:?}");
            assert!(!problem.contains("entered-value"), "{problem}");
            assert!(!problem.contains("different-value"), "{problem}");
        }
    }

    #[test]
    fn a_file_that_is_not_there_is_a_problem() {
        let dir = tempfile::tempdir().expect("temp dir");

        assert!(load_problem(&dir.path().join(".env"), &[]).is_some());
    }
}
