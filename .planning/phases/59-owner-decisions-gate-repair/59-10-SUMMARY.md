---
phase: 59-owner-decisions-gate-repair
plan: 10
subsystem: security-governance
tags: [first-log-line, startup-logging, debug-derive, gate, check-gates, ci, shell-guard, gate-08]
status: complete

requires:
  - phase: 59
    provides: "Plan 59-09's check-key-shapes wrapper shape, Makefile target and CI step placement, so this probe follows the same status-line and seam conventions"
provides:
  - "scripts/check-first-log-line.sh: static startup-logging probe over src/main.rs, every src/bin/*.rs and src/config/setup.rs when present, with a FIRST_LOG_LINE_ROOT seam"
  - "Rule 1 CONFIG_IN_LOG: a log or print macro rendering a config-bearing identifier (config, settings, cfg, opt, args) with Debug"
  - "Rule 2 CREDENTIAL_FIELD_DERIVED_DEBUG: a credential-named field in a config or settings source type that derives Debug or has no manual Debug impl in its crate"
  - "Named failure PROBE_TARGET_MISSING for an absent src/main.rs or an empty src/bin/*.rs glob"
  - "tests/scripts/check-first-log-line_test.sh: 44 assertions, picked up by make test-shell-guards"
  - "Makefile check-first-log-line target in check-gates; two named ci.yml steps in License & Dependency Policy; cicd.md row updated"
affects: [60-rmcp-migration]

tech-stack:
  added: []
  patterns:
    - "Embedded python3 -I lexer that blanks comments and string/char literal contents, so macro scanning never reads a log line inside a comment or a string"
    - "Output carries path, line, macro and identifier, never a value"
    - "Red-first: harness written, run against a do-nothing stub, then the probe is written"

key-files:
  created:
    - scripts/check-first-log-line.sh
    - tests/scripts/check-first-log-line_test.sh
  modified:
    - Makefile
    - .github/workflows/ci.yml
    - docs/src/deployment/cicd.md

key-decisions:
  - "Rule 2 is kept: the real tree produced four false positives sharing exactly three field names, so three named exclusions removed all of them and the drop condition did not trigger"
  - "The tracing field sigil (?config, field = ?config) is treated as Debug rendering, in addition to the {:?} placeholders the plan lists"
  - "PROBE_TARGET_MISSING exits 2 (like NO_TRACKED_FILES in plan 59-09), findings exit 1"

requirements-completed: [GATE-08]

duration: ~35min
completed: 2026-12-02
---

# Phase 59 Plan 10: First-Log-Line Credential Probe Summary

**`make check-gates` and CI's License & Dependency Policy job now fail when startup code renders a whole config with Debug (the v0.11.0 `info!("Loaded configuration: {:?}", config);` that printed every API key) or when a credential-named config field sits in a type without a manual redacting Debug; `check-doc-models`, previously in `check-gates` only, now runs on every pull request too.**

With plan 59-09's tracked-tree key-shape scan this completes GATE-08.

## Performance

- **Tasks:** 2 of 2 (Task 1 was the tracer)
- **Files:** 2 created, 3 modified.

## Accomplishments

- Task 1 (tracer): the probe with rule 1 and `PROBE_TARGET_MISSING`, the harness, the Makefile target appended to `check-gates`, the two CI steps (`Check startup logging renders no configuration (GATE-08)` and `Check docs carry no deprecated model ids (DF-18)`) and the cicd.md row. Tracer gate (auto mode): the `<verify>` was re-run after the commit (harness, `make check-first-log-line`, `make check-gates`, both CI greps), all green, so expansion proceeded.
- Task 2: rule 2 with its named exclusion list, measured on the real tree (see below), plus 15 harness cases.
- Real tree: `OK: 3 startup file(s) and 30 config source file(s) probed, 0 config-rendering log line(s), 0 credential field(s) in derived-Debug types`.

## Task Commits

1. Task 1 (tracer): `285b9ce` - rule 1 probe, harness, Makefile target, two CI steps, cicd.md row
2. Task 2: `75db78c` - rule 2 and its harness cases

## Red-first runs (D-04)

- **Task 1:** the harness was written first and run against a do-nothing stub that prints `STATUS: OK` and exits 0: 17 of 29 assertions failed, one `expected non-zero exit` per planted case, including `the planted v0.11.0 whole-config line is red (got 0)`. After the probe was written all 29 passed. The stub was replaced in the same commit as the probe, so the stub itself is never in history.
- **Task 2:** the 15 rule 2 cases were added and run against the Task 1 probe: 6 of 43 assertions failed (the six firing cases). After rule 2 was added the real tree reported four hits (below); after the three exclusions, 1 harness failure remained and it was a harness mistake (see Deviations), after which all 44 passed.

## Rule 2 measurement on the real tree (A6)

Before any measured exclusion the real tree reported four hits, all false positives:

| Hit | What the field is |
|---|---|
| `src/config/agents.rs:151` `AuthConfig.api_keys` | a `Vec<ApiKeyConfig>`; `ApiKeyConfig` has its own manual redacting Debug |
| `src/config/agents.rs:154` `AuthConfig.bearer_token` | the nested `BearerTokenAuthConfig` sub-struct, not a string |
| `src/config/treasurer.rs:492` `AllowanceConfig.api_keys` | a map of API key **names** to allowance entries |
| `src/config/arsenal.rs:26` `MCPServerConfig.auth_token_env` | the name of an environment variable, documented as never a literal secret |

The four share three field names (`api_keys`, `bearer_token`, `auth_token_env`), which is within the plan's budget of at most three further named exclusions, so rule 2 was **kept** and the drop condition did not trigger. The measured credential fields the plan listed (`redis_password`, `secret`, `key`, `minio_access_key`, `minio_secret_key`, `llm_api_key`) all sit in types with manual Debug impls and report clean.

**Known cost of the exclusions:** a future `api_keys: Vec<String>` or `bearer_token: String` in a derived-Debug config type would not be caught, since the exclusion is by field name. The manual redacting Debug impls remain the primary control (T-59-28); this rule only makes the absence of one red for every other credential-shaped name. A type-aware refinement (flag only string-typed fields) would not have removed the two `BTreeMap<String, ...>` / `Option<String>` hits, so it was not adopted.

The rule's own exclusions: field names ending `_prefix`, `_budget`, `_counter`, `_tokens`, plus `max_tokens`. The credential regex is the plan's substring match, so a field such as `secretary` matches `secret`; no such field exists in the scoped real-tree files.

## Decisions Made

- **Static, not behavioural.** The probe parses source with a small lexer (comments and literal contents blanked, delimiters balanced across lines) rather than grepping, so a log line in a comment, a string or a raw string is not a call and a multi-line `debug!(` is read whole. Placeholders are resolved to arguments the way `format_args!` does (implicit order, explicit index, inline name, named argument, `.*` precision), so `info!("{} {:?}", config, addr)` is clean and `info!("{1} {0:?}", config, addr)` is red.
- **`format!` only counts when it feeds a log macro on the same statement:** it is checked when nested in the argument list of one of the seven macros; a `format!` bound to a `let` is not.
- **`#[cfg(test)]` handling:** an item guarded by `#[cfg(test)]` or `#[cfg(all(test, ...))]` (the attribute's following item up to its block or `;`) and a file holding `#![cfg(test)]` are ignored; code after a test module is still probed (harness case).
- **Exit codes:** 0 clean, 1 findings, 2 usage error or `PROBE_TARGET_MISSING`. Line 1 is `STATUS: OK | FAIL | PROBE_TARGET_MISSING`.

## Verification

- `bash tests/scripts/check-first-log-line_test.sh`: 44 assertions passed.
- `make check-first-log-line`: exit 0. `make check-gates`: exit 0. `make test-shell-guards`: exit 0 (run after each task commit, since its harness compares `git status` for `.github/workflows/`). `./scripts/check-workflow-triggers.sh`: exit 0.
- `grep -q 'run: ./scripts/check-first-log-line.sh' .github/workflows/ci.yml` and the `check-doc-models.sh` equivalent: both found.
- `bash -n` passes on both new scripts. Not run here: `shellcheck`, `make security` (not installed in this container).
- The harness plants no credential; the defect it plants is the shape of a log call.

## Deviations from Plan

### Plan statements adjusted

- **Tracing sigil covered.** The plan names the `{:?}`, `{:#?}` and inline `{name:?}` placeholders. The probe also treats `info!(?config, ...)` and `info!(field = ?config, ...)` as Debug rendering, since `tracing` renders those with Debug exactly as a placeholder does. Harness case `tracing-sigil`. Zero real-tree hits.
- **Extra harness cases.** 44 assertions against the plan's list of about ten: explicit-index, named-argument, borrowed `&cfg`, field path, `println!`/`eprintln!`, nested `format!`, escaped `{{config:?}}`, comments and raw strings, lifetimes and quote/paren char literals, `#[cfg(test)]` before and after, and for rule 2 the crate-scoped impl lookup, neighbour-struct attribution, generic field types and the measured exclusions.
- **Rule 2 attributes the check to the crate.** "An `impl ... Debug for <Struct>` must exist in the same crate" is read as: found in any `.rs` file under that crate's `src/` (the root package for `src/`, `crates/<name>/src` otherwise); an impl in another crate does not count (harness case).

### Auto-fixed Issues

**1. [Rule 1 - Bug] Harness case used a name the plan's regex legitimately matches**
- **Found during:** Task 2
- **Issue:** the "no credential-named field" case used `secretary`, which contains `secret` and so matches the plan's substring regex; the probe was right, the case was wrong.
- **Fix:** the case now uses `description`.
- **Files modified:** `tests/scripts/check-first-log-line_test.sh`
- **Commit:** `75db78c`

**Total deviations:** 1 auto-fixed (a test-case mistake caught before commit), 0 architectural.

## Deferred

- **Boot-the-binary probe (RESEARCH Open Question 2 / A5).** Running `paladin` with sentinel credentials and reading the first log line is deliberately not built here: it needs a build, so it cannot be a `check-gates` member, and it would be a CI cargo-test addition. The behavioural side is already covered by the `settings_summary_names_no_credential` unit tests in `src/main.rs`. Not scheduled in this phase.

## Issues Encountered

- `make test-shell-guards` was run once more by mistake while the first run's output was already captured; a duplicate background run completed with exit 0 and changed nothing.

## Known Stubs

None. (The do-nothing probe used for the red run was replaced before the first commit and never entered history.)

## Threat Flags

None. The probe is read-only, opens no network endpoint and adds no auth path. Mitigations: T-59-27 (rule 1 in `check-gates` and CI, planted v0.11.0 line red), T-59-28 (rule 2 where measurably precise, three measured exclusions recorded), T-59-29 (named CI steps for `check-first-log-line` and `check-doc-models`, the latter closing the pre-existing gap where a gate in `check-gates` never ran on a pull request).

## Next Phase Readiness

- GATE-08 is delivered in both halves (59-09 scan, 59-10 probe).
- A future startup log line or config type that trips the probe needs a fix, not an exemption: rule 1 has no allowlist by design.

## Self-Check: PASSED

- FOUND: scripts/check-first-log-line.sh (executable) containing `CONFIG_IN_LOG`, `PROBE_TARGET_MISSING`, `FIRST_LOG_LINE_ROOT`, `CREDENTIAL_FIELD_DERIVED_DEBUG`
- FOUND: tests/scripts/check-first-log-line_test.sh (executable)
- FOUND: Makefile `check-gates` line contains `check-first-log-line`; ci.yml contains both new `run:` lines
- FOUND commits: 285b9ce, 75db78c
