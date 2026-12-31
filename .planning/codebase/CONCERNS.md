---
last_mapped_commit: 948302af0fbc6667cfa49b163086db621044cfaa
---
# Codebase Concerns

**Analysis Date:** 2026-12-26
**Corrected:** 2026-12-27, plan 70-14; 2026-12-31, plan 70.1-11 (`.env` entries and dependency counts)

The workspace uses Rust edition 2024 (`.planning/decisions/0009-workspace-rust-edition-2024.md`).
The one coverage figure is the 82% workspace line floor (`.planning/decisions/0006-coverage-gate.md`),
measured with cargo-llvm-cov; see `docs/src/contributing/testing-guide.md`. Coverage upload is
configured in `.github/workflows/ci.yml` and described in the testing guide.

No static taint analysis of first-party Rust gates a merge. CodeQL (`.github/workflows/codeql.yml`) is
advisory only. Manual review per `.github/instructions/security.instructions.md` is the primary control
for credential-handling code.

## Tech Debt

**`unwrap()`/`expect()` on locks in production paths:**
- Issue: Lock guards are taken with `.unwrap()` or `.expect()`, so one panic while a lock is held poisons it and every later caller panics. No workspace lint denies `unwrap_used`.
- Files: `src/infrastructure/resilience/circuit_breaker.rs`, `src/application/services/herald/herald_registry.rs`, `src/application/services/paladin/prompt_generation_service.rs`, `crates/paladin-memory/src/sanctum/in_memory_adapter.rs`
- Impact: A single panic turns into a persistent failure of the breaker, formatter registry, prompt cache or in-memory Sanctum.
- Fix approach: Recover with `unwrap_or_else(PoisonError::into_inner)` where the data stays consistent, or return a typed error. New code must not add lock unwraps.

**Very large source files:**
- Issue: Several files are thousands of lines long (line counts include inline tests): `crates/paladin-battalion/src/engine/superstep.rs` (16,071), `crates/paladin-battalion/src/engine/mod.rs` (14,332), `src/application/services/paladin/paladin_execution_service.rs` (11,327), `crates/paladin-battalion/src/engine/graph.rs` (7,004), `src/infrastructure/web/run_api_wiring.rs` (5,477), `src/application/services/paladin/paladin_builder.rs` (3,684), `src/application/services/orchestration/mod.rs` (1,993).
- Impact: Slow review, merge conflicts, and line anchors that move often.
- Fix approach: Extract cohesive submodules (retry, execution loop, memory handling, wiring per store) when touching these files. Put new behaviour in a new module.

**Frequent `.clone()` in the facade crate:**
- Issue: Non-test code under `src/` holds several hundred `.clone()` calls (a text count; many are cheap `Arc` clones). No profile shows which are on a hot path.
- Files: `src/application/`, `src/infrastructure/`
- Impact: Possible avoidable allocation; unmeasured.
- Fix approach: Profile before changing. Borrow in new code.

**Media metadata is a placeholder:**
- Issue: Video, audio and image duration and dimension readers always return `None`, and the content is recorded with duration 0 or dimensions (0, 0).
- Files: `crates/paladin-content/src/adapters/input/file_content_fetcher.rs`
- Impact: A media file is accepted and yields zero metadata with no warning to the caller.
- Fix approach: Choose a media library and implement the three readers, or make the metadata fields optional, or return an error for media types.

**Notification delivery is not wired:**
- Issue: The `NotificationDeliveryPort` adapters are not bridged to `NotificationChannelHandler`. An explicit opt-in is refused at startup with `NotificationSetupError::ChannelAdaptersNotWired`.
- Files: `src/config/setup/service_runner.rs`, `src/application/services/notification_orchestrator/mod.rs`
- Impact: The service runner cannot deliver email, push or system notifications.
- Fix approach: Add adapter wrappers implementing `NotificationChannelHandler` and register them at startup, then remove the refusal.

**Trigger payload conditions and cooldowns are unimplemented:**
- Issue: `TriggerCondition` declares both, and a trigger carrying either is refused.
- Files: `crates/paladin-core/src/platform/container/trigger.rs`
- Impact: Those filters cannot be used.
- Fix approach: Implement JSONPath matching and last-execution tracking, or remove the fields in a breaking release.

**Stale planning bookkeeping:**
- Issue: `.planning/todos/pending/` still holds items whose work is in the tree (for example the News API key header, the webhook secret refusal, the worker Secret split, the `Cancelled` eval status and the dependency upgrades). Check the tree before acting on a pending todo.
- Files: `.planning/todos/pending/`, `.planning/REQUIREMENTS.md`
- Impact: Fixed problems read as open. Requirement SHIP-11 (close or re-home every pending todo) is unchecked.
- Fix approach: Move resolved todos out of `pending/` and give the rest an owner.

**Unticked sign-off boxes:**
- Issue: Section 11 sign-off boxes and the `v0.10.0` tag box are maintainer ticks still outstanding (SHIP-12).
- Files: `.project/v0.10.0/09-program-acceptance-audit.md`
- Impact: The release record looks incomplete.
- Fix approach: The maintainer ticks or annotates them. An agent does not.

## Known Bugs

**Four CLI service tests always panic:**
- Symptoms: `test_redis_service_reachable`, `test_setup_check_redis_connection`, `test_all_services_health_check` and `test_service_unavailable_detection` fail whatever is running.
- Files: `tests/integration/cli_real_services_test.rs`
- Trigger: `service_available` parses `localhost:<port>` as a socket address, which fails for a host name. The tests are `#[ignore]`d.
- Workaround: None. Fix with `ToSocketAddrs`.

**The CI Redis integration step selects no test:**
- Symptoms: The step passes without running anything.
- Files: `.github/workflows/ci.yml` (job `integration-tests`, filter `redis_queue_integration_tests` with `--ignored`), `tests/integration/redis_queue_integration_test.rs` (module `queue_integration_tests`, tests not ignored)
- Trigger: Every run of the job. `scripts/run_integration_tests.sh` (behind `make test-integration`) passes the same filter with `--ignored`, so its Redis step selects none of those tests either.
- Workaround: Run `cargo test queue_integration_tests` against a live Redis.

**`setup-check` passes a failing `rustc`:**
- Symptoms: A `rustc` that starts and exits non-zero shows a passing toolchain row with an empty version.
- Files: `src/application/cli/commands/setup_check.rs` (`check_rust_version` ignores the exit status), `docs/src/appendix/cli-setup-check.md` (states the behaviour)
- Trigger: A broken toolchain shim on `PATH`.
- Workaround: Run `rustc --version` directly.

**A NUL byte in `.env` crashes the debug builds of `paladin` and `paladin-server`:**
- Symptoms: The binary panics at start, and the panic message prints the variable's name and value.
- Files: `src/main.rs`, `src/bin/paladin-server.rs`
- Trigger: A debug build whose `.env`, in the working directory or a parent, holds a NUL byte in a variable that is not already set. Release builds do not read the file. `paladin-cli` refuses such a file (`src/application/cli/env_file.rs`).
- Workaround: Remove the NUL byte, and treat a value that was printed to a shared log as exposed.

**`--quiet` and the global `--verbose` are discarded:**
- Symptoms: Global `--quiet` changes nothing.
- Files: `src/bin/paladin-cli.rs` (`let _quiet`, `let _verbose`)
- Trigger: Any command with the flag.
- Workaround: None. See `.planning/todos/pending/2026-12-24-paladin-cli-quiet-flag-is-ignored.md`.

**Worker manifests cannot boot as shipped:**
- Symptoms: The worker refuses to start.
- Files: `Dockerfile.server` (builds `web-server` only), `k8s/server/worker-deployment.yaml` (needs `storage-postgres` and `redis-queue`, sets no waypoint store), `k8s/README.md` (Redis URL names `redis`; the Service in `k8s/redis.yaml` is `paladin-redis`)
- Trigger: Following the README for worker replicas.
- Workaround: Build with `web-server,storage-postgres,redis-queue`, set the waypoint store variables, and use `paladin-redis`. See `.planning/todos/pending/2026-12-24-server-image-and-worker-manifest-cannot-boot-as-shipped.md`.

**The API deployment passes the Redis password under a name the application does not read:**
- Symptoms: `k8s/deployment.yaml` sets `REDIS_PASSWORD` and no `APP_REDIS_HOST`. The queue settings read `APP_REDIS_PASSWORD` and `APP_REDIS_HOST`.
- Files: `k8s/deployment.yaml`, `src/config/queue.rs`
- Trigger: Replacing the manifest's placeholder command with the application. Nothing consumes either variable today.
- Workaround: Name the container variable `APP_REDIS_PASSWORD` and set `APP_REDIS_HOST`.

**CLI surface and examples disagree:**
- Symptoms: Documented or printed commands are rejected or unimplemented. `battalion run` has no `-i` and requires `--type`; `muster` prints a follow-up without `--type`; Campaign and Chain of Command return "not yet implemented"; `maneuver execute` does not exist; `paladin-cli features` prints links to missing pages; some example and documented YAML does not match the agent schema.
- Files: `src/application/cli/commands/battalion.rs`, `src/application/cli/commands/muster.rs`, `src/application/cli/commands/features.rs`, `src/application/cli/templates/battalion_template.rs`, `examples/README.md`, `examples/cli_configs/paladin_with_rag.yaml`, `docs/src/appendix/cli-configuration.md`
- Trigger: Copying the text. Full list in `.planning/phases/70-ci-evidence-documentation-currency/deferred-items.md`.
- Workaround: Use `--help`.

**`JsonHerald` omits a Battalion's final output:**
- Symptoms: The ignored test `test_herald_pipeline_with_consolidated_types` fails. Whether the formatter or the assertion is wrong is undecided.
- Files: `crates/paladin-herald/src/json_herald.rs`
- Trigger: Formatting a Battalion result as JSON.
- Workaround: Read the output from the result struct.

## Security Considerations

**No merge-gating Rust SAST:**
- Risk: An injection or credential leak in first-party code reaches `main` unflagged.
- Files: `.github/workflows/codeql.yml`, `CODEQL-DISMISSALS.md`
- Current mitigation: Manual review, `clippy`, `cargo-audit`, `cargo-deny`, `scripts/check-key-shapes.sh`.
- Recommendations: Apply the manual checklist to every change touching a key or external response body. Re-test CodeQL with `fixtures/codeql-probe/` on a new release.

**Governed dependency exceptions:**
- Risk: 12 suppressed advisories: path traversal in `tokio-tar` (test graph), stack overflow in `lopdf` (content processing), two `quick-xml` denial-of-service advisories (S3 path), and eight unmaintained crates including `chrono` and `chrono-tz`.
- Files: `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml`
- Current mitigation: Each row has an owner, review date and compensating control, checked by `scripts/check-advisory-register.sh`. The earliest review date is 2027-03-01 (`paste`); CI fails once a date passes.
- Recommendations: Retire before re-dating: move `testcontainers` to 0.25.1 or later, raise `rust-s3` and `pdf-extract`.

**CodeQL dismissal review dates:**
- Risk: Five rows (alerts 40, 45, 46, 47, 49) lapse after 2027-03-31; the other 40 after 2027-06-30. The guard then turns CI red.
- Files: `CODEQL-DISMISSALS.md`, `scripts/check-codeql-dismissals.sh`
- Current mitigation: The guard checks dates and anchors. It does not compare with GitHub's live alert store.
- Recommendations: Re-triage before the dates. Reconcile with the `gh api` command in the register header.

**Qdrant cannot authenticate:**
- Risk: `QdrantSanctumAdapter` supplies no API key, so it works only against an unauthenticated cluster.
- Files: `crates/paladin-memory/src/sanctum/qdrant_adapter.rs`, `docs/src/appendix/sanctum-deployment.md`
- Current mitigation: The deployment page states it.
- Recommendations: Add an API key setting; keep Qdrant network-isolated until then.

**DNS rebinding against the webhook SSRF guard:**
- Risk: A hostname can resolve to a public address at check time and a private one at connect time.
- Files: `src/application/services/run/webhook/ssrf.rs`
- Current mitigation: Checks at write and send time; no redirects.
- Recommendations: Pin the resolved address with a custom resolver.

## Performance Bottlenecks

**Scheduled jobs run one after another:**
- Problem: `check_and_execute_jobs` awaits each due job inside the tick loop.
- Files: `src/application/services/orchestration/scheduler.rs`
- Cause: `execute_job` does not spawn.
- Improvement path: Spawn jobs with a bounded concurrency limit and record schedule lag.

**Orchestrator shared locks:**
- Problem: Workflows, results, sessions, task services and processors each sit behind one `RwLock<HashMap>`, and the scheduler behind a `Mutex`. No contention measurement exists.
- Files: `src/application/services/orchestration/mod.rs`
- Cause: Unsharded in-process state.
- Improvement path: Measure under load before sharding.

## Fragile Areas

**MCP server type is a free string:**
- Files: `src/application/cli/config/paladin_config.rs`, `src/application/cli/commands/arsenal.rs`
- Why fragile: `validate()` accepts `stdio`, `sse` and `streamable_http` from a list, and the CLI dispatches with a separate `match`. `sse` passes validation and is reported unsupported only at connect time.
- Safe modification: Introduce one enum used by both, or change the list and the `match` together.
- Test coverage: No test ties the accepted list to the dispatch arms.

**Documentation guards have bounded reach:**
- Files: `scripts/check-ignore-inventory.sh`, `scripts/check-cli-name.sh`, `scripts/check-doc-env.sh`, `scripts/check-doc-env.allowlist`, `scripts/check-version-strings.sh`, `scripts/check-codeql-dismissals.sh`
- Why fragile: A green run proves less than it may suggest.
  - The ignore-inventory guard matches (file, test) pairs in the testing guide's table. It cannot tell whether the "Needs" text is right.
  - The CLI-name guard finds bare `paladin <subcommand>` invocations. It does not validate the rest of a command line, and `tests/`, `CHANGELOG.md` and `MIGRATION.md` are out of scope.
  - The doc-env guard scans `README.md` and `docs/src` only, so `examples/`, crate READMEs and the `.devcontainer/` pages are unchecked. `.devcontainer/README.md`, `.devcontainer/QUICKSTART.md` and `.devcontainer/CI-CD.md` show unprefixed `MINIO_*` names that no product code reads.
  - On the pages it scans, the doc-env guard compares names, with these limits:
    - A literal under a `tests/` directory satisfies the testing guide only, but a literal in an inline `#[cfg(test)]` module, or in a `tests.rs` or `*_tests.rs` file under `src/`, still counts as a read.
    - A name assigned alone on its line, without an environment-style prefix or suffix, is taken for a shell variable and not checked.
    - A read by any one command satisfies every page, whatever purpose the page gives the name. `REDIS_URL`, which only `setup-check` reads, was offered as a queue setting until plan 70-12.
  - The version and feature guard does not match two Cargo TOML shapes, and does not report a real feature that a docs table omits. The crate-map tables in `docs/src/api-reference/crate-map.md` and `docs/src/architecture/crate-map.md` are incomplete.
  - The dismissal guard checks each row's `anchor` at `path:line`; line numbers quoted in prose are not parsed. Any edit above a dismissed statement needs the row updated.
- Safe modification: Run `make check-gates` after editing docs, ignored tests or dismissed code. New CI gates need their own step in `.github/workflows/ci.yml`.
- Test coverage: Shell harnesses under `tests/scripts/`.

**Retry-header precedence:**
- Files: `crates/paladin-llm/src/rate_limit_headers.rs`, `crates/paladin-ports/src/output/rate_limit_hints.rs`
- Why fragile: Paladin reads `Retry-After` before `retry-after-ms`, ignores `x-should-retry`, and falls back to reset headers, unlike OpenAI's guide. The header order affects every adapter.
- Safe modification: Decide per point; see `.planning/todos/pending/2026-12-24-openai-retry-header-precedence-and-should-retry.md`.
- Test coverage: Existing tests pin the current order.

## Scaling Limits

**In-memory orchestrator state:**
- Current capacity: Bounded by process memory; unmeasured.
- Limit: A restart loses workflows, results and sessions unless `with_workflow_repository` is used.
- Scaling path: Wire a `WorkflowRepositoryPort` in production and resume on start.

**`QueueService` is in-memory only:**
- Current capacity: Bounded by process memory.
- Limit: Queued items are lost on restart.
- Files: `src/application/services/queue_orchestrator/mod.rs`
- Scaling path: Use the durable Run queue (`src/config/run_queue.rs`, Redis backend) for work that must survive.

## Dependencies at Risk

**Two `reqwest` major versions:**
- Risk: 0.12 (workspace) and 0.13 (aliased `reqwest_mcp`, required by `rmcp`) are both locked, so an advisory may need two fixes.
- Impact: Larger build and two HTTP stacks to watch.
- Migration plan: Move the workspace to 0.13 so the alias can go. Files: `Cargo.toml`.

**Unmaintained `chrono`, `chrono-tz` and `serde_yaml`:**
- Risk: No upstream fixes. The bundled time zone data in `chrono-tz` goes stale.
- Impact: Cron time zone results in `crates/paladin-storage/src/cron.rs` can drift from current rules.
- Migration plan: Triggers and review dates are in `SECURITY-EXCEPTIONS.md`.

## Missing Critical Features

**No bare-host coverage run has completed:**
- Problem: The maintainer walked the path on their own Linux host on 2026-12-26, on commit `c3621020`. `make services-up` cannot serve `make coverage`. With `redis-test` and `rustfs-test` up, the run found both services and stopped at two tests of `crates/paladin-storage/tests/sqlite_writer_contract.rs` with "database is locked", so no coverage figure was obtained. The cause is not established. Full record: `.planning/phases/70-ci-evidence-documentation-currency/70-CI-EVIDENCE.md`, "Bare-host coverage walk (CIREL-12)".
- Blocks: Showing that a contributor without the devcontainer can reproduce CI's figure.
- Files: `scripts/coverage.sh`, `crates/paladin-storage/tests/sqlite_writer_contract.rs`, `docs/src/contributing/testing-guide.md`, `.planning/todos/pending/2026-12-26-bare-host-coverage-run-has-never-completed.md`

**Release not yet cut:**
- Problem: The rehearsal tag, the 12-crate publish and the lockstep `0.12.0` bump (SHIP-13 to SHIP-15) are open.
- Blocks: Consumers receiving the fixes. Files: `.planning/REQUIREMENTS.md`, `MIGRATION.md`

## Test Coverage Gaps

**Commander error paths outside Formation:**
- What's not tested: The inline tests in `crates/paladin-battalion/src/commander.rs` (none ignored) cover builder validation, `Auto` strategy selection, routing, per-attempt timeouts, Herald formatting, metadata export and Maneuver. Their fail-fast, absorb, retry and partial-failure cases use a mock that never fails, so they check the happy path. Failure behaviour is tested in `tests/integration/commander_error_paths_test.rs`, which builds Formations only; no test drives a failing Phalanx through the Commander. The Phalanx service's own partial-failure tests are in `crates/paladin-battalion/src/phalanx_service.rs` and `tests/integration/battalion/phalanx_integration_test.rs`.
- Files: `crates/paladin-battalion/src/commander.rs`, `tests/integration/commander_error_paths_test.rs`
- Risk: Partial-failure handling on the Commander's parallel routes could regress unnoticed.
- Priority: Medium

**Ignored tests:**
- What's not tested: A plain `cargo test` skips every `#[ignore]` test (live providers, Docker services, Qdrant, MySQL, local model weights, placeholders) and CI opts in to only some. Ten Herald tests in `tests/unit/herald_consolidation_test.rs` pass today (one only with the `cli` feature) yet stay ignored.
- Files: `docs/src/contributing/testing-guide.md` (section "Ignored tests")
- Risk: A green run says nothing about them.
- Priority: Medium

**Four CLI test modules are not compiled:**
- What's not tested: `arsenal_config_test`, `environment_tests`, `garrison_config_test` and `integration_tests` are commented out of the `cli` target, so their files never build or run.
- Files: `tests/cli/mod.rs`, `tests/cli/arsenal_config_test.rs`, `tests/cli/environment_tests.rs`, `tests/cli/garrison_config_test.rs`, `tests/cli/integration_tests.rs`
- Risk: They read as coverage and may no longer compile.
- Priority: Low

**Invalid-key tests pass offline:**
- What's not tested: They assert only `is_err()`, which a transport error satisfies.
- Files: `src/application/cli/commands/setup_check.rs`, `src/application/cli/commands/onboarding.rs`
- Risk: Rejection handling could break unnoticed. The redirect and probe tests in `src/application/cli/commands/provider_probe.rs` are the model to follow.
- Priority: Low

**Local embeddings outside the coverage gate:**
- What's not tested: The real ONNX path, excluded by decision in ADR-0006.
- Files: `crates/paladin-llm/src/local/`, `crates/paladin-llm/tests/local_embedding_real.rs`
- Risk: Regressions with real weights.
- Priority: Low

**Live Anthropic test model ids:**
- What's not tested: Not verified against the live API; the ids named may be retired.
- Files: `tests/integration/anthropic_provider_test.rs`
- Risk: The tests may fail even with a key.
- Priority: Low

---

*Concerns audit: 2026-12-26*
