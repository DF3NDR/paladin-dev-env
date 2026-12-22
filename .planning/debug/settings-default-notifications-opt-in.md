---
status: diagnosed
trigger: "Owner decision FA-69-09-a (code review WR-02) is now made: change `Settings::default()` so it carries `notifications: None` instead of `Some(NotificationConfig::default())` (which has `enabled: true`). Today a programmatic default `Settings` counts as an explicit notifications opt-in and is refused with `NotificationSetupError::ChannelAdaptersNotWired` under `setup_and_run`/`run_services` in a `notifications`-feature build, contradicting the documented \"no block, no opt-in, keeps booting\" contract."
created: 2026-12-22T18:52:14Z
updated: 2026-12-22T19:18:00Z
goal: find_root_cause_only
symptoms_prefilled: true
---

## Current Focus
<!-- OVERWRITE on each update - reflects NOW -->

bug_class: Bohrbug (deterministic; pure function of Settings value + env lookup)
hypothesis: Settings::default() is refused because two facts meet - (a) the pre-existing Default impl sets notifications Some(NotificationConfig::default()) whose enabled is true (settings.rs:661-662, notifications.rs:32), and (b) the 69-09 predicate notifications_opted_in keys on "Some AND enabled" (service_runner.rs:668-674), which cannot tell a block written in a file from a programmatic default.
test: static trace of init_notification_service_with for Settings::default() with an empty lookup; then enumerate every consumer/test/doc that depends on the Some default
expecting: get_notification_config_from -> enabled true; notifications_opted_in -> true; line 598-600 returns Err(ChannelAdaptersNotWired)
result: CONFIRMED by reading (no build run). The existing passing test explicit_enabled_block_is_refused_with_the_typed_error exercises a value equal to Settings::default().
next_action: None for this session (goal find_root_cause_only). A fix plan would - (1) write the red tests naming Settings::default() under cfg(feature = "notifications"); (2) change settings.rs:662 to None; (3) edit MIGRATION.md:56 and :211 and CHANGELOG.md:80; (4) decide separately on WR-02 first half (hoist the opt-in check above the first adapter in run_services) and on the two vacuous setup::tests.

## Symptoms
<!-- Written during gathering, then IMMUTABLE -->

expected: Settings::default() is not a notifications opt-in: it carries notifications None, so a programmatic default Settings boots under setup_and_run in a notifications-feature build.
actual: User reported: Change the default to `notifications: None`. Currently `Settings::default()` sets `notifications: Some(NotificationConfig::default())` (around src/config/settings.rs:662) and `notifications_opted_in` (src/config/setup/service_runner.rs, around :591-600 and :665-673) returns true for it.
errors: NotificationSetupError::ChannelAdaptersNotWired for Settings::default() in a notifications build.
reproduction: Test 4 in UAT. See .planning/phases/69-credential-config-hygiene/69-REVIEW.md (WR-02) and MIGRATION.md row M-B-94.
started: Introduced by phase 69 plan 69-09; left as an open owner decision, now decided.

## Eliminated
<!-- APPEND only - prevents re-investigating -->

- hypothesis: (config) a shipped config file or deployment env sets a notifications block or APP_NOTIFICATIONS_ENABLED=true, so the refusal comes from configuration rather than the Default impl
  evidence: No YAML/TOML in the tree (config.example.yml, tests/fixtures, k8s, docker, examples/cli_configs) has a `notifications` key; APP_NOTIFICATIONS_ENABLED appears only in src/config/notifications.rs and service_runner.rs. main.rs loads from a file (Settings::load_from_file), which yields None without a block.
  timestamp: 2026-12-22T19:02:00Z

- hypothesis: (code, other consumer) some other reader needs Settings::default().notifications to be Some, so None would break it
  evidence: Exactly four raw reads of the field exist (settings.rs:114 Debug, :277 getter with unwrap_or_default, :818 a test reading its own explicit Some, service_runner.rs:670 the predicate). get_notification_config_from returns the same NotificationConfig for None as for Some(default).
  timestamp: 2026-12-22T19:04:00Z

- hypothesis: (gates) the changed Default value trips `make api-surface` or the semver gate
  evidence: Both run with default features (notifications not compiled) and compare signatures only; the baseline line is `pub fn paladin::config::settings::Settings::default() -> Self`.
  timestamp: 2026-12-22T19:12:00Z

## Evidence
<!-- APPEND only - facts discovered -->

- timestamp: 2026-12-22T18:52:14Z
  checked: Phase 0 knowledge base (.planning/debug/knowledge-base.md, MemPalace)
  found: No knowledge-base.md exists; .planning/debug/resolved/ holds three unrelated LLM-adapter sessions (kimi-fallback-profile-stale, openai-max-completion-tokens, vendor-token-usage-fidelity). No prior pattern for notifications / Settings::default.
  implication: No known-pattern candidate; proceed with open investigation.

- timestamp: 2026-12-22T18:58:00Z
  checked: src/config/settings.rs (Settings struct :38-96, Default impl :639-682, getters :264-280)
  found: Field is `#[cfg(feature = "notifications")] pub notifications: Option<NotificationConfig>` (:50-51), no serde default, no skip_serializing_if. Default impl sets `#[cfg(feature = "notifications")] notifications: Some(NotificationConfig::default()),` at :661-662. `get_notification_config_from` (:276-280) is `self.notifications.clone().unwrap_or_default()` then `apply_env_overrides_from(env)`.
  implication: This is the single production site of the default. The getter already falls back to NotificationConfig::default() for None, so the resolved config (enabled true, email/system Some, max_retries 3) is byte-identical whether the field is Some(default) or None. Only code that reads the raw field distinguishes them.

- timestamp: 2026-12-22T18:58:30Z
  checked: src/config/notifications.rs
  found: `NotificationConfig::default()` has `enabled: true` (:32), `email: Some(EmailAdapterConfig::default())`, `system: Some(SystemAdapterConfig::default())`. Test `default_stays_enabled` (:89-92) pins enabled true.
  implication: NotificationConfig::default() is NOT what the owner asked to change; it stays enabled. Only Settings::default().notifications changes.

- timestamp: 2026-12-22T18:59:00Z
  checked: src/config/setup/service_runner.rs (run_services :81-207, init_notification_service_with :590-628, NotificationSetupError :646-659, notifications_opted_in :667-674, tests :975-1140)
  found: Predicate is `settings.notifications.as_ref().is_some_and(|n| n.enabled)` overridden by a parsable APP_NOTIFICATIONS_ENABLED (:668-674). Refusal is `if notification_config.enabled && notifications_opted_in(config, env) { return Err(Box::new(NotificationSetupError::ChannelAdaptersNotWired)); }` (:598-600). For Settings::default() + empty lookup: resolved enabled = true, predicate = true -> Err.
  implication: Hypothesis confirmed by direct read: the raw-field read in the predicate is the only place where Some(default) differs from None, and it is exactly the opt-in test.

- timestamp: 2026-12-22T18:59:30Z
  checked: git history (git show b7e0c556, b7e0c556^)
  found: `notifications: Some(NotificationConfig::default())` at settings.rs:662 predates phase 69 (present in b7e0c556^). Before 69-09 init_notification_service had no refusal: it always returned Ok and logged "Notification service configured (adapter registration pending)". Commit b7e0c556 (fix(69-09)) added the refusal and the predicate.
  implication: The defect is an interaction: an old default value met a new predicate. 69-09 is the introducing commit; the default is the decided fix site.

- timestamp: 2026-12-22T19:00:00Z
  checked: every Rust consumer - rg for get_notification_config|NotificationConfig|\.notifications|notifications: across src, tests, examples, benches, crates
  found: Raw-field readers of Settings.notifications are exactly four: settings.rs:114 (Debug), settings.rs:277 (getter, unwrap_or_default), service_runner.rs:669-672 (predicate), settings.rs:816-823 (test reading its own explicit Some). Struct-literal writers: settings.rs:662 (Default), settings.rs:809 (test, explicit Some), service_runner.rs:984 (test helper settings_with, explicit), user_config.rs:268 (test helper create_test_settings, explicit Some(default), never passed to notification setup). get_notification_config/_from has one caller: service_runner.rs:596. No hit in tests/, examples/, benches/, crates/* (tests/integration/notification_system_integration_test.rs:239 uses NotificationConfig::default() directly, not Settings). No shipped YAML/TOML has a notifications block.
  implication: Blast radius in code is narrow. Nothing depends on Settings::default().notifications being Some except the opt-in predicate itself.

- timestamp: 2026-12-22T19:06:00Z
  checked: existing tests in service_runner.rs `notification_opt_in` (:975-1140), notifications.rs tests, settings.rs tests
  found: Helper `settings_with(Some(true))` builds `Settings { notifications: Some(NotificationConfig { enabled: true, ..NotificationConfig::default() }), ..Settings::default() }`, which is field-for-field equal to today's `Settings::default()` in a notifications build. `explicit_enabled_block_is_refused_with_the_typed_error` (:1071-1075) asserts that value is refused. No test names `Settings::default()` directly against the predicate or the init seam. Every `settings_with(..)` call sets the field explicitly (None / Some(true) / Some(false)). `the_default_notification_config_stays_enabled` (:1121-1124) and `notifications.rs::default_stays_enabled` (:89-92) pin NotificationConfig::default().enabled == true. `settings_debug_names_every_serialized_field` (settings.rs:837-851) compares JSON keys to pretty-Debug lines of Settings::default(): with None the key serialises as null and Debug prints `    notifications: None,`, so it still passes.
  implication: (1) The symptom is already demonstrated by a passing test on an equal value, so no build was needed to reproduce. (2) No existing test has to change: none pins "Settings::default() is refused" or "Settings::default().notifications is Some". (3) The new regression test must name `Settings::default()` itself, because the `settings_with(None)` tests would stay green if line 662 were reverted.

- timestamp: 2026-12-22T19:08:00Z
  checked: src/config/setup/mod.rs tests + run_services order + sqlx-sqlite 0.9.1 source (options/mod.rs:201, options/parse.rs:44-55)
  found: `test_setup_and_run_with_default_config` and `test_setup_and_run_config_wrapping` call `setup_and_run(Settings::default())` and assert `result.is_err() || result.is_ok()` (a tautology). run_services step 1 is `SqliteStore::new("sqlite:database.db")` (:88, :209-213); sqlx's `create_if_missing` defaults to false and only `mode=rwc` sets it, so a missing file is an error. No `database.db` is tracked or present in the repo root, and it is not gitignored. On success run_services ends in `wait_for_shutdown()` (:204), which blocks until SIGINT/SIGTERM.
  implication: In a clean tree both tests fail at step 1 in every feature set and never reach notification setup, before and after the change. If a `database.db` exists in the working directory and the build is `--no-default-features --features notifications` (or Redis and MinIO answer in an all-features build), today the refusal ends the test quickly; with the default changed to None the call proceeds through user-service init and the scheduler to `wait_for_shutdown()` and the test never returns. That was also the behaviour before commit b7e0c556. Static reading only; not executed. So the UAT truth "boots under setup_and_run" cannot be asserted by a hermetic test at the setup_and_run level; the testable seam is `init_notification_service_with` and `notifications_opted_in`.

- timestamp: 2026-12-22T19:10:00Z
  checked: CI feature legs (.github/workflows/feature-flags.yml:36-133, ci.yml:510-514)
  found: `Build & Test (notifications)` runs `cargo test --workspace --lib --no-default-features --features notifications`; `all-features` and `full` legs also compile `notifications`. `Unit Tests` runs default features (notifications off). Default features are `llm-openai, llm-anthropic, llm-deepseek` (Cargo.toml:526); `notifications` is in `full` (:601).
  implication: New `#[cfg(feature = "notifications")]` tests run in three required CI legs. Local command from 69-VALIDATION row 69-09-T1: `cargo test -p paladin-ai --features notifications --lib --offline -- config::setup config::notifications` (add `config::settings` for a Default test placed there).

- timestamp: 2026-12-22T19:12:00Z
  checked: API surface and semver gate inputs (Makefile:472-480, scripts/extract-public-api.sh:67, .project/current-exports.txt, scripts/check-semver.sh header)
  found: `make api-surface` runs `cargo public-api --simplified` with no feature flags (default features, so the `notifications` field and `NotificationSetupError` are not compiled); the baseline holds only `impl core::default::Default for paladin::config::settings::Settings` and `pub fn ...Settings::default() -> Self` (lines 5766-5767, 7419-7420), no NotificationConfig or NotificationSetupError line. `check-semver.sh` runs `cargo semver-checks check-release --default-features --baseline-version 0.11.1 --release-type patch`, which reads rustdoc JSON (signatures).
  implication: Neither gate sees this change: it alters a returned value, not a signature, and only in a feature neither gate compiles. No `make api-surface-update`, no semver allowlist entry, no 12.2 row. It is still a user-visible behaviour change against published 0.11.1 for notifications-feature embedders (Settings::default().notifications was Some), so it belongs in MIGRATION 12.1 and the CHANGELOG.

- timestamp: 2026-12-22T19:14:00Z
  checked: docs and registers (MIGRATION.md, CHANGELOG.md, docs/src, README, config.example.yml, k8s, crates/*/CHANGELOG.md, scripts/tests that parse MIGRATION.md)
  found: The open-decision wording lives in exactly three user-facing places: MIGRATION.md:56 (M-B-94 row: "Known edge, an open owner decision (FA-69-09-a)" sentence, the who-is-affected cell "embedders that start from `Settings::default()`", and the mitigation cell "An embedder starting from `Settings::default()` sets `notifications` to `None` or `enabled: false`"), MIGRATION.md:211 (12.8 item 42: "make an embedder that starts from `Settings::default()` set `notifications` to `None`"), CHANGELOG.md:80 ([Unreleased] > Changed: "A programmatic `Settings::default()` counts as an explicit opt-in, an open owner decision"). MIGRATION.md:116 (12.2 N row for NotificationSetupError), MIGRATION.md:156 (12.5 bullet) and CHANGELOG.md:33 do not mention Settings::default() and stay true. docs/src has no page stating the opt-in rule. No script or test keys on M-B ids, checklist numbers or this wording (check-migration-allowlist.sh reads the 12.2 Y rows only). Planning records of the open decision: 69-09-PLAN.md:193-198, 69-09-SUMMARY.md:120, 69-17-SUMMARY.md:183, 69-VERIFICATION.md:20-22 and :108, 69-UAT.md test 4 and gap G-69-4, STATE.md 69-09 decision line. deferred-items.md has no entry for it (only 69-02 and 69-07 items).
  implication: Three user-facing edits plus the planning close-out. M-B-94 line 56 also says the refusal happens "before any service is built", which the code contradicts (see next entry).

- timestamp: 2026-12-22T19:16:00Z
  checked: WR-02 first half - run_services order at HEAD (service_runner.rs:81-207), git log for the file, MessageService::start (crates/paladin-core/src/base/service/message_service.rs:202-212, :460-467), todos/pending
  found: Order is init_database (:88, runs migrations) -> SystemLogAdapter (:92) -> Redis adapter + health check (:99-124) -> MinIO adapter + health check (:127-143) -> MessageService start (:146-154) -> EventService (:157-164) -> notification setup (:167-173). No opt-in check precedes any of these and the `?` at :170 returns with no `shutdown()`. The last commit touching the file is b7e0c556 (69-09), before the review. `MessageService::start` spawns `worker_threads` tasks that each sleep one second and exit. No pending todo names WR-02.
  implication: WR-02 first half is still open and was not fixed in phase 69. Its practical effect is side effects before a refusal knowable from Settings alone (database migrated, Redis and MinIO connections opened and health-checked); the message-service workers end on their own. Separate finding; changing the default does not touch it, and it keeps applying to a real explicit opt-in (file block or APP_NOTIFICATIONS_ENABLED=true).

## Resolution
<!-- OVERWRITE as understanding evolves -->

root_cause: >
  `Settings::default()` sets `notifications: Some(NotificationConfig::default())` (src/config/settings.rs:661-662)
  and `NotificationConfig::default().enabled` is `true` (src/config/notifications.rs:32). The 69-09 opt-in
  predicate `notifications_opted_in` (src/config/setup/service_runner.rs:667-674) defines "explicit opt-in" as
  "the field is Some and enabled", so it cannot tell a block an operator wrote from a programmatic default;
  `init_notification_service_with` (:598-600) then returns `NotificationSetupError::ChannelAdaptersNotWired`.
  The default value predates phase 69; commit b7e0c556 (69-09) added the predicate that turned it into a refusal.
candidate_causes:
  - "code: Default impl value at settings.rs:662 (confirmed; the decided fix site)"
  - "code: predicate keyed on Some+enabled at service_runner.rs:668-674 (confirmed contributing; left as is by the owner decision)"
  - "environment: the `notifications` cargo feature must be compiled in (necessary condition; part of `full`, not `default`)"
  - "config: a shipped notifications block or APP_NOTIFICATIONS_ENABLED=true (eliminated; none exists)"
and_gate: >
  yes - three conditions together: the `notifications` feature is compiled; the Settings value comes from
  `Settings::default()` (or `..Settings::default()` without overriding the field) rather than a loaded file;
  and the env lookup has no parsable `APP_NOTIFICATIONS_ENABLED=false`. To see it through `setup_and_run`
  the earlier steps must also pass (an openable `sqlite:database.db` in the working directory; Redis and MinIO
  reachable when those features are on).
fix: (not applied - diagnose only) Suggested direction - change settings.rs:662 to `notifications: None`; leave NotificationConfig::default() and the predicate unchanged; add tests naming Settings::default(); update MIGRATION M-B-94, 12.8 item 42 and CHANGELOG [Unreleased] > Changed.
verification: (not applied - diagnose only)
files_changed: []
specialist_hint: rust
