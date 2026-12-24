# Phase 70: deferred items

Found during execution, outside the scope of the plan that found them. Nothing here is fixed.

## From plan 70-02

- **A failing `rustc` still passes the toolchain check.** `check_rust_version`
  (`src/application/cli/commands/setup_check.rs`) reads only `rustc --version` stdout and never the
  exit status, so a `rustc` that starts and exits 1 shows `✓ Rust Toolchain ()` and does not change
  the exit code. Reproduced on 2026-12-24 with a stand-in `rustc` script on `PATH`.
  `docs/src/appendix/cli-setup-check.md` states this behaviour, so a fix must update the page.
- **The header box is two characters wider than its title row.** `OutputFormatter::header`
  (`src/application/cli/formatters/output.rs`) draws a border of `title.len() + 4` around a row of
  `title.len() + 2`. It shows in the pinned `setup-check` snapshots and in the page's output sample,
  so a fix must refresh both.

## From plan 70-04

- **The crate map's facade table omits real features.** `docs/src/api-reference/crate-map.md` says it lists every
  Cargo feature flag, but its `paladin-ai` table has no row for `llm-kimi`, `llm-qwen`, `llm-zai`, `llm-grok`,
  `llm-ollama`, `llm-gemini`, `llm-openai-compatible`, `local-embeddings`, `redis-cache`, `redis-cadence`, `otel` or
  `dev-ui`. The new class 10 only reports a row naming a feature that does not exist, not a missing row.
- **The architecture crate map is also incomplete.** `docs/src/architecture/crate-map.md` lists `sqlite` and `mysql`
  as the `paladin-storage` flags and a subset of the facade flags.
