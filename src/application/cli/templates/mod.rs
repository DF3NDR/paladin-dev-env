//! Template generation for configuration files

use crate::application::cli::error::CliError;

pub mod battalion_template;
pub mod env;
pub mod paladin_template;

/// Whether `c` would end a line of a YAML file, or may not be written in one as it is.
///
/// DEL and the C1 controls are among them; [`require_writable_name`] refuses a name that holds one.
fn needs_escape(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffe}' | '\u{ffff}')
}

/// `name` as a double-quoted YAML scalar that loads as `name`.
fn quoted_name(name: &str) -> String {
    // A JSON string is such a scalar, but for the characters JSON leaves as they are.
    let json = serde_json::Value::from(name).to_string();
    let mut quoted = String::with_capacity(json.len());
    for c in json.chars() {
        if needs_escape(c) {
            quoted.push_str(&format!("\\u{:04x}", u32::from(c)));
        } else {
            quoted.push(c);
        }
    }
    quoted
}

/// Refuse a `name` that a generated file cannot carry.
///
/// A file without a name does not load. DEL and the C1 controls are refused, not escaped. The
/// message does not echo the name.
pub(crate) fn require_writable_name(name: &str) -> Result<(), CliError> {
    let message = if name.is_empty() {
        "must not be empty"
    } else if name.chars().any(|c| matches!(c, '\u{7f}'..='\u{9f}')) {
        "must not hold DEL or a C1 control character"
    } else {
        return Ok(());
    };
    Err(CliError::InvalidFieldValue {
        field: "name".to_string(),
        message: message.to_string(),
    })
}
