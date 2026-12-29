// The lookalike case seeds every prefix lookalike so only the deprecated-id rule
// is under test there.
mod fixture {
    pub(crate) static OPENAI: &[SeededProfile] = &[
        SeededProfile { model: "gpt-4o", verified_on: "2026-10-15", build: a },
        SeededProfile { model: "gpt-4o-mini", verified_on: "2026-10-15", build: b },
        SeededProfile { model: "gpt-4-turbo", verified_on: "2026-10-15", build: c },
        SeededProfile { model: "gpt-4-32k", verified_on: "2026-10-15", build: d },
        SeededProfile { model: "gpt-4-invalid", verified_on: "2026-10-15", build: e },
        SeededProfile { model: "gpt-3.5-turbo", verified_on: "2026-10-15", build: f },
    ];
}
