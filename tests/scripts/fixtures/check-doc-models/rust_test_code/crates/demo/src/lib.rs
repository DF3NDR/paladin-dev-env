//! Fixture: test code may name a bad id on purpose; the gate does not read it.

#[cfg(test)]
mod helpers;

pub fn route(model: &str) -> bool {
    // A short binding name below is code, not a model id.
    let o1 = model.len();
    let braces = '{';
    o1 > 0 && braces != '}'
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    #[test]
    fn mock_feature_tests() {
        let brace = "}";
        assert_eq!("gpt-4", "gpt-4");
        assert_eq!(brace, "}");
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod more_tests {
    pub const MODEL: &str = "gpt-3.5-turbo";
}
