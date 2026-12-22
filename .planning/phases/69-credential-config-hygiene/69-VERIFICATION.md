---
phase: 69-credential-config-hygiene
verified: 2026-12-22T21:07:00Z
status: gaps_found
score: 8/9 must-haves verified (5/5 roadmap success criteria and 3/3 gap-closure truths; the goal-level "no credential reaches an error message" truth fails on CR-01)
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: human_needed
  previous_score: 5/5
  gaps_closed:
    - "G-69-3 (A): the all-features rustdoc step is green, locally and in CI (run 51165164632, Code Quality)"
    - "G-69-3 (B): Docker Integration Tests is green in CI (run 51165164632), with the three not-checked notices in its log"
    - "G-69-4: Settings::default() carries notifications: None (D-22)"
    - "Earlier human item 3: both new gate steps ran green in CI (License & Dependency Policy, steps 17 and 18)"
    - "Earlier human item 4: owner decision FA-69-09-a taken (D-22)"
  gaps_remaining: []
  regressions:
    - "CR-01 (introduced by plan 69-01, missed by the 2026-12-16 verification): Settings::new() panics on a non-Unicode environment variable and prints its raw value"
gaps:
  - truth: "No credential or secret reaches an error message (phase goal)"
    status: failed
    reason: "Settings::new() collects the environment with std::env::vars(), which panics on any non-Unicode name or value and prints the raw bytes. Reproduced against the real function: a non-UTF-8 OPENAI_API_KEY was printed in full in the panic message. Before 69-01 the config crate skipped variables without the APP_ prefix, so provider keys could not reach any message this way. Reachable through paladin-cli arsenal list and any library embedder; not through paladin-server."
    artifacts:
      - path: "src/config/settings.rs"
        issue: "lines 146-148: `std::env::vars().collect()` in `Settings::new()`"
    missing:
      - "Read with std::env::vars_os(), keep only APP_ names (case-insensitive), and return a ConfigError that names the variable and never its value"
      - "A regression test over a pure helper that takes (OsString, OsString) pairs, so no test has to write the process environment (HYG-07 gate)"
human_verification:
  - test: "Confirm News API accepts the key in the X-Api-Key header (research assumption A1)"
    expected: "One real fetch, or one curl to /v2/everything with the X-Api-Key header and no apiKey query parameter, returns HTTP 200 and status ok. HTTP 401 means HYG-01 must be revisited."
    why_human: "Needs a real newsapi.org key and network access to the provider. UAT test 1 was skipped for lack of a key."
  - test: "Apply the worker manifests to a cluster and inspect the running worker pod"
    expected: "Volumes and env come only from paladin-worker-secrets (config, openai-api-key) and the paladin-secrets keys run-db-url and redis-url; nothing references paladin-server-secrets; /health and /ready return 200 and /v1/* returns 401."
    why_human: "No cluster or kubectl here. UAT test 2 is blocked for lack of a machine."
  - test: "Re-run the failed jobs of ci.yml run 51165164632 (commit 95bfd529) and read the final result"
    expected: "Unit Tests (stable and beta) pass, and the jobs skipped behind them (Publish Dry Run, Docker Build, Kubernetes Smoke Test) run and pass. Integration Tests and Benchmark Compile Check, still running when this was written, pass."
    why_human: "Re-running a CI job is an action on the remote that this verification did not take."
  - test: "Review the prohibitions that no wired test enforces (unverified-prohibition, human review recommended)"
    expected: "69-16 (tests not deleted or weakened) and 69-19 (WR-02 not recorded as fully resolved) are judgment-tier. 69-18 (no change to docker, .dockerignore, workflows, entity_rename_guard) and the start-up-order clause of 69-19 are test-tier with no wired test. My non-authoritative verdict is that all four held."
    why_human: "Judgment-tier and unenforced test-tier prohibitions cannot be passed silently."
---

# Phase 69: Credential & Config Hygiene Verification Report

**Phase Goal:** No credential or secret reaches a URL, an error message or a pod that should not carry it, and configuration fails closed on a placeholder or an empty override.
**Verified:** 2026-12-22
**Status:** gaps_found
**Re-verification:** Yes, after the gap-closure plans 69-18 and 69-19
**HEAD:** 95bfd529 (branch `claude/inspiring-rubin-pf3kvg`, pushed). Only this file was written.

## Verdict in brief

Every roadmap success criterion and every HYG requirement is delivered, and both UAT gaps (G-69-3,
G-69-4) are closed, with CI evidence for G-69-3. The one failure is **CR-01 from the code review**.

**Does CR-01 bear on the phase goal? Yes.** The goal says no credential reaches an error message, and
plan 69-01 added a path where one does. **It does not bear on the literal text of any of the five
success criteria or nine HYG requirements**: none of them covers `Settings::new()`. The status is
`gaps_found` for that reason alone. The trigger is narrow (a non-UTF-8 byte in an environment
variable) and the fix is small.

To accept it instead of fixing it, add this to the frontmatter:

```yaml
overrides:
  - must_have: "No credential or secret reaches an error message (phase goal)"
    reason: "{why the non-Unicode panic path in Settings::new() is acceptable}"
    accepted_by: "{name}"
    accepted_at: "{ISO timestamp}"
```

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | SC1: News API key in a header, never echoed; `s3_error_code` sanitised | VERIFIED (provider acceptance is a human item) | Regression check: `news_api_fetcher` 25 passed, `s3_error_code` 8 passed |
| 2 | SC2: `${...}` webhook secret refused; empty override keeps the YAML secret | VERIFIED | `config::treasurer` 59 passed; CI `shipped_config_boot_test` 11 passed |
| 3 | SC3: worker pods mount no admin keys; honest onboarding summary | VERIFIED structurally (cluster apply is a human item) | `check-worker-secrets.sh` OK, guard test 19 assertions, `paladin-server` bin 39 passed, onboarding 15 passed, 3 ignored |
| 4 | SC4: env tests cannot race; round-trip claim true; `cargo-release` pinned | VERIFIED, residual warning stands | `check-env-mutation.sh` OK (844 files, 2 allowlisted), guard test 35 assertions, round-trip 16 passed, `Dockerfile.dev:131` pins 1.1.7 |
| 5 | SC5: each stub implemented, refused or removed | VERIFIED | `trigger` 20 passed; no TODO in `trigger.rs` or `service_runner.rs` |
| 6 | G-69-3 (A): the all-features rustdoc bar passes | VERIFIED | Local `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` exit 0; CI Code Quality success, including both documentation steps and the `# Examples` step. No `build_run_api_with_cadence` left in `paladin-server.rs` |
| 7 | G-69-3 (B): the shipped-config test passes in the Docker image's tree and is no looser on a checkout | VERIFIED | See "Docker tree shape" below |
| 8 | G-69-4 (D-22): the programmatic default is not an opt-in; an explicit opt-in is still refused | VERIFIED | `settings.rs:667` is `notifications: None`; the five `default_settings_*` tests ran and passed under `--features notifications` (55 passed in the filtered set) |
| 9 | Goal: no credential reaches an error message | **FAILED** | CR-01, reproduced (below) |

**Score:** 8/9. `behavior_unverified`: 0.

### CR-01: reproduction and scope

A small program calling the real `paladin::config::Settings::new()`, run with
`env -i OPENAI_API_KEY=$'sk-FAKEPROBE-\xff-tail'`, printed:

```
called `Result::unwrap()` on an `Err` value: "sk-FAKEPROBE-\xFF-tail"
```

- **Regression.** At `1dab126b` the code used `Environment::with_prefix("APP")`. In config 0.15.23
  that reads `vars_os()` and skips names without the prefix before looking at the value.
- **One correction to the review.** The old path was not clean for `APP_` variables: the config
  crate's `ConfigError` for a non-Unicode `APP_` value also included the value. What 69-01 adds is
  exposure of every other variable (provider keys among them), and a panic in place of an error.
  The review's proposed fix, naming the variable only, closes both.
- **Reach.** `handle_arsenal_list` (`paladin-cli arsenal list`) and library embedders.
  `paladin-server` and `paladin` load from a file and do not call it.
- The value leaks only when the credential itself holds the bad bytes; an unrelated bad variable
  crashes the call and prints that variable's value.
- No later roadmap phase covers it, so it is not deferred.

### Docker tree shape (G-69-3 B)

| Check | Result |
|-------|--------|
| Checkout: `shipped_config_boot_test` | 11 passed; no notice names a checkout path |
| Image-shaped tree (git archive of the Dockerfile COPY list, test crate compiled with that `CARGO_MANIFEST_DIR` against the warm rlibs, compose `APP_*` variables set) | 11 passed, notices for the three absent files |
| Same tree, pre-69-18 test file | fails on `k8s/server/secret.yaml.example` (the original CI failure) |
| Same tree, carried fixture removed | 8 of 11 fail |
| Same tree with `.github/` added (checkout shape) | fails, naming the missing file |
| **CI Docker Integration Tests** (run 51165164632) | success; `shipped_config_boot_test` 11 passed, three `/app/...` notices, file storage contract suite 12 passed |

### CI on 95bfd529 (run 51165164632, read at 21:05Z)

| Job | Result |
|-----|--------|
| Code Quality, Docker Integration Tests | success |
| License & Dependency Policy (HYG-07 and HYG-04 gate steps) | success |
| Coverage, API Surface Tracking, Semver Checks, Security Audit, E2E Platform API | success |
| Unit Tests (beta) | **failure** |
| Unit Tests (stable) | cancelled |
| Publish Dry Run, Docker Build, Kubernetes Smoke Test | skipped |
| Integration Tests, Benchmark Compile Check | still running |
| `codeql.yml`, `feature-flags.yml`, pre-commit | success |

The beta failure is one test, `cadence_tracer_paces_a_real_openai_429_end_to_end`
(`cadence.rs:868`): 196.5 ms measured against a 200 ms floor (1691 passed, 1 failed). I judge it a
timing flake, not a phase 69 behaviour regression: it passed 60 of 60 runs locally, both unit-test
legs passed in run 50213155349 with the same `cadence.rs` refactor, and phase 69 did not change the
test body. The likely cause (my inference) is that the gap is timed from when the first call returns,
later than when the gate opens. Still, **ci.yml is not yet shown green as a whole** on this commit.

`.planning/WINDOWS.md` entry 114 asks for Code Quality and Docker Integration Tests to be read on a
commit containing `cc4a8a3f`. Both are now read and green; the orchestrator can close it.

### Required Artifacts / Key Links

| Artifact / link | Status | Details |
|-----------------|--------|---------|
| `tests/shipped_config_boot_test.rs` | VERIFIED | `is_docker_build_context`, `NOT_IN_DOCKER_IMAGE` match the Dockerfile test stage and `.dockerignore` |
| `src/bin/paladin-server.rs` | VERIFIED | Links point at `build_run_api_for_role` |
| `src/config/settings.rs` to `notifications_opted_in` | WIRED | `None` is not an opt-in |
| `service_runner.rs` tests | VERIFIED | Name `Settings::default()` itself |
| `MIGRATION.md` M-B-94, 12.8 item 42; `CHANGELOG.md:80`; `69-CONTEXT.md` D-22 | VERIFIED | Describe the new default and the real start-up order |
| `Makefile doc-check` to the `ci.yml` step | WIRED | Same command |
| Plans 01-17 artifacts | No regression | Scoped re-runs above |

Data-flow trace: not applicable. Probes: the phase declares none.

### Prohibitions (69-18, 69-19)

| Prohibition | Tier | Result |
|-------------|------|--------|
| No `.dockerignore`, Dockerfile, compose, `entity_rename_guard.rs` or workflow change | test, not wired | Held (diff against `79cce34c` is empty); flagged |
| No `#[ignore]`, deleted row or looser missing-file rule | test | Held; the control tests enforce it |
| `NotificationConfig::default()` and predicate logic unchanged | test | Held; tests cover both |
| `run_services` step order unchanged | test, not wired | Held (diff); flagged |
| WR-02 not recorded as fully resolved | judgment | Held in the records read (non-authoritative) |
| 69-16: env tests not deleted or weakened | judgment | Held: no `#[ignore]` added, no `#[test]` attribute removed across the phase (non-authoritative) |

### Requirements Coverage

All nine IDs appear in PLAN `requirements:` fields and in REQUIREMENTS.md; none is orphaned.

| Requirement | Source Plans | Status |
|-------------|--------------|--------|
| HYG-01 | 03, 17 | SATISFIED in code; provider acceptance NEEDS HUMAN |
| HYG-02 | 10, 11, 15, 17 | SATISFIED |
| HYG-03 | 10, 17 | SATISFIED |
| HYG-04 | 06, 11, 15, 16, 17, 18 | SATISFIED statically; cluster apply NEEDS HUMAN |
| HYG-05 | 03, 17 | SATISFIED |
| HYG-06 | 05, 17 | SATISFIED |
| HYG-07 | 01, 02, 07-14, 16, 17, 18 | SATISFIED as worded (CR-01 came in with this work, in 69-01) |
| HYG-08 | 05, 17 | SATISFIED |
| HYG-09 | 04, 05, 09, 17, 19 | SATISFIED |

### Anti-Patterns Found

No `TBD`, `FIXME`, `XXX` or `TODO` added by the phase diff over `src`, `tests` and `crates`.

| File | Line | Pattern | Severity |
|------|------|---------|----------|
| `src/config/settings.rs` | 147 | Panicking `env::vars()` in library code, prints the value | Blocker (CR-01) |

## Warnings (non-blocking)

From 69-REVIEW.md, none of which contradicts a success criterion:

1. WR-01: a refused workflow listener leaves queues and earlier listeners registered.
2. WR-02, second half: the notifications refusal still fires after live services have started.
   Recorded as open; not fixed.
3. WR-03: a fail-closed trigger drops events with no log line.
4. WR-04: the two `EnvOverridable` defaults call each other.
5. WR-05: `NotificationConfig` has no `#[serde(default)]` (confirmed by reading), so the advised
   `notifications: { enabled: false }` block alone would fail to load. The messages also do not
   name `APP_NOTIFICATIONS_ENABLED`. Worth fixing with CR-01, since phase 69 wrote these messages.
6. WR-06 (MinIO `max_retries` mapping) and WR-07 (`paladin` binary double logger install) predate
   the phase; I did not re-verify them. If WR-07 holds, the M-B-94 refusal cannot be reached through
   the `paladin` binary.
7. IN-01 to IN-06 stand as written.

The residual `RUST_BACKTRACE` and `NO_COLOR` writes noted on 2026-12-16 also stand.

## Gaps Summary

One gap: `Settings::new()` can print a credential in a panic message (CR-01). Everything the gap
closure set out to do is done and holds up under independent checks. After the fix, what remains is
the live News API check, a cluster apply, a green re-run of the flaky CI job, and the prohibition
review.

---

_Verified: 2026-12-22_
_Verifier: Claude (gsd-verifier)_
