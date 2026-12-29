# Phase 69 deferred items

Out-of-scope discoveries logged by executors. Not fixed by the plan that found them.

## From 69-02

- **check-key-shapes red at HEAD (found 2026-12-16).** `scripts/check-key-shapes.sh` reports
  `KEY_SHAPE: .planning/phases/69-credential-config-hygiene/69-03-PLAN.md:146: aws-access-key-id`.
  Plan 69-03's committed text (phase planning commit 9e67b407) quotes the AWS documentation
  placeholder access-key id literally. Effect: `tests/scripts/check-key-shapes_test.sh` fails its
  real-tree assertion, so `make test-shell-guards` exits 1 and stops before the guards that sort
  after `check-key-shapes`; `make check-gates` would fail on the same line. Fix: reword that line in
  69-03-PLAN.md so it does not contain the literal (or add a reasoned allowlist entry), preferably
  before or inside plan 69-03.

## From 69-07

- **Provider-credential writes in agent_runtime.rs tests (10 calls, 4 tests).**
  `build_chain_with_model_fallback_builds_paced_and_unpaced`, `resolve_chain_builds_ports_in_configured_order`,
  `config_holds_no_credential` and `build_chain_uses_the_documented_fixed_order` still `set_var`/`remove_var`
  `OPENAI_API_KEY` (and `DEEPSEEK_API_KEY`) under `#[serial]`. They are not overlay tests: they exercise
  `ModelFallbackConfig::resolve_chain`, which calls `LlmProviderFactory::create` (crates/paladin-llm), and that
  method reads the process environment with no injected lookup (`create_from_config_with_env` is `pub(crate)`).
  Removing them needs a public lookup-taking factory entry point in paladin-llm, which is outside plan 69-07's
  four files. Suggested fix: add `LlmProviderFactory::create_with_env(name, EnvLookup)` (additive) and thread an
  `EnvLookup` through `resolve_chain`/`build_chain`, then feed these tests a map. The plan's "zero set_var in
  agent_runtime.rs" acceptance is therefore 10, not 0.

## From 69-18

- **Yanked `pin-project-lite` 0.2.17 in `Cargo.lock` (seen 2026-12-22).** `make security` exits 0 but
  `cargo deny` prints `warning[yanked]` for it (pulled in through `tracing`, among others). Plan 69-18
  did not touch `Cargo.lock`. Suggested fix: `cargo update -p pin-project-lite` in its own change.

## From 69-20

- **WR-05: the notification messages recommend settings that do not work (69-REVIEW.md). Open, not
  fixed.** It has two halves. (1) The `run_services` warning says "set notifications.enabled: false
  to silence this", but `NotificationConfig` has no `#[serde(default)]`, so `max_retries`,
  `retry_delay_seconds` and `enable_delivery_tracking` are required, and the block
  `notifications: { enabled: false }` fails to load with `missing field`. (2) When the opt-in comes
  from `APP_NOTIFICATIONS_ENABLED=true`, the refusal says to set `enabled: false` or remove the
  block; neither works, because the variable wins over the file, and the message never names it.
  The review's suggested fix: add `#[serde(default)]` to `NotificationConfig` with a load test for
  `notifications: { enabled: false }`, say in the docs that a block without `enabled` then defaults
  to `true` and is refused, and name the variable in both messages. It needs an owner decision,
  because it changes how configuration loads (its own MIGRATION row and CHANGELOG entry).

- **Two `APP_*` names that differ only in case. Open, not fixed.** With both `APP_LLM_TYPE` and
  `app_llm_type` set, which one wins is random per load since 69-01, because the variables pass
  through a hash map (measured while planning 69-20). In 0.11.1 the later one in environment order
  won.

- **A value of the wrong type is quoted by the `config` crate. Open, not fixed.** A word in
  `APP_MAX_FILE_SIZE`, for example, makes the crate quote that value in its error, in 0.11.1 too.
  No credential field can trigger it when the variable is named correctly, because `llm_api_key`
  is a string, but a key put in a wrongly named variable would be shown.
