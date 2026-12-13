// A seeded.rs with no OPENAI block: the membership check has no members.
mod fixture {
    pub(crate) static ANTHROPIC: &[SeededProfile] = &[
        SeededProfile { model: "claude-x", verified_on: "2026-10-15", build: a },
    ];
}
