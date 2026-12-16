---
phase: 69-credential-config-hygiene
plan: 06
subsystem: server-wiring
tags: [server-role, worker, deny-all-auth, allowance, treasurer, hygiene]

requires:
  - phase: 69-credential-config-hygiene
    provides: plans 69-01..69-05 (independent; this plan touches only the server bin and run_api_wiring.rs)
provides:
  - "`PALADIN_SERVER_ROLE` operator variable (`api` default, `worker`) read once by paladin-server"
  - "`ServerRole { Api, Worker }`, `SERVER_ROLE_ENV`, `ServerRole::from_env_value`, `build_run_api_for_role` in run_api_wiring"
  - "Deny-all worker auth (`auth_for_role`, bin-private): a worker boots with no http.auth and answers 401 on every /v1 route"
  - "Role-aware allowance cross-check (`allowance_targets_for_role`, crate-private); worker still enforces allowances at admission"
affects: [69-15 (worker manifests and Secret drop the admin keys, set PALADIN_SERVER_ROLE=worker, FA-69-06-a edge probe), 69-11 (converts this file's env-mutating tests), 69-17 (CHANGELOG entry, MIGRATION row for the new variable, requirement ticking)]

tech-stack:
  added: []
  patterns:
    - "Read the process environment once at the outermost caller; pass the parsed role down as a value"
    - "Pure parse and pure role-aware choice functions tested with literal inputs; no env writes in new tests"
    - "Existing public builders become thin delegates to a role-taking builder (additive, no semver break)"

key-files:
  created: []
  modified:
    - src/bin/paladin-server.rs
    - src/infrastructure/web/run_api_wiring.rs

key-decisions:
  - "Worker deny-all auth is `enabled: true` with no keys, no verifier, no bearer tenant; it never sets `enabled: false`, even when the shared config says http.auth.enabled = false"
  - "Role parse is an exact lowercase match with no trimming or case folding; the refusal names the variable and both accepted values and never echoes the supplied value"
  - "Worker allowance cross-check passes the allowance's own names as the known targets, so validate_against's membership loops are vacuous while its disabled-run-store check still runs; treasurer.rs is untouched"

requirements-completed: [HYG-04]

coverage:
  - id: D1
    description: "paladin-server reads PALADIN_SERVER_ROLE once: unset or empty is api, worker selects the worker role, anything else refuses boot naming the variable and the two values without echoing the value"
    requirement: "HYG-04"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --features web-server --lib run_api_wiring::tests::server_role (4 tests)"
        status: pass
    human_judgment: false
  - id: D2
    description: "A worker boots with no http.auth: deny-all AgentAuthConfig, http.auth neither read nor validated; every /v1 route answers 401 (also with a forged key) while /health and /ready answer 200"
    requirement: "HYG-04"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --features web-server --bin paladin-server (auth_for_role_worker_*, worker_auth_answers_401_on_every_v1_route_and_keeps_health_open)"
        status: pass
    human_judgment: false
  - id: D3
    description: "The API role is unchanged and still fails closed: build_auth_config_fails_closed_when_enabled_with_no_credentials passes unmodified; auth_for_role(Api, default) refuses with the existing message"
    requirement: "HYG-04"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --features web-server --bin paladin-server (build_auth_config_fails_closed_*, auth_for_role_api_*)"
        status: pass
    human_judgment: false
  - id: D4
    description: "D-19: a worker-role build with treasurer.allowance entries and no http.auth keys succeeds; the run-store check still runs; admission on that build still refuses a key at its ceiling and still admits a key with no entry"
    requirement: "HYG-04"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --features web-server --lib run_api_wiring (worker_role_* x3, api_role_still_refuses_*)"
        status: pass
    human_judgment: false

duration: 35min
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 06: Worker server role with deny-all auth and enforced allowances Summary

**`PALADIN_SERVER_ROLE=worker` boots `paladin-server` with no `http.auth` credentials, serves a deny-all `/v1` (401 on every route, `/health` and `/ready` open), and still loads and enforces `treasurer.allowance` at run admission; the API role is byte-for-byte the previous fail-closed behaviour.**

## Performance

- **Duration:** ~35 min
- **Tasks:** 2 of 2
- **Files modified:** 2

## Accomplishments

- D-18: `ServerRole` (`#[non_exhaustive]`, `Api` default, `Worker`), `SERVER_ROLE_ENV` and `ServerRole::from_env_value(Option<&str>)` in `run_api_wiring.rs`. `paladin-server`'s `run()` reads the variable once (the only production read) before any auth is built, logs the role name, refuses boot on an unknown value, and passes the role to `build_run_api_for_role`. `build_run_api` and `build_run_api_with_cadence` keep their signatures and delegate with `ServerRole::Api`.
- D-18: bin-private `auth_for_role(role, &AuthConfig)`: `Worker` returns `enabled: true` with no keys, verifier or bearer tenant and never touches `http.auth`; `Api` is `build_auth_config` unchanged.
- D-19: crate-private `allowance_targets_for_role(role, auth, allowance)`. `Api` keeps `known_allowance_targets(auth)`; `Worker` returns the allowance's own tenant ids and key names, so the membership loops of `validate_against` pass while the empty and disabled-run-store checks still run. The Treasurer is built from the whole allowance in both roles.

## Task Commits

1. **Task 1 (tracer): worker role boots deny-all without http.auth** - `2d6f87a7` (feat)
2. **Task 2: worker role keeps allowance enforcement without http.auth keys** - `7322da83` (feat)

Tracer gate pre-approved by user. Tracer `<verify>` re-run after the commit: bin 37 passed, lib `run_api_wiring` 62 passed, clippy clean.

## TDD

- **RED, Task 1, lib** (`cargo test -p paladin-ai --features web-server --lib run_api_wiring::tests::server_role --offline`): lib test did not compile, `error[E0433]: cannot find type 'ServerRole' in this scope` (13 errors, `could not compile paladin-ai (lib test)`).
- **RED, Task 1, bin** (`cargo test -p paladin-ai --features web-server --bin paladin-server --offline`): `error[E0432]: unresolved imports 'paladin::infrastructure::web::run_api_wiring::SERVER_ROLE_ENV', '...::ServerRole', '...::build_run_api_for_role'` and `error[E0425]: cannot find function 'auth_for_role' in this scope` (7 errors, bin test did not compile).
- **GREEN, Task 1:** bin 37 passed, 0 failed (new: `auth_for_role_worker_builds_deny_all_without_http_auth`, `auth_for_role_worker_ignores_http_auth_entirely`, `auth_for_role_api_with_no_credentials_still_refuses_boot`, `auth_for_role_api_matches_build_auth_config`, `worker_auth_answers_401_on_every_v1_route_and_keeps_health_open`); lib `run_api_wiring` all pass; `ServerRole` doctest passes.
- **RED, Task 2** (`cargo test -p paladin-ai --features web-server --lib run_api_wiring::tests::worker_role --offline`): 2 failed, 1 passed (the disabled-store test pins behaviour that already held):
  `worker_role_boots_with_allowance_entries_and_no_http_auth_keys` and `worker_role_admission_still_refuses_a_submission_over_the_allowance` both panicked with `treasurer.allowance.api_keys.ci names no key in http.auth.api_keys -- a removed key must also lose its allowance entry; ...`.
- **GREEN, Task 2:** lib `run_api_wiring` 66 passed, 0 failed; bin 37 passed.

## Verification Run

| Command | Result |
|---|---|
| `cargo test -p paladin-ai --features web-server --bin paladin-server --offline` | pass (37 passed, 0 failed) |
| `cargo test -p paladin-ai --features web-server --lib run_api_wiring --offline` | pass (66 passed, 0 failed) |
| `cargo test -p paladin-ai --features web-server --doc ServerRole --offline` | pass (1 passed) |
| `cargo clippy -p paladin-ai --features web-server --all-targets -- -D warnings` | pass, no warnings |
| `cargo clippy -p paladin-ai --all-targets -- -D warnings` | pass, no warnings |
| `cargo fmt --all --check` | pass |
| `scripts/check-key-shapes.sh` | OK, 0 credential key shapes |
| `git diff HEAD~2 -- src/config/treasurer.rs` | empty |
| `git diff HEAD~2 -- src/bin/paladin-server.rs \| grep -c 'fn build_auth_config_fails_closed_when_enabled_with_no_credentials'` | 0 (API-role test untouched) |
| `grep -c 'pub enum ServerRole'` / `'pub async fn build_run_api_for_role'` / `'fn allowance_targets_for_role'` | 1 / 1 / 1 |
| `grep -nE 'enabled:\s*false' src/bin/paladin-server.rs` | non-test hits: a rustdoc sentence on `auth_for_role` and the pre-existing branch inside `build_auth_config`; none in `auth_for_role` code |
| `make api-surface` | fails on drift from earlier 69 plans (e.g. `apply_env_overrides_from`); no line mentions `ServerRole`, `SERVER_ROLE_ENV` or `build_run_api_for_role` (see below) |

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Plan verify command ran 0 tests**
- **Found during:** Task 1 RED
- **Issue:** `cargo test -p paladin-ai --lib run_api_wiring ... --offline` without `--features web-server` printed `running 0 tests (1515 filtered out)`: `run_api_wiring` is behind the `web-server` feature, so the plan's lib verify and the Task 2 verify pass vacuously (the same trap as 69-03 and 69-05).
- **Fix:** every cargo test, doc-test and clippy command was run with `--features web-server`; clippy was also run without the feature.
- **Files modified:** none (command only)

**2. [Rule 1 - Bug] The four `server_role` parse tests landed in the wrong module**
- **Found during:** Task 2 RED
- **Issue:** the file ends with the feature-gated modules `postgres_feature_gate_tests` and `redis_feature_gate_tests`. The Task 1 commit appended the `server_role` tests to the last one, which compiles only without `redis-queue`, so they would have silently not run in a `redis-queue` build.
- **Fix:** moved the tests into the always-compiled `tests` module (they pass there: `server_role_*` x4). Task 2's commit carries the move.
- **Files modified:** `src/infrastructure/web/run_api_wiring.rs`
- **Commit:** `7322da83`

**3. [Minor] Task 2 uses `build_run_api_with_engine_port` directly instead of `build_run_api`**
- The new build tests call the crate-private `build_run_api_with_engine_port` with the scripted `CannedAnswerPaladinPort`, so they need no `OPENAI_API_KEY` and write no process environment (the plan requires new tests to be env-free; the neighbouring `build_run_api_prices_the_treasurer` family does set one).
- The over-allowance case drives admission through `handles.treasurer.admit(..)` (the same Treasurer `RunSubmissionService` calls) rather than a `/v1` POST, because a worker's `/v1` is deny-all by design. It seeds the ledger at the key's ceiling, asserts `AdmissionError::Refused` whose text contains `allowance exhausted`, and asserts a key with no entry is still admitted (D-03).

**4. [Minor] `_ =>` arm in `auth_for_role` only**
- `ServerRole` is `#[non_exhaustive]` and the bin is a separate crate, so `auth_for_role` needs a wildcard; it routes any future role to the fail-closed `build_auth_config`. `allowance_targets_for_role` lives in the defining crate and matches both variants explicitly, so a new role forces a decision there.

**Total deviations:** 4 (1 blocking command fix, 1 bug fix, 2 minor). **Impact:** none on scope; behaviour matches the plan.

## API surface (for 69-17)

`make api-surface` checks the default-feature surface only, and `run_api_wiring` sits behind `web-server`, so `.project/current-exports.txt` has no `run_api_wiring` entry and this plan adds no drift line (grep for `ServerRole`, `SERVER_ROLE_ENV`, `build_run_api_for_role` in the diff output: none). The new items are additive public API on a feature-gated module: `SERVER_ROLE_ENV`, `ServerRole` (+ `from_env_value`, `as_str`), `build_run_api_for_role`. The existing drift the command reports comes from earlier 69 plans (for example `apply_env_overrides_from`) and is 69-17's to refresh.

## Known Stubs

None.

## Threat Flags

None. T-69-15 mitigated (deny-all config, 401 test over agent, thread and run routers including a forged key, no `enabled: false` path); T-69-16 mitigated (exact match, unknown value refuses boot, unset stays the fail-closed API role); T-69-17 mitigated (allowance still loaded, over-allowance admission refused on a worker build); T-69-18 mitigated (refusal text names the variable and accepted values, a test asserts the supplied value is never echoed).

## Follow-ups for later plans

- 69-15: set `PALADIN_SERVER_ROLE=worker` on the worker Deployment, drop the admin keys from the worker Secret, add FA-69-06-a (independent roll of the two Deployments), and document the variable.
- 69-17: root CHANGELOG entry and MIGRATION row for the new operator variable; tick HYG-04 in REQUIREMENTS.md (not ticked here by instruction); refresh the API baseline for the drift from earlier plans.
- 69-11: this file's older tests still set `OPENAI_API_KEY` through `std::env::set_var`; they are 69-11's to convert, the tests added here write no environment.

## Self-Check: PASSED

- `src/bin/paladin-server.rs` and `src/infrastructure/web/run_api_wiring.rs` exist and carry the changes.
- Commits `2d6f87a7` and `7322da83` exist on the branch.
