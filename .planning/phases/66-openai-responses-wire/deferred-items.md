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

## Found by plan 66-16

2. **RESOLVED 2026-12-11 (commit 50f7289): `make security` failed on five `lettre` 0.11.24 advisories published 2026-12-09.** Owner approved the lockfile bump; `lettre` 0.11.24 -> 0.11.26 (`email-encoding` 0.4.3 -> 0.4.4); `make security` now passes (advisories, bans, licenses, sources ok) and `paladin-notifications --all-features` tests and clippy pass. Original finding:
   `make audit` (`cargo audit`) reports `RUSTSEC-2026-0665` (path traversal in `FileTransport::read`),
   `RUSTSEC-2026-0666` (quadratic line-ending conversion), `RUSTSEC-2026-0667` (predictable MIME
   boundaries on `wasm32-unknown-unknown`), `RUSTSEC-2026-0668` (CR/LF in custom header names) and
   `RUSTSEC-2026-0669` (line breaks in SMTP command arguments), all "Upgrade to >=0.11.26 (patched)";
   `make deny` fails its advisories check on the same five (`bans`, `licenses` and `sources` are ok).
   `lettre` is an optional dependency of `paladin-notifications` (feature `email`,
   `crates/paladin-notifications/Cargo.toml:33`, requirement `0.11.17`, locked at 0.11.24 in
   `Cargo.lock`). Phase 66 changed neither `Cargo.lock` nor any manifest, and the advisories are two days
   old, so this is not caused by the phase; it is a lockfile bump (`cargo update -p lettre`) owned by
   whichever plan next touches dependencies (a Phase 64 style fix, `fix(64-04)` precedent). It was not
   fixed or allow-listed here: the plan says a failing gate is surfaced, not patched or weakened.
   `make security` must pass before a phase is sealed (`security.instructions.md`).
