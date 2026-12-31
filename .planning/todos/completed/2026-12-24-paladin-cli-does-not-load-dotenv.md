---
created: 2026-12-24T20:20:00Z
title: "paladin-cli recommends a .env file and never loads it"
area: cli
severity: warning
files:
  - src/bin/paladin-cli.rs
  - src/application/cli/commands/setup_check.rs
  - src/application/cli/commands/onboarding.rs
owner: unassigned
dispositioned_by: phase 70 plan 70-02 (D-23)
---

## Problem

`paladin-cli onboarding` writes provider keys into `.env`, and `setup-check` warns when that file
is missing and tells the user to check the variables in it. No command of `paladin-cli` loads the
file. A user who follows both commands runs `setup-check` and reads `OPENAI_API_KEY not configured`
for a key that is in `.env`, and the exit code is 0 because the file exists.

## Evidence

- `src/application/cli/commands/setup_check.rs`: `check_env_file` only tests `Path::exists()` for
  `.env`; the provider and service checks read `process_env`. Its warning says
  `run 'paladin-cli onboarding' to create`, and the Next Steps box says
  `Verify environment variables in your .env file`.
- `src/application/cli/commands/onboarding.rs`: `write_env_file_at` writes `.env`.
- `src/bin/paladin-cli.rs`: no `dotenv` call. The workspace calls `dotenv::dotenv()` only in
  `src/main.rs` (debug builds only) and `src/bin/paladin-server.rs`.
- `docs/src/appendix/cli-setup-check.md` now states that `paladin-cli` does not load `.env` and
  shows `set -a; . ./.env; set +a`.

## What to do

Decide whether `paladin-cli` loads `.env` from the working directory (and in which builds; the two
other binaries differ), or whether onboarding and `setup-check` stop presenting the file as enough
and print how to export it. Loading it changes which credentials a command uses, so it needs a
CHANGELOG and MIGRATION entry. Update the `setup-check` page and its snapshot with the choice.

## Resolution

Closed 2026-12-31 by phase 70.1, plans 70.1-03 and 70.1-11 (HYG-12). `paladin-cli` loads `.env`.

- **D-06:** `paladin-cli` loads `./.env` at start in debug and release builds (plan 70.1-03).
  `paladin` and `paladin-server` still load `.env` in debug builds only, with the same search of
  parent directories (plan 70.1-11).
- **D-07:** A variable that is already set wins over the file, also when it is empty.
- **D-08:** `paladin-cli` reads `./.env` only and searches no parent directory.
- **D-09:** Loading is silent in every command except `setup-check`, which says whether the file was
  loaded and where each provider key came from. A malformed file is a warning that names the line
  number and never its text; a file that holds a NUL byte loads nothing.
- **Evidence:** `tests/cli/env_file_test.rs` and the unit tests of
  `src/application/cli/env_file.rs`; 70.1-03-SUMMARY.md.
- **One `.env` library:** plan 70.1-11 replaced `dotenv` with `dotenvy` and retired
  RUSTSEC-2021-0141.
- **Still to do:** the CHANGELOG and MIGRATION entries (D-10) are written by plan 70.1-09.

**Open question (trust in `./.env`):** a `.env` in a directory the operator did not write can set a
provider base URL, a proxy or a loader variable. Plan 70.1-08 puts this to the owner. It stays open
until 70.1-08 is answered, and it must be answered before Phase 71.
