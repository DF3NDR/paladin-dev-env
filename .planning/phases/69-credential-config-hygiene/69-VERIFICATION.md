---
phase: 69-credential-config-hygiene
verified: 2026-12-23T20:37:00Z
status: human_needed
score: 8/9 must-haves verified (CR-01 closed; SC1 uncertain on one residual path, owner ruling requested)
behavior_unverified: 0
overrides_applied: 1
overrides:
  - must_have: "News API key is sent in a header and no error text can echo it"
    reason: "IN-07 accepted: the residual path needs a server at the configured News API base that already holds the key and answers HTTP 200 with the key as status. The original defect (D-52-03-01, key in the URL echoed by reqwest) is fixed."
    accepted_by: "owner (UAT test 5)"
    accepted_at: "2026-12-23"
re_verification:
  previous_status: gaps_found
  previous_score: 8/9
  gaps_closed:
    - "CR-01: Settings::new() no longer panics on a non-Unicode environment variable or puts its value in an error (plan 69-20, commit b9aa2339)"
    - "Earlier human item 3 (green ci.yml): run 51179845316 on a13c9b14, which contains b9aa2339, concluded success"
  gaps_remaining: []
  regressions: []
human_verification:
  - test: "Confirm News API accepts the key in the X-Api-Key header (research assumption A1)"
    expected: "One real fetch, or one curl to /v2/everything with the X-Api-Key header and no apiKey query parameter, returns HTTP 200 and status ok. HTTP 401 means HYG-01 must be revisited."
    why_human: "Needs a real newsapi.org key and network access to the provider. Nothing in the repository settles it; 69-RESEARCH.md still marks A1 assumed. UAT test 1 was skipped."
  - test: "Apply the worker manifests to a cluster and inspect the running worker pod"
    expected: "Volumes and env come only from paladin-worker-secrets (config, openai-api-key) and the paladin-secrets keys run-db-url and redis-url; nothing references paladin-server-secrets; /health and /ready return 200 and /v1/* returns 401."
    why_human: "No cluster here. CI's Kubernetes Smoke Test does not settle it: it applies k8s/deployment.yaml with a placeholder sleep command, not the worker manifests. UAT test 2 is blocked."
  - test: "Rule on IN-07: the News API status shape check admits a key-sized value (HYG-01, SC1)"
    expected: "Either accept it (add the override shown in the report), or fix it: allowlist the known status values, or refuse a status equal to the key, with a mockito test."
    why_human: "SC1 says no error text can echo the key. A server that answers HTTP 200 with the key in status would be quoted. Whether that hostile-server case counts is a judgment."
  - test: "Review the prohibitions that are judgment-tier or have no wired test (unverified-prohibition, human review recommended)"
    expected: "69-20: notifications.rs and service_runner.rs unchanged and WR-05 not recorded as fixed. 69-16: tests not deleted or weakened. 69-19: WR-02 not recorded as fully resolved; run_services step order unchanged. 69-18: no change to docker, .dockerignore, workflows or entity_rename_guard. Note also the wording of 69-20 prohibition 1 against WR-08 (below)."
    why_human: "Judgment-tier and unenforced test-tier prohibitions cannot be passed silently. My non-authoritative verdict is that all held."
---

# Phase 69: Credential & Config Hygiene Verification Report

**Phase Goal:** No credential or secret reaches a URL, an error message or a pod that should not carry it, and configuration fails closed on a placeholder or an empty override.
**Verified:** 2026-12-23
**Status:** human_needed
**Re-verification:** Yes, after gap-closure plan 69-20
**HEAD:** 0aca0bdb (branch `claude/inspiring-rubin-pf3kvg`). The remote is at f2379764; the one unpushed commit changes only `69-REVIEW.md`. Only this file was written.

## Verdict in brief

CR-01, the only gap, is closed. I found no gap in its place. Four items need a person: two that need
outside access (News API, a cluster), one ruling on a narrow residual path (IN-07), and the
prohibition review.

## Goal Achievement

### Observable truths

"Ran" means run by me in this session. "CI" means read from GitHub Actions. "Read" means code reading.

| # | Truth | Status | How checked | Evidence |
|---|-------|--------|-------------|----------|
| 1 | SC1: News API key in a header, no error text can echo it; `s3_error_code` sanitised | UNCERTAIN (WARNING) | Read, CI | Key is in a sensitive `X-Api-Key` header, no redirects, `without_url()` on transport and parse errors. Residual IN-07 below. Source unchanged since the previous verification |
| 2 | SC2: `${...}` webhook secret refused; empty override keeps the YAML secret | VERIFIED | CI | Source unchanged; ci.yml green on a13c9b14 |
| 3 | SC3: worker pods mount no admin keys; honest onboarding summary | VERIFIED structurally | Ran, CI | `check-worker-secrets.sh`: 2 manifests, 0 findings. Cluster apply is a human item |
| 4 | SC4: env tests cannot race; round-trip claim true; `cargo-release` pinned | VERIFIED | Ran, CI | `check-env-mutation.sh`: 845 files, 0 mutations, 2 allowlisted |
| 5 | SC5: each stub implemented, refused or removed | VERIFIED | CI | Source unchanged |
| 6 | G-69-3 (A): all-features rustdoc bar passes | VERIFIED | CI | Code Quality success on a13c9b14 |
| 7 | G-69-3 (B): shipped-config test passes in the Docker image tree | VERIFIED | CI | Docker Integration Tests success on a13c9b14 |
| 8 | G-69-4 (D-22): the programmatic default is not a notifications opt-in | VERIFIED | CI | Unit Tests success on a13c9b14 |
| 9 | CR-01: a non-Unicode environment variable puts no value in an error or panic | VERIFIED | Ran, CI, read | Below. WR-08 is a separate, older path, placed out of scope |

**Score:** 8/9. `behavior_unverified`: 0.

### CR-01: closed

`app_vars_from` (`src/config/settings.rs:146-165`) skips a non-Unicode name, drops any name without
`app_` (any case) before looking at the value, and builds the refusal from the name alone.
`Settings::new()` feeds it `std::env::vars_os()` (line 185). `new_with` is unchanged.

| Check | Result |
|-------|--------|
| `cargo test -p paladin-ai --offline --features cli --test cli arsenal_list_env_test` | exit 0, 3 passed |
| `cargo test -p paladin-ai --offline --lib config::settings` | exit 0, 13 passed, the three `app_vars_from_*` among them |
| My probes of the built `paladin-cli arsenal list`: bad `OPENAI_API_KEY`, `RUST_LOG`, `NO_COLOR` | exit 0, no value printed |
| Same: bad `app_llm_api_key`, `APP_ENV`, `APP_X` | exit 1, the variable named, no value printed |
| `grep -rnE 'env::vars\(\|VarError\|NotUnicode'` over `src`, `crates` | no match |
| CI run 51179845316, logs of CLI Snapshot Tests and Unit Tests (stable) | the six new tests `ok`; CLI target 135 passed |

I did not re-run the tests against the old code. By reading, the CLI tests fail there because
`std::env::vars()` panics with the value. The three unit tests were never seen failing (69-20
SUMMARY says so).

### 69-20 must-haves

| Must-have | Status | How |
|-----------|--------|-----|
| Unprefixed non-Unicode value: exit 0, value on neither stream | VERIFIED | Ran |
| Non-Unicode `APP_*` value: exact refusal text, exit 1 | VERIFIED | Ran |
| Non-Unicode name skipped; control character in a name escaped | VERIFIED | Ran |
| Prefix in any case; `APP`, `APPLE_KEY`, `MYAPP_KEY` not judged | VERIFIED | Ran |
| Unicode `APP_*` values and names pass through unchanged; `APP_ENV` layering unchanged | VERIFIED | Ran (filter, layering test), read (wiring into `new_with`) |
| D-09, D-10, D-11: `OsString` pairs, no process-env write, API baseline unchanged | VERIFIED | Ran (env gate, empty diff), CI (API Surface Tracking). `make api-surface` not run by me |
| M-B-97, the 12.2 `Settings::new_with` row, CHANGELOG Security entry | VERIFIED | Read. The 0.11.1 claims match the `config` 0.15.23 source |
| WR-05 and two observations recorded as open | VERIFIED | Read (`deferred-items.md`, "From 69-20") |
| Artifacts (4) | VERIFIED | `verify.artifacts`: 4/4 |
| Key links (3) | WIRED | `verify.key-links` reports 2/3. The third is a false negative from the doubled backslashes in the pattern: the call is at `settings.rs:185` |
| Prohibition: no value in an error, panic or log line (test) | VERIFIED for the non-Unicode path | Ran. Wording is broader than the test; see WR-08 |
| Prohibition: a bad `APP_*` value is refused, never skipped or converted (test) | VERIFIED | Ran |
| Prohibition: notifications and service_runner unchanged, WR-05 not recorded as fixed (judgment) | Held, non-authoritative | Read; diff against `e93d4b61` is empty |

### Plans 69-01 to 69-19

I did **not** re-verify their individual truths, prohibitions or key links. What I did: `verify.artifacts`
passes for every plan (existence and pattern checks only); since `e93d4b61` the only source changes
are `src/config/settings.rs` and `tests/cli/`; and ci.yml is green on a tree that holds that code.
The statuses otherwise carry from the previous report.

### SC1 residual (IN-07)

`is_safe_status` (`news_api_fetcher.rs:79-81`) lets any ASCII-alphanumeric `status` of up to 32 bytes
into the error text. The review notes News API keys are commonly 32 hex characters (I did not confirm
that). The path needs a server at the configured base that already holds the key and answers HTTP 200
with `status`, `totalResults` and `articles`, with the key as `status`. The original defect (D-52-03-01,
the key in the URL echoed by `reqwest`) is fixed, which is why this is a warning and not a gap. By
reading; not run.

To accept it:

```yaml
overrides:
  - must_have: "News API key is sent in a header and no error text can echo it"
    reason: "{why a server echoing the key in status is acceptable}"
    accepted_by: "{name}"
    accepted_at: "{ISO timestamp}"
```

## The two new review items

### WR-08: out of scope, not a gap

Reproduced: `APP_QUEUE=redis://u:MARKPW@h paladin-cli arsenal list` prints the whole value in
`invalid type: string ...`; `APP_LLM` and `APP_MAX_FILE_SIZE` do the same. My reasons for placing it
outside this phase:

- It predates the phase. v0.11.1 used the same `config` environment source and the same crate version.
- It needs a value under the wrong name. The credential fields are strings and cannot mismatch, and I
  found no documented `APP_*` name that equals a section or numeric key other than
  `APP_MAX_FILE_SIZE`, which is not a credential.
- No success criterion or HYG requirement covers the `config` crate's type errors.
- It reaches `paladin-cli arsenal list` and embedders only, not `paladin-server`.
- It is recorded open in `deferred-items.md`; plan 69-20 marked T-69-57 accept. That is a planner's
  disposition, not an owner override.

The honest limit: read literally, the goal sentence and 69-20's first prohibition are both wider than
what holds. A follow-up todo is worth filing; the review proposes a fix.

### WR-07 (raised to critical): out of scope, but file it before release

Reproduced: the `paladin` binary, with a `database.db` present, exits 101 with
`Builder::init should not be called after logger initialized`.

- It predates the phase: at `45fd5dda^`, `main.rs` and `SystemLogAdapter` already installed the logger
  twice, and the phase changed neither `main.rs` nor `Dockerfile`.
- It leaks no credential and loads no placeholder. It stops the process.
- One effect on phase 69: the M-B-94 refusal cannot be reached through this binary.

It is a serious defect in the root image's `ENTRYPOINT`. I found it recorded only in `69-REVIEW.md`,
not in `deferred-items.md`, a pending todo or the Phase 70/71 criteria, so it can be lost. CI would not
catch it: the smoke deployment replaces the command with `sleep`.

## Requirements coverage

All nine IDs are declared in PLAN `requirements:` fields and exist in REQUIREMENTS.md. None is orphaned.

| Requirement | Source plans | Verification | Checkbox in REQUIREMENTS.md | Traceability row |
|-------------|--------------|--------------|-----------------------------|------------------|
| HYG-01 | 03, 17 | NEEDS HUMAN (A1, IN-07) | `[ ]` | Gaps Found |
| HYG-02 | 10, 11, 15, 17 | SATISFIED | `[ ]` | Gaps Found |
| HYG-03 | 10, 17 | SATISFIED | `[ ]` | Gaps Found |
| HYG-04 | 06, 15, 16, 17, 18 | SATISFIED statically; cluster apply NEEDS HUMAN | `[ ]` | Gaps Found |
| HYG-05 | 03, 17 | SATISFIED | `[ ]` | Gaps Found |
| HYG-06 | 05, 17 | SATISFIED | `[ ]` | Gaps Found |
| HYG-07 | 01, 02, 07-14, 16, 17, 18, 20 | SATISFIED | `[x]` | Gaps Found (stale; disagrees with the box) |
| HYG-08 | 05, 17 | SATISFIED | `[ ]` | Gaps Found |
| HYG-09 | 04, 05, 09, 17, 19 | SATISFIED | `[ ]` | Gaps Found |

The executor's report is confirmed: the HYG-07 box is ticked and its row was not updated. All nine
rows (lines 236-244) still read "Gaps Found". ROADMAP.md is also stale: the plan count line says
"69-20 planned, not yet executed", and the progress table shows phase 69 as "Not started".

## CI

| Run | Commit | Result |
|-----|--------|--------|
| 51179845316 (ci.yml) | a13c9b14, contains b9aa2339 | success. Unit Tests stable and beta, Integration, Benchmark Compile Check, Publish Dry Run, Docker Build and Kubernetes Smoke Test all pass; E2E and the benchmark regression signal skipped |
| 51165164632 (ci.yml) | 95bfd529 | still cancelled, attempt 1; superseded by the run above |
| 51430349410 (ci.yml) | f2379764 | in progress at 20:36Z: 27 success, 1 skipped, 9 running, no failure |

The last run differs from a13c9b14 in code-free files only (CHANGELOG, MIGRATION, planning). The
cadence timing test that failed on 95bfd529 passed in 51179845316; nothing changed it, so it can
flake again.

## Gates

I ran the two targeted test commands, `check-env-mutation.sh` and `check-worker-secrets.sh`. I did not
run the workspace tests, clippy, `make doc-check`, `make api-surface`, `make check-gates` or
`make security`. The orchestrator observed `make build` and `make test` exit 0 (6149 passed). The
executor's figures (8543 passed and the rest) are its claims; CI above covers the same ground on
a13c9b14.

## Anti-patterns and other warnings

No `TBD`, `FIXME` or `XXX` added by the phase diff over `src`, `tests` and `crates`; none of
`TODO`, `HACK`, `PLACEHOLDER` or `#[ignore]` added by 69-20.

From 69-REVIEW.md, none blocking: WR-01 to WR-04 and WR-06 stand. WR-05 is knowingly open and awaits
an owner decision. IN-08 (two `APP_*` names differing in case resolve at random) is recorded in
`deferred-items.md`. IN-09: `tests/integration/system_log_integration_test.rs:442` still calls
`std::env::vars()`; the 69-20 sweep covered `src` and `crates` only. It is test code.

---

_Verified: 2026-12-23_
_Verifier: Claude (gsd-verifier)_
