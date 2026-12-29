// Minimal stand-in for crates/paladin-llm/src/registry/seeded.rs: the gate reads
// only the OPENAI block, so this holds just that block.
mod fixture {
    pub(crate) static OPENAI: &[SeededProfile] = &[
        SeededProfile {
            model: "gpt-4o-mini",
            verified_on: "2026-10-15",
            build: gpt_4o_mini,
        },
        SeededProfile {
            model: "gpt-5.4-nano",
            verified_on: "2026-10-15",
            build: gpt_5_4_nano,
        },
    ];
}
