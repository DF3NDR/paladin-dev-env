---
phase: 69-credential-config-hygiene
plan: 17
subsystem: release-record
tags: [migration, changelog, api-surface, semver, phase-gate, hygiene]

requires:
  - phase: 69-credential-config-hygiene
    provides: "plans 69-01..69-16 (the behaviour, the public surface and the two gates this plan records)"
provides:
  - "MIGRATION.md 12.1 rows M-B-87..M-B-96, twelve 12.2 additive rows, three 12.5 entries, 12.8 items 36..44"
  - "Root CHANGELOG.md Unreleased entries for every Phase 69 change (Added, Changed, Fixed, Security)"
  - ".project/current-exports.txt refreshed once (4346 to 4471 items, additive only)"
  - "RESEARCH A3 settled by measurement: make check-semver, 12 packages, 0 failures"
  - "Full phase gate evidence; HYG-01..HYG-09 ticked in REQUIREMENTS.md"
affects: [verify-work, ship]

tech-stack:
  added: []
  patterns:
    - "One plan owns the shared root documents and the API baseline so parallel waves never collide on them"

key-files:
  created: []
  modified:
    - MIGRATION.md
    - CHANGELOG.md
    - .project/current-exports.txt
    - .planning/REQUIREMENTS.md

key-decisions:
  - "No Y row and no .cargo/semver-checks-allowlist.toml entry: check-semver reports 0 failures, so the EnvOverridable change is not breaking"
  - "12.8 items start at 36, not 35: item 35 was already taken by the Embedding constructor (Phase 66 follow-up)"
  - "A tenth 12.1 row (M-B-96) records the non-Unicode cadence url_env edge from 69-10 as its own behaviour change"
  - "Tracer gate pre-approved by user (2026-12-16)"

requirements-completed: [HYG-01, HYG-02, HYG-03, HYG-04, HYG-05, HYG-06, HYG-07, HYG-08, HYG-09]

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 17: Migration and changelog record, API baseline, phase gate Summary

**Every Phase 69 behaviour change now has a MIGRATION row and a CHANGELOG line, the public API baseline was refreshed once with no unexplained line, `make check-semver` reports no breaking change, and the full phase gate is green.**

## Accomplishments

- Task 1 (tracer): ten 12.1 rows (M-B-87 to M-B-96), twelve 12.2 additive rows, three 12.5 entries and nine 12.8 checklist items; CHANGELOG Unreleased entries under Added, Changed, Fixed and Security. The rows describe what the SUMMARYs and the code show shipped (the trait docs and the `ServerRole`, `NotificationSetupError` and `TriggerConditionError` sources were read to confirm names, messages and feature gates).
- Task 2: `make api-surface-update` once, every diff line traced to a plan (below), `make check-semver` run against the published 0.11.1 baseline, and the whole phase gate run to completion.
- Tracer gate pre-approved by user. Its `<verify>` (`make check-migration-allowlist && make check-changelogs && make check-doc-models`) was re-run after the Task 1 commit and passed, so execution continued straight on.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | Migration and changelog record for Phase 69 (HYG-01..HYG-09) | de8db761 |
| 2 | Refresh public API baseline for Phase 69 (HYG-07, D-11), with the semver result in the 12.2 rows | 1463b951 |

The REQUIREMENTS.md ticks and this SUMMARY are in the closing docs commit.

## MIGRATION rows written

| Id | Subject | Requirement | Plan |
| -- | ------- | ----------- | ---- |
| M-B-87 | News API key in `X-Api-Key`, no redirect, URL-free errors, redacting `Debug` | HYG-01 | 69-03 |
| M-B-88 | webhook secret containing `${` refused at boot | HYG-02 | 69-10 |
| M-B-89 | empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` keeps a YAML secret; supersedes the 11.x note | HYG-03 | 69-10 |
| M-B-90 | `PALADIN_SERVER_ROLE` and the `paladin-worker-secrets` split, with the operator order (create Secret, roll image, re-apply Deployment) | HYG-04 | 69-06, 69-15 |
| M-B-91 | S3 `<Code>` returned only when the whole token conforms, else `unknown` | HYG-05 | 69-03 |
| M-B-92 | onboarding counted summary wording | HYG-06 | 69-05 |
| M-B-93 | trigger payload conditions and cooldowns refused (`matches_event` false, `start_processing` `Err`) | HYG-09 | 69-04 |
| M-B-94 | explicit `notifications.enabled: true` refused with `NotificationSetupError` | HYG-09 | 69-09 |
| M-B-95 | system log adapter no longer writes `RUST_LOG` | HYG-07 | 69-12 |
| M-B-96 | non-Unicode cadence `url_env` value counts as unset at boot | HYG-07 | 69-10 |

The released sections (11, and the 0.11.1 CHANGELOG entry that says an empty webhook secret counts as unset) were not edited; M-B-89 says it supersedes them.

## API baseline diff, grouped by plan

`make api-surface-update` took `.project/current-exports.txt` from 4346 to 4471 items: 127 insertions and 2 deletions, and the 2 deletions are the generated header and total lines. No API line was removed, so no `apply_env_overrides` line was lost. Every added line is explained:

| Plan | Added lines |
| ---- | ----------- |
| 69-01 | `EnvLookup`, `process_env`, `read_env_from`; `Settings::new_with`, `Settings::validate_from`, 11 `Settings::get_*_config_from` (the twelfth, `get_notification_config_from`, is behind `notifications` and not in the default-feature baseline); `EnvOverridable::apply_env_overrides_from` |
| 69-07 | `apply_env_overrides_from` on the 12 agent-runtime child configs, `AgentRuntimeConfig`, `TraceConfig`, `EngineConfig`, `NodeCacheConfig` (16 impls) |
| 69-08 | `apply_env_overrides_from` on `RunStoreConfig`, `RunQueueConfig`, `RunWorkerConfig`, `WaypointStoreConfig`, `WaypointRetentionConfig`, `SchedulesConfig`, `WebhooksConfig`, `AssistantsConfig`, `RunStreamConfig`, `WebServerConfig` (10); `validate_from` on `RunStoreConfig`, `RunQueueConfig`, `WaypointStoreConfig` |
| 69-09 | `apply_env_overrides_from` on `CitadelConfig`, `FileStorageConfig`, `HeraldConfig`, `QueueConfig` (4; `NotificationConfig` is feature-gated) |
| 69-10 | `apply_env_overrides_from` on `TreasurerConfig`, `CadenceConfig` (2); `validate_from` on both |
| 69-13 | `build_cadence_with_env` |
| 69-03, 69-04, 69-05, 69-06, 69-11, 69-12, 69-14, 69-15, 69-16 | none in the default-feature baseline (items are feature-gated, `#[doc(hidden)]`, crate-private, or not Rust) |

Arithmetic: 85 `apply_env_overrides_from` lines (33 impls and the trait) + 40 other lines (3 env_utils, 5 `validate_from` plus `Settings::validate_from` and `new_with` and 11 getters, `build_cadence_with_env`, the per-type items repeated in the listing) + 2 header lines = 127. The 32 in-repo impls that appear are the 16, 10, 4 and 2 above.

## A3: the `EnvOverridable` change is not breaking

`crates.io` was reachable. `make check-semver` (against 0.11.1, `--release-type patch`, default features) printed `semver: 12 package(s) checked against 0.11.1 at --release-type patch; 0 failure(s)`:

```
paladin-ai-core 213 checks: 213 pass      paladin-ports 219 checks: 219 pass
paladin-herald 223 checks: 223 pass       paladin-battalion 223 checks: 223 pass
paladin-llm 222 checks: 222 pass          paladin-memory 223 checks: 223 pass
paladin-web 223 checks: 223 pass          paladin-notifications 223 checks: 223 pass
paladin-content 223 checks: 223 pass      paladin-storage 223 checks: 223 pass
paladin-eval 222 checks: 222 pass         paladin-ai 223 checks: 223 pass
```

So no 12.2 `Y` row and no `.cargo/semver-checks-allowlist.toml` entry were added (the file is untouched), and no version decision is needed. Limits of this evidence: the check runs with default features, so items behind `web-server`, `cli` and `notifications` (`ServerRole`, `build_run_api_for_role`, the two `render_*_with_env`, `NotificationSetupError`) are not covered by it, and `#[doc(hidden)]` items are invisible to it. Each is additive by construction and its 12.2 row says "N: additive". The overriding-neither recursion hazard of the mutual-default trait methods is documented in the 12.2 row and in 12.8 item 44.

## Phase gate (each command run once, outputs seen to finish)

| Command | Result |
| ------- | ------ |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | pass (exit 0) |
| `cargo test --workspace --lib --bins` | pass: 6146 passed, 0 failed, across 14 test binaries |
| `cargo test -p paladin-ai --features web-server --bin paladin-server` | pass: 39 passed |
| `cargo test -p paladin-ai --features notifications --lib config::` | pass: 331 passed, 1248 filtered out |
| `cargo test --workspace --tests --no-fail-fast` | pass: 7858 passed, 0 failed, 28 ignored, 62 result lines (includes `config_example_roundtrip`, `shipped_config_boot_test`, `system_log_integration`, `unit`) |
| `make api-surface` (after the refresh) | pass: `API surface unchanged`, 4471 items |
| `make check-migration-allowlist` | pass: set-equal, every crate-wide allow mirrored |
| `make check-changelogs` | pass: 11 publishable crates, all have a CHANGELOG.md |
| `make check-doc-models` | pass: 807 files, 0 deprecated model literals |
| `make check-gates` | pass, exit 0; tail: `OK: 844 file(s) scanned, 0 process-env mutation(s) (allowlisted: 2)`, `OK: 2 worker manifest(s) scanned, 0 finding(s)` |
| `make test-shell-guards` | pass, exit 0; tail: `88 assertion(s) passed.` |
| `make security` | pass, exit 0; advisory DB freshly fetched (1651 advisories), 705 crate dependencies scanned; tail: `advisories ok, bans ok, licenses ok, sources ok` (cargo-audit and cargo-deny print only warnings for unmaintained crates and unmatched allowlist rows, no new advisory) |
| `make check-semver` | pass: 12 packages, 0 failures |

Filtered commands that would have run zero tests without their feature were run with it, and each ran real tests:

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-content --features news-api --lib news_api_fetcher` | 25 passed |
| `cargo test -p paladin-storage --features s3 --lib minio` | 30 passed |
| `cargo test -p paladin-ai --features cli --lib onboarding` | 15 passed, 3 ignored (pre-existing network probes) |
| `cargo test -p paladin-ai --features cli --test cli -- run_export graph_export` | 15 passed |
| `cargo test -p paladin-ai --features web-server --lib run_api_wiring` | 70 passed |
| `cargo test -p paladin-ai --features notifications --lib config::setup` | 30 passed |
| `cargo test -p paladin-ai --features web-server --test v0_9_config_boot` | 9 passed |
| `cargo test -p paladin-ai --features web-server --test e2e_platform_api` | 1 passed |
| `cargo test -p paladin-ai-core --doc trigger`, `cargo test -p paladin-llm --doc provider_factory` | 2 and 6 passed |

Three refused connections to `api.openai.com` (the proxy answers 403) appeared during the `web-server` runs; they come from `run_api_wiring` tests that drive the real provider port with a dummy key (noted in 69-11), and the results are unaffected. `crates/doc-examples` built and its lib tests ran in the workspace runs, covering the 69-03 carried follow-up. `benches/config_benchmarks.rs` was not built or run: `--all-targets` was used only for clippy (which passed); tests used `--lib --bins --tests`.

## Requirements ticked in REQUIREMENTS.md

All nine are ticked, each after the gate above and with its evidence:

| Requirement | Plans | Evidence |
| ----------- | ----- | -------- |
| HYG-01 | 69-03 | mockito tests: key in header and absent from the URL, 302 not followed, errors and `Debug` carry neither (25 tests, plant-red for the redirect); manual credential review recorded in 69-03. Open: provider acceptance of the header (A1) |
| HYG-02 | 69-10, 69-11, 69-15 | `AllowanceConfig::resolve` refuses `${` on the final value (58 treasurer tests); every shipped config boots under the refusal (`shipped_config_boot_test`, 7 tests, planted placeholder fires) |
| HYG-03 | 69-10 | empty env value ignored before assignment, YAML secret survives (`empty_env_operator_webhook_secret_is_treated_as_absent`) |
| HYG-04 | 69-06, 69-11, 69-15, 69-16 | worker role boots deny-all (bin 39 tests, 401 on every `/v1` route), allowance still enforced (`run_api_wiring` 70 tests), `check-worker-secrets` OK in `make check-gates` and CI, proven red first. Open: manifests never rendered or applied (below) |
| HYG-05 | 69-03 | `s3_error_code` whole-token check (30 minio tests, 7 red then green) |
| HYG-06 | 69-05 | pure `validation_summary` plus four unit tests (15 onboarding tests with `--features cli`) |
| HYG-07 | 69-01, 69-02, 69-07..69-14, 69-16 | `check-env-mutation` STATUS OK, 0 mutations, 2 reasoned allowlist entries (`RUST_BACKTRACE`, `NO_COLOR`; D-10 allows a reasoned allowlist), in `make check-gates` and CI; 33 impls read the injected lookup; the round-trip test loads through `Settings::new_with` with an empty map (D-12) |
| HYG-08 | 69-05 | `.devcontainer/Dockerfile.dev` installs `--locked --version 1.1.7 cargo-release`, equal to `release.toml` |
| HYG-09 | 69-04, 69-05, 69-09 | no `TODO` remains in `trigger.rs`, `service_runner.rs` or `council_service.rs`; trigger stubs are typed refusals (20 trigger tests, 103 orchestration tests), notifications opt-in is a typed refusal (30 setup tests with the feature) |

No requirement was left unticked. Two are ticked with an explicit caveat on evidence that the environment could not produce: HYG-01 (A1) and HYG-04 (no cluster render). If the owner reads either requirement as including that evidence, it should be unticked until the evidence exists.

## Deviations from Plan

**1. [Minor] 12.8 items start at 36, not 35.** The plan said "35 onward"; item 35 was already used by the `Embedding` constructor line, so the new items are 36 to 44. Row ids continued from M-B-86 as planned.

**2. [Minor] Ten 12.1 rows, not nine.** The plan listed nine; the 69-10 non-Unicode cadence edge is a user-visible boot behaviour, so it has its own row (M-B-96), and the HYG-07 `RUST_LOG` row is M-B-95. The twelve 12.2 rows cover every additive item the plan named plus `validate_from`, `build_cadence_with_env`, `SystemLogAdapter*::from_lookup` and the `render_*_with_env` pair.

**3. [Minor] Baseline diff has no removed `apply_env_overrides` line.** The plan allowed removal of lines that became provided; the methods remain listed per impl, so only additions appear.

**4. [Rule 3 - Blocking] Verification commands.** `cargo test --workspace --tests` was run with `--no-fail-fast`, and the feature-gated commands above were added because the plan's filtered commands would pass vacuously without their features (the trap found in 69-03, 69-05, 69-06 and 69-13).

**5. [Correction to a carried item] FA-69-05-a locations.** The carried note said `Makefile:101`; the code shows the `cargo-release` mentions are the hint text at `Makefile:707` and three install lines in `docs/src/appendix/release-automation.md` (lines 56, 160) and `docs/src/contributing/development-setup.md` (line 660). Each uses `--locked` but names no version.

`69-VALIDATION.md` was not modified: its sign-off and `nyquist_compliant` frontmatter belong to the validate-phase step, and its manual row for A1 stays open.

## Open items (recorded, not resolved)

- **A1 unconfirmed:** whether News API accepts `X-Api-Key` could not be checked (newsapi.org is blocked by the proxy). The manual row in `69-VALIDATION.md` stays open; if the provider rejected the header, a fetch fails with an HTTP error and never leaks the key. M-B-87 and 12.8 item 36 tell operators to confirm one live fetch.
- **Kubernetes never rendered or applied:** no `kubectl`, `helm` or `kustomize` here, and the manifests are plain YAML. The worker-secrets claim rests on the gate's structural parse (`make check-worker-secrets`, 2 manifests, 0 findings, proven red on planted defects). The upgrade order in M-B-90 was reasoned, not run on a cluster.
- **CI workflow edits from 69-16 not executed:** the two new CI steps were checked by the workflow guards (`check-workflow-triggers`, `check-workflow-suppressions`) and a YAML parse inside `make check-gates` and `make test-shell-guards`, but no workflow run exists.
- **FA-69-09-a (owner decision):** `Settings::default()` carries `Some(NotificationConfig::default())` with `enabled: true`, which now counts as an opt-in, so a programmatic default `Settings` is refused under `setup_and_run` in `notifications`-feature builds. M-B-94 documents it; the default was not changed. Decided 2026-12-22 as D-22, implemented by 69-19.
- **FA-69-05-a:** `cargo-release` is still installed without a version in the places listed in deviation 5.
- **`#[serial]` left in place:** `v0_10_config_resolves_treasurer_inert` and `example_config_treasurer_block_round_trips_to_default` in `src/config/treasurer.rs`. The first calls `Settings::load_from_file`, which reads the process environment, and the second loads `config.example.yml` by relative path; I did not show either independent of process-global state, so neither was changed. The 10 other `#[serial]` attributes (`log_sink.rs`, `telemetry/mod.rs`) guard the `log` crate's single logger slot, not the environment.
- **Not built or run:** `benches/config_benchmarks.rs` (needs the gitignored `config.yml`), workspace-wide doc tests (only the touched ones ran), `make test-all` and the Docker integration targets.

## Known Stubs

None added. The two stubs this phase targeted (trigger payload and cooldown, notification channel bridge) are typed refusals by owner decision; payload matching, cooldown tracking and the channel bridge are deferred.

## Threat Flags

None. T-69-45 is mitigated in M-B-90 (create Secret, roll image, then re-apply the Deployment, with the failure mode of each wrong order named); T-69-46: one baseline refresh, every line traced to a plan above; T-69-47: `make security` passed with a freshly fetched advisory database; T-69-SC: no package added.

## Self-Check: PASSED

- MIGRATION.md (`grep -cE '^\| M-B-(8[7-9]|9[0-9]) \|'` prints 10, `PALADIN_SERVER_ROLE` 4 times, `paladin-worker-secrets` 3 times), CHANGELOG.md, `.project/current-exports.txt`, REQUIREMENTS.md and this SUMMARY exist and carry the changes.
- Every `HYG-01` to `HYG-09` id appears in MIGRATION.md or CHANGELOG.md.
- Commits de8db761 and 1463b951 exist on the branch.
