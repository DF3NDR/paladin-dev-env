---
phase: 70-ci-evidence-documentation-currency
plan: 18
subsystem: docs
tags: [cli, onboarding, docs-parity, gap-closure, phase-gate]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "UAT gap G-70-8-WR08, and plans 70-15, 70-16 and 70-17 whose records and gate this plan covers"
provides:
  - "docs/src/appendix/cli-onboarding.md: the wizard as it runs, with what Merge loses"
  - "tests/cli/onboarding_page_test.rs: the page compared with the wizard's prompts and with the merge itself"
  - "A recorded local gate run over the four gap-closure plans"
affects: [phase-70-verification, cr-01-merge-fix, 71-crate-release]

tech-stack:
  added: []
  patterns:
    - "A documented known defect is tied to the code by a two-way test: it fails when the page and the behaviour disagree in either direction"

key-files:
  created:
    - tests/cli/onboarding_page_test.rs
  modified:
    - tests/cli/mod.rs
    - docs/src/appendix/cli-onboarding.md
    - docs/src/appendix/cli-usage.md
    - .planning/todos/pending/2026-12-27-onboarding-merge-drops-other-provider-keys.md
    - .planning/phases/70-ci-evidence-documentation-currency/deferred-items.md
    - .planning/codebase/CONCERNS.md
    - .planning/codebase/TESTING.md
    - CHANGELOG.md

key-decisions:
  - "The page states the Merge losses as a known defect; env.rs, onboarding.rs and wizard.rs are unchanged and the fix stays with the CR-01 todo, due before Phase 71"
  - "Two Merge losses the plan did not know (a file that is not UTF-8, and export lines) are on the page and in the todo"
  - "The copy the page advises before Merge goes outside the project directory, so that a key file cannot be committed"

requirements-completed: [DOCS-11, DOCS-14]

coverage:
  - id: D1
    description: "Every confirm, select and multi-select text of the wizard, the .env choices in order and the four Next Steps lines are on the onboarding page"
    requirement: DOCS-11
    verification:
      - kind: integration
        ref: "tests/cli/onboarding_page_test.rs"
        status: pass
    human_judgment: false
  - id: D2
    description: "The page says Merge loses comments and unknown _API_KEY entries exactly when EnvTemplate::generate loses them"
    requirement: DOCS-11
    verification:
      - kind: integration
        ref: "tests/cli/onboarding_page_test.rs#onboarding_page_says_what_merge_loses_and_nothing_else"
        status: pass
    human_judgment: false
  - id: D3
    description: "The rest of the page (screens, limits, troubleshooting) matches the wizard"
    requirement: DOCS-11
    verification:
      - kind: manual_procedural
        ref: "onboarding.rs, wizard.rs, prompts.rs, provider_probe.rs and env.rs read; paladin-cli onboarding run through a pseudo-terminal without network"
        status: pass
    human_judgment: true
    rationale: "No test compares the screens or the prose with the wizard, and the successful validation screen was not seen (no network)"
  - id: D4
    description: "Codebase maps, deferred list, changelog and the gate record are true of the tree"
    requirement: DOCS-14
    verification:
      - kind: manual_procedural
        ref: "the Task 2 verify command and the Phase gate table below"
        status: pass
    human_judgment: false
  - id: D5
    description: "The book builds without a broken link or undefined reference on the changed pages"
    verification: []
    human_judgment: true
    rationale: "mdbook is not installed on this host; see Still open for the maintainer"

duration: 26min
completed: 2026-12-30
status: complete
---

# Phase 70 Plan 18: Onboarding page and gap-closure gate Summary

**The onboarding page now describes the wizard that runs, including that Merge deletes comments and other
providers' keys with no backup; a test ties it to the code, and all ten local gate commands pass on the tree
that closes the three UAT gaps.**

## Performance

- **Duration:** about 26 min (start not stamped; taken from the last 70-17 commit, 2026-12-30T21:02Z)
- **Completed:** 2026-12-30
- **Tasks:** 2 of 2
- **Files changed:** 9 (without this file)

## Task Commits

1. **Task 1: The onboarding page describes the wizard that runs** (tracer) - `3de45706` (docs)
2. **Task 2: Records and gate** - `2f1d4cdc` (docs)

**Tracer gate:** the owner answered "Approve 70-17 and 70-18" on 2026-12-30, which approved this plan's tracer
gate in advance. The Task 1 verify command was run after `3de45706` and exited 0, so Task 2 followed without
a stop.

## What was read and run before editing

`onboarding.rs`, `wizard.rs`, `prompts.rs`, `provider_probe.rs` and `env.rs` were read again before the page
was edited, as were the page, `cli-setup-check.md` "Environment" and the `cli-usage.md` section.

`target/debug/paladin-cli onboarding` was also built from `0a9b73fd` and run through a pseudo-terminal in
scratch directories, in a network namespace with no network (`unshare -n`), with the key
`test-key-not-a-secret`. Seen: all screens up to the summary with a failing validation; no provider selected;
Skip and Merge over an existing file; Merge over a file with `export` lines and over a file that is not UTF-8;
"no" at the welcome prompt; no terminal. The successful validation screen (`OpenAI ✓`) was not seen and is
taken from the code.

## RED output (Task 1)

`cargo test -p paladin-ai --features cli --test cli onboarding_page` against the old page:
`0 passed; 5 failed`.

- Option order: `left: ["❯ Merge (combine with existing, no duplicates)", "Overwrite (replace completely)", "Skip (keep existing file)"]`, `right: ["Overwrite (replace existing file)", "Skip (keep existing file)", "Merge (combine configurations)"]`
- Missing prompts: `["Ready to begin?", "Create sample configuration files?", "Select providers (use Space to select, Enter to confirm)"]`
- Merge sentences: `says "Merge drops every comment in the existing file.": false; the merge loses it: true`
- Missing template file: `copies files that do not exist: ["examples/.env.template"]`
- Next Steps: all four lines of the code were not on the page

With the page moved aside the five tests also fail (exit 101). The skip for a tree without `docs/` was not run.

## Claims removed from the page

Line numbers are those of `src/application/cli/commands/onboarding.rs` unless another file is named.

| Claim on the old page | What disproves it |
|---|---|
| Progress saved to `.paladin/onboarding.state`, resume prompt, state list | No string `onboarding.state` or `.paladin/` in `src`. `with_resume` (651; `wizard.rs:144`) sets a flag that only skips steps completed in the same run (`wizard.rs:168`) |
| Run with keys in the environment skips input | `onboarding.rs` reads no environment variable outside its tests; `ApiKeyInputStep` (252-267) prompts for every selected provider |
| `2>&1 \| tee onboarding.log` | Prompts need a terminal; without one the run ends `IO error: not a terminal` (run) |
| `cp examples/.env.template .env` | No such file in the repository (test) |
| Model lists ("Available models", "Models accessible") | `provider_probe.rs:130` reads the status only; no list is printed (370-381) |
| "Response time: 342ms", "Measures response time" | No timing in the step (357-381) or in `provider_probe.rs` |
| "Configuration Status" per variable | The step prints one line per selected provider and one summary (373-393) |
| `Select your primary LLM provider:` single choice with model names | `multi_select` with three bare names (201-206) |
| Masked input shown as asterisks | `Password` prompt (`prompts.rs:126`) echoes nothing and then shows `[hidden]` (run) |
| Keys are validated before saving | A failed key continues to the `.env` step (375-396) |
| Merge "removes duplicates, preserves non-key settings, maintains comments" | `env.rs:92-93` collects comments and never writes them; `env.rs:128` drops every other `_API_KEY` |
| Merge listed first in the choices | Overwrite, Skip, Merge (423-427) |
| Key length rules per provider | No format check (259 rejects only an empty string) |
| Summary box, "Configuration saved to", `agent run`, `muster`, docs file list | `SummaryStep` (533-561) |
| "RAG-enabled agent" | The file is an agent with a SQLite Garrison (95-137) |

In `cli-usage.md` the resume feature line and the "no duplicates" merge line are gone.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical information] Two further ways Merge loses data**
- **Found during:** Task 1 (running the wizard)
- **Issue:** over a `.env` that is not valid UTF-8, Merge keeps nothing and prints `Merged with existing .env file`; an `export NAME=value` provider key is dropped. The planned page text ("keeps the other OpenAI, Anthropic and DeepSeek keys") would have been false for both.
- **Fix:** both are on the page and in the CR-01 todo. No product code changed.
- **Commits:** `3de45706`, Task 2 commit

**2. [Rule 1 - Accuracy] Small statements the plan did not list**
- The page says the summary prints `Created/updated .env file` after Skip, that `--quiet` and `--verbose` change nothing, and that no `.env` choice is highlighted at first.
- `cli-usage.md` line "explains Paladin capabilities" now says what the welcome screen does.
- The advised copy before Merge is `cp -p .env ~/paladin-env.backup`, outside the project.
- **Commit:** `3de45706`

Total deviations: 2 auto-fixed. No new dependency, no file under `src` or `crates` changed.

## Phase gate

Run on `3de45706` plus the five record files of Task 2 (then uncommitted, committed unchanged with this file),
with `CARGO_INCREMENTAL=0`. 7.5 GB free at the start and at the end; no "No space left on device".

| Command | Exit | Result line |
|---------|------|-------------|
| `cargo fmt --all --check` | 0 | no output |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 0 | `Finished dev profile`; no warning line |
| `cargo test --workspace` | 0 | 68 result lines: 8549 passed, 0 failed, 235 ignored |
| `make test-cli` | 0 | 174 passed, 0 failed |
| `make check-gates` | 0 | every guard reports OK; 5583 files scanned for key shapes, 105 ignored tests, 99 docs files |
| `make test-shell-guards` | 0 | no failed assertion; `doc-secret-commands_test.sh` 16 of 16 |
| `make check-doc-config` | 0 | `162 YAML block(s) checked, 0 failed` |
| `make doc-check` | 0 | `doc-check passed (ADR-0033)`; 738 doctests passed, 0 failed, 213 ignored |
| `make api-surface` | 0 | `API surface unchanged` (4471 items) |
| `make security` | 0 | `advisories ok, bans ok, licenses ok, sources ok`; `cargo audit` 9 allowed warnings |

While the gate ran, the session proxy refused three connections to `api.openai.com`; no command failed. The
same was seen in plan 70-14.

Not run, because the tool or service is not on this host: `mdbook build` and `mdbook-linkcheck`, any
`kubectl` command, `cargo llvm-cov` (not installed), and the tests that need Redis, MinIO or Postgres (the
Docker daemon is not running; they are among the ignored tests).

## Credential review

Manual review of `git diff dcf5a834` (plans 70-15 to 70-18, `.planning/` aside) per
`.github/instructions/security.instructions.md`. **No Rust SAST gates a merge**; this review is the primary
control.

| Change | Finding |
|--------|---------|
| Product code | `git diff --name-only dcf5a834 -- src crates k8s Cargo.toml Cargo.lock` prints nothing: no HTTP client, redaction, logging or config type changed |
| `docs/src/appendix/cli-onboarding.md` | Key values are `sk-...`, `sk-ant-...` or `[hidden]`; `minioadmin` is the documented local default. The page advises a copy of `.env` outside the project and deleting it afterwards. The `curl` example reads `$OPENAI_API_KEY` |
| `docs/src/operations/troubleshooting.md` | Placeholders such as `<your-openai-key>`. The patch commands put the key in the command line, so it can land in shell history, as the `create secret --from-literal` commands they replace did |
| `tests/cli/onboarding_page_test.rs`, `doc_garrison_yaml_test.rs` | Inert labels only (`inert-openai`, `inert-fourth`); no key is read from the environment and no request is made |
| `tests/scripts/doc-secret-commands_test.sh` | Fixtures hold `<key>`, `sk-...` and `$OPENAI_API_KEY`; it reads files and calls no cluster |
| `examples/cli_configs/*.yaml`, other pages, `CHANGELOG.md` | No value added |

A search of the added lines for `scheme://user:password@` finds nothing, and `check-key-shapes.sh` reports 0
key shapes.

## Known Stubs

None.

## Gaps of 70-UAT.md

| Gap | Closed by | Command that shows it |
|-----|-----------|-----------------------|
| G-70-8-WR03, garrison YAML | `ee1b9e7c`, `5a66d9db`, `fbac0c88` (70-15); `bdc9ab9c`, `4e6e1ef6`, `34087a78` (70-17) | `cargo test -p paladin-ai --features cli --test cli doc_garrison` |
| G-70-8-WR06, `paladin-secrets` commands | `c9a5fc8a` (70-16) | `./tests/scripts/doc-secret-commands_test.sh` |
| G-70-8-WR08, onboarding page | `3de45706` (70-18) | `cargo test -p paladin-ai --features cli --test cli onboarding_page` |

The tests of all three passed in this gate (`make test-cli`, `make test-shell-guards`).
`examples/cli_configs/paladin_with_rag.yaml` still does not load; it is the listed exception of the WR03 test.

## Still open for the maintainer

None of these was done by this plan.

1. **Cluster check of plan 70-16:** on a cluster with the `k8s/` manifests, the patch leaves the other keys
   of `paladin-secrets` in place and the restarted pod sees the new value.
2. **Bare-host SQLite follow-up of UAT test 3**, due before Phase 71
   (`2026-12-26-bare-host-coverage-run-has-never-completed.md`).
3. **Todo CR-01**, due before Phase 71: the Merge defect
   (`2026-12-27-onboarding-merge-drops-other-provider-keys.md`).
4. **Todo WR-05**, due before Phase 71: `k8s/deployment.yaml` and the ConfigMap
   (`2026-12-30-k8s-deployment-passes-redis-password-paladin-does-not-read.md`).
5. **First push run with these commits:** workflow `docs.yml`, step `mdbook build docs/`, must be green.
   Heading anchors are checked only there.

## Issues Encountered

None that blocked a task.

## Next Phase Readiness

All 18 plans of phase 70 have a summary. The phase can be verified again against the three closed gaps.

## Self-Check: PASSED

`tests/cli/onboarding_page_test.rs` and this file exist; commits `3de45706` and `2f1d4cdc` are in the log.
The Task 2 verify command exited 0 before `2f1d4cdc`, and `git diff dcf5a834 -- .planning/codebase` changes no
`last_mapped_commit` line. No todo was moved to `completed/`.
