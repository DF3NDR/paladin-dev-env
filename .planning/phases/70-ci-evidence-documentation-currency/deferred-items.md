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
