//! Fixture: a retired id planted in non-test Rust must turn the gate red.

#[cfg(test)]
fn helper_only_in_tests() -> u32 {
    1
}

/// Real code that follows a `#[cfg(test)]` item which is not a module.
pub fn default_model() -> &'static str {
    "gpt-4"
}

pub fn second_model() -> &'static str {
    "gpt-4o"
}

/// A seeded id in non-test code is fine: "gpt-4o-mini".
pub fn seeded_model() -> &'static str {
    "gpt-4o-mini"
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_a_bad_id_on_purpose() {
        assert_eq!("gpt-4", "gpt-4");
        assert_eq!("gpt-4o", "gpt-4o");
    }
}
