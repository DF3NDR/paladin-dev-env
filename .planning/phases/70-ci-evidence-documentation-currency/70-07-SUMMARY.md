---
phase: 70-ci-evidence-documentation-currency
plan: 07
subsystem: docs
tags: [docs, environment-variables, ci-guard, python, shell, DOCS-11]

requires:
  - phase: 70-02
    provides: cli-setup-check.md without the PALADIN_REQUEST_TIMEOUT step (D-14)
  - phase: 70-06
    provides: the paladin-cli rename and check-cli-name.sh (D-10)
provides:
  - "scripts/check-doc-env.sh: fails when docs name an environment variable nothing reads"
  - "scripts/check-doc-env.allowlist: 27 reasoned exceptions"
  - "tests/scripts/check-doc-env_test.sh: 61 assertions, firing, silent, allowlist and real-tree cases"
  - "docs that name no unread Paladin variable"
affects: [70-08]

tech-stack:
  added: []
  patterns:
    - "house guard shape: bash wrapper, python3 -I body, *_ROOT seam, allowlist with stale entries failing"

key-files:
  created:
    - scripts/check-doc-env.sh
    - scripts/check-doc-env.allowlist
    - tests/scripts/check-doc-env_test.sh
  modified:
    - docs/src/getting-started/configuration.md
    - docs/src/deployment/docker.md
    - docs/src/appendix/cli-configuration.md
    - docs/src/appendix/cli-usage.md
    - docs/src/appendix/sanctum-deployment.md
    - docs/src/user-guides/arsenal-tools.md
    - docs/src/user-guides/parley-and-chronicle.md
    - src/application/cli/config/paladin_config.rs
    - .planning/todos/completed/2026-11-05-docs-name-unread-paladin-request-timeout.md

key-decisions:
  - "Autonomous features are documented as agent YAML, CLI flags or PaladinBuilder settings, not config.yml: Settings has no autonomous field, so the plan's wording would have been false"
  - "QDRANT_API_KEY was removed from the docs rather than allowlisted: the page presented it as the way to give Paladin its Qdrant key, and Paladin sends none"
  - "The guard treats a one-letter indented key as a Rust bound, ignores a leading `$ ` console prompt when finding shell locals, and reads a name ending in `_` as a prefix mention"

patterns-established:
  - "A documented environment variable needs a reader in the code or a one-line reason in the allowlist"

requirements-completed: [DOCS-11]

coverage:
  - id: D1
    description: "The guard fails with UNREAD_ENV on an unread name and passes a read or excused one"
    requirement: "DOCS-11"
    verification:
      - kind: integration
        ref: "tests/scripts/check-doc-env_test.sh (61 assertions)"
        status: pass
    human_judgment: false
  - id: D2
    description: "The real tree names no environment variable without a reader or a reasoned exception"
    requirement: "DOCS-11"
    verification:
      - kind: integration
        ref: "scripts/check-doc-env.sh on the real tree: OK, 99 docs files, 170 names, 27 entries"
        status: pass
    human_judgment: false
  - id: D3
    description: "Each removed override is replaced on the same page by what does set the value, or by the statement that nothing does; allowlist reasons are correct"
    verification: []
    human_judgment: true
    rationale: "The plan marks all three prohibitions verification: judgment; the guard cannot tell whether a reason or a replacement sentence is true"
  - id: D4
    description: "The rewritten Docker Swarm and secrets-manager examples work"
    verification:
      - kind: manual_procedural
        ref: "docker CLI help confirms --entrypoint, --config and --secret; the start command was run by /bin/sh with a stand-in secret and binary"
        status: pass
    human_judgment: true
    rationale: "No Docker daemon or AWS account here, so neither example was run end to end"

duration: 15min
completed: 2026-12-24
status: complete
---

# Phase 70 Plan 07: Documented environment variables Summary

**A new guard fails on any environment variable the docs name and nothing reads, and the docs no
longer tell an operator to set `APP_LLM_DEFAULT_PROVIDER`, `APP_ARSENAL_*`, `APP_AUTONOMOUS_*`,
`OPENAI_API_KEY_FILE`, `AWS_REGION`, `SECRET_NAME` or `QDRANT_API_KEY`.**

## Performance

- **Duration:** 15 min
- **Started:** 2026-12-24T21:32:50Z
- **Completed:** 2026-12-24T21:47:27Z
- **Tasks:** 2 of 2
- **Files:** 12 changed across the two task commits, plus `deferred-items.md`

Tracer gate pre-approved by the owner 2026-12-24: Task 1's verify was green, so execution continued
without a stop.

## Accomplishments

- `scripts/check-doc-env.sh` compares names in `README.md` and `docs/src` with whole string literals
  in Rust code, `$NAME` / `${NAME}` / `secrets.NAME` elsewhere, and the four flat `APP_*` keys (each
  checked against its `Settings` field). It prints paths, lines and names only.
- The configuration guide now says which `APP_*` names are read at all.
- CLI pages say agent and battalion YAML is not expanded from the environment; no example relies on
  `${...}`.

## Task Commits

1. **Task 1: the gate and its harness** - `c2835bb4` (test)
2. **Task 2: docs name only variables the code reads** - `36ff6712` (docs)

## RED evidence

With the guard absent the harness printed `ERROR: guard script not found at .../scripts/check-doc-env.sh`
and exited 1. Against a stand-in guard that finds nothing: `FAILED: 36 of 55 assertion(s) failed`.
Two later rule cases (console prompt, Rust bound) were added first and failed
(`FAILED: 4 of 59 assertion(s) failed`) before the rule changed.

## Real-tree findings at Task 1 (empty allowlist)

`FAIL: 71 use(s) of 41 unread name(s) in 21 docs file(s)`, exit 1. Every planned violation was
reported: `APP_LLM_DEFAULT_PROVIDER` (configuration.md 127, 206, 880), the two `APP_ARSENAL_*` (432),
the six `APP_AUTONOMOUS_*` (870-872), `OPENAI_API_KEY_FILE`, `AWS_REGION`, `SECRET_NAME`
(docker.md 722-729). No shell local from the planning notes was reported.

## Allowlist (27 entries)

| Class | Entries (file: name) |
|-------|----------------------|
| `${VAR}` / `${NAME}` placeholder syntax | upgrading.md, treasurer.md, http-service-host.md, configuration.md, switching-providers.md: `VAR` |
| Reader-chosen names in sample code | cli-configuration.md: `COMPANY_API_TOKEN`; arsenal-tools.md: `MY_API_SERVER_TOKEN`; architecture-decisions.md: `CUSTOM_API_KEY`; contributing-providers.md: `MYPROVIDER_API_KEY`, `MYPROVIDER_BASE_URL`, `MYPROVIDER_MODEL`; paladin-configuration.md: `PALADIN_MODEL`, `PALADIN_TEMPERATURE` |
| Read by another tool | cli-configuration.md: `BRAVE_API_KEY`, `SLACK_BOT_TOKEN`; arsenal-tools.md: `BRAVE_API_KEY`; doc-coverage-report.md: `RUSTDOCFLAGS`; release-automation.md: `CARGO_REGISTRY_TOKEN`; sanctum-deployment.md: `QDRANT__SERVICE__HTTP_PORT`, `QDRANT__SERVICE__GRPC_PORT`, `QDRANT__LOG_LEVEL`; monitoring.md: `GF_SECURITY_ADMIN_PASSWORD`; troubleshooting.md: `GITHUB_USER` |
| Mentioned to say it does not exist or is unused | security-scanning.md, cicd.md: `SNYK_TOKEN`; logging.md: `RUST_LOG_FORMAT` |
| Rust constant | switching-providers.md: `ANTHROPIC_DEFAULT_BASE_URL` |

No entry names an `APP_` variable, and every entry has a reason.

## Verification

All pass: `check-doc-env.sh`, its harness (61), `shellcheck`, `check-cli-name.sh`,
`check-doc-models.sh`, `check-version-strings.sh`, `check-ignore-inventory.sh`,
`make check-codeql-dismissals`, `make check-doc-config` (162 blocks), the stale-name count (0),
`cargo test -p paladin-ai --test config_example_roundtrip` (16), the `paladin_config` unit tests
(19), `cargo doc -p paladin-ai --no-deps`, `cargo fmt --check`,
`cargo clippy -p paladin-ai --all-targets --features cli -- -D warnings`, `make api-surface`
(unchanged). `git diff HEAD~1 -- src/` at `36ff6712` is `//!` lines only.

The full workspace `cargo test` was not run: the only Rust change is module-doc comments.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] The Autonomous section was not a `config.yml` section at all**
- **Found during:** Task 2
- **Issue:** The plan asked for "set in `config.yml` only". `Settings` has no `autonomous` field, so
  that file's block is ignored. The page's `strategy: "automatic"` would also not parse.
- **Fix:** Documented the agent YAML block (which the CLI parsed in a keyless run), the four CLI
  flags and the builder methods.
- **Files modified:** `docs/src/getting-started/configuration.md`
- **Commit:** `36ff6712`

**2. [Rule 1 - Bug] `QDRANT_API_KEY` presented as a Paladin setting**
- **Found during:** Task 2
- **Issue:** `sanctum-deployment.md` told operators to export it for Qdrant Cloud, and to turn on
  Qdrant's API key. `QdrantSanctumAdapter` sends no key, so both fail.
- **Fix:** Removed both and said what is true. The plan forbids allowlisting such a name.
- **Files modified:** `docs/src/appendix/sanctum-deployment.md` (not in the plan's file list)
- **Commit:** `36ff6712`

**3. [Rule 1 - Bug] A variable name split across two lines inside a code span**
- **Found during:** Task 1 findings (`BACKEND`)
- **Fix:** Rewrapped so `APP_WAYPOINT_STORE_BACKEND` renders as one name.
- **Files modified:** `docs/src/user-guides/parley-and-chronicle.md` (not in the plan's file list)
- **Commit:** `36ff6712`

**4. [Rule 1 - Bug] Examples next to the edited lines used fields the code does not parse**
- **Found during:** Task 2
- **Issue:** The `paladin_config.rs` module doc had `server_type` (the CLI type wants `type`) and
  `garrison.path` (wants `garrison.config.path`). The `arsenal-tools.md` `config.yml` examples lacked
  the two required limits. `cli-usage.md` showed an `api_key_env` key that no CLI type has.
- **Fix:** Corrected to the parsed fields. There is no `*_env` key to use for the provider, so the
  page says where the key is read from.
- **Commit:** `36ff6712`

**5. Guard rules beyond the behaviour list**
- `-e NAME` without `=` counts as a use; a leading `$ ` prompt is ignored when finding shell locals;
  an indented key needs two characters; a name ending in `_` is a prefix mention. Each is in the
  script header.

**Total deviations:** 5 (four page or example defects, one rule refinement). No code reads anything
new, and no package was added.

## Issues Encountered

- A repository-wide `grep` I started included `target/` and ran past the command timeout. I stopped
  that process and used `git grep`.

## Limits of the guard

- A name counts as read if any scanned code reads it, including a test, an example or a script's own
  local (FA-70-07-a). It does not check that the binary the page describes is the reader.
- A name with no environment-style prefix or suffix that is assigned alone on a line is treated as a
  shell local, so a `.env`-style line such as `AWS_REGION=x` on its own is not reported.

## Known Stubs

None.

## User Setup Required

None.

## Next Phase Readiness

Plan 70-08 wires `check-doc-env.sh` and its harness into the Makefile and CI. Two product and docs
gaps found here are in `deferred-items.md`: the CLI YAML examples' schema drift and Qdrant
authentication.

## Self-Check: PASSED

The three new files and the moved todo exist, and commits `c2835bb4` and `36ff6712` are in history.
