//! Template generation for configuration files

use crate::application::cli::error::CliError;

pub mod battalion_template;
pub mod env;
pub mod paladin_template;

/// Refuse a `name` that a generated file cannot carry.
///
/// A template quotes the name with JSON escapes, which leave DEL and the C1 controls as they are,
/// and a YAML file may not hold them. The message does not echo the name.
pub(crate) fn require_writable_name(name: &str) -> Result<(), CliError> {
    if name.chars().any(|c| matches!(c, '\u{7f}'..='\u{9f}')) {
        return Err(CliError::InvalidFieldValue {
            field: "name".to_string(),
            message: "must not hold DEL or a C1 control character".to_string(),
        });
    }
    Ok(())
}
