//! Fixture: the lexer finds ids in raw strings, block comments and
//! `#[cfg(not(test))]` modules, and is not fooled by a char literal or a lifetime.

pub fn lifetimes<'a>(x: &'a str) -> &'a str {
    let quote = '"';
    let _ = quote;
    x
}

pub const PROMPT: &str = r#"
  model: gpt-4
"#;

/* a block comment, `gpt-3.5-turbo`,
   /* nested */ still a comment */

#[cfg(not(test))]
mod real {
    pub const MODEL: &str = "gpt-4o";
}

pub fn ident_only() -> u32 {
    let gpt_4 = 1;
    gpt_4
}
