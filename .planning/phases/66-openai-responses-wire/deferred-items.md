# Phase 66 deferred items

Out-of-scope discoveries logged by executors. None of these is fixed by the plan that found it.

## Found by plan 66-11

1. **RESOLVED by plan 66-15 (owner ruling item 18, 2026-12-10): `sse.rs` bounded-reader items are dead code in a build without the `openai` feature.**
   `cargo clippy -p paladin-llm --all-targets --no-default-features --features deepseek -- -D warnings`
   fails on the library with three errors: `LineTooLong` is never constructed, `SseLines.max_line_bytes`
   is never read, and `with_max_line_bytes` / `push_checked` are never used
   (`crates/paladin-llm/src/sse.rs` lines 26, 41, 47). They were added by plan 66-10 (`c4d2c2b`) and are
   used only by the OpenAI Responses stream, so a single-feature build of another adapter leaves them
   unused. The project gates (no features, `--features vision`, `--all-features`) are clean; `cargo check
   --tests --no-default-features --features deepseek` is warning-free. Suggested fix, for plan 66-14 or
   66-16: gate the three items with `#[cfg(feature = "openai")]` or `cfg_attr(not(feature = "openai"),
   allow(dead_code))`, the same pattern used on `send_buffered` and `finish`.

   **Resolution (plan 66-15):** `LineTooLong`, `SseLines.max_line_bytes`, `with_max_line_bytes` and
   `push_checked` carry `#[cfg_attr(not(feature = "openai"), allow(dead_code))]` (the attribute is
   used rather than a `cfg` gate so the existing `sse` tests compile in every feature set).
   `cargo clippy -p paladin-llm --all-targets --no-default-features --features deepseek -- -D warnings`
   is now clean, as are the no-feature, `--features vision` and `--all-features` sets.
