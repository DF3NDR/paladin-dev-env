---
phase: 70
slug: ci-evidence-documentation-currency
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-24
---

# Phase 70 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `70-RESEARCH.md` §"Validation Architecture". Task IDs are filled in by the planner.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust `cargo test` with `insta` snapshots; bash shell-guard harnesses `tests/scripts/*_test.sh` |
| **Config file** | `Cargo.toml` `[[test]] name = "cli"` (`required-features = ["cli"]`); harnesses auto-discovered by `make test-shell-guards` |
| **Quick run command** | `cargo test -p paladin-ai --features cli --test cli setup_check`, or the touched guard plus its harness |
| **Full suite command** | `make check-gates && make test-shell-guards && make test-cli && cargo test && make doc-check` |
| **Estimated runtime** | quick ~30 seconds incremental; full suite several minutes |

---

## Sampling Rate

- **After every task commit:** Run the touched guard and its harness, or the quick CLI test; `cargo fmt --check` and `cargo clippy -- -D warnings` for Rust edits
- **After every plan wave:** Run `make check-gates && make test-shell-guards && make test-cli`
- **Before `/gsd-verify-work`:** Full suite green, plus `make api-surface` and `make security`
- **Max feedback latency:** 120 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 70-01-T1 | 70-01 | 1 | DOCS-14 | T-70-01, T-70-02 | A drifted, missing or too-short anchor fires `CLAUSE_ANCHOR`; row 28 re-reviewed before its date moves (D-20, D-21) | harness + gate | `./tests/scripts/check-codeql-dismissals_test.sh && make check-codeql-dismissals` | ✅ (extend) | ⬜ pending |
| 70-01-T2 | 70-01 | 1 | DOCS-14 | T-70-02 | 45 anchored rows on current lines; earliest review date 2027-03-31 (D-21) | harness + gate | `make check-codeql-dismissals && grep -c '^anchor = ' CODEQL-DISMISSALS.md` | ✅ (extend) | ⬜ pending |
| 70-02-T1 | 70-02 | 1 | DOCS-12, DOCS-11 | T-70-04, T-70-05 | Fixed section order, one row per unset variable, exit 2/0/1 unchanged, no value echoed, docs sample equals the snapshot (D-12, D-13, D-15) | snapshot (child process) | `cargo test -p paladin-ai --features cli --test cli setup_check` | ❌ W0 (created here) | ⬜ pending |
| 70-02-T2 | 70-02 | 1 | DOCS-11, DOCS-12 | T-70-06 | Page states only what the code does; two behaviour gaps filed as todos (D-14, D-23) | docs parity + static | `cargo test -p paladin-ai --features cli --test cli setup_check && ./scripts/check-doc-models.sh && ./scripts/check-migration-allowlist.sh && make api-surface` | ✅ | ⬜ pending |
| 70-03-T1 | 70-03 | 1 | DOCS-15 | T-70-07, T-70-08, T-70-09 | Attestation replaced by quote, URL and fetch time; parser divergence stated; comment-only diff (D-16, D-24) | static + unit + doctest | `! grep -n 'Confirmed by the operator' crates/paladin-llm/src/rate_limit_headers.rs && cargo test -p paladin-llm --lib rate_limit_headers` | ✅ | ⬜ pending |
| 70-03-T2 | 70-03 | 1 | DOCS-13 | — | Rustdoc renders and its examples compile; doc lines sit on the right item | doctest | `cargo test -p paladin-ports --doc && make doc-check` | ✅ | ⬜ pending |
| 70-03-T3 | 70-03 | 1 | CIREL-12 (runbook; settled by 70-11) | T-70-08 | Runbook has a command and a record line per step, no password value (D-17) | static | `./scripts/check-key-shapes.sh` plus the greps in the plan | ❌ W0 (created here) | ⬜ pending |
| 70-04-T1 | 70-04 | 1 | DOCS-10 | T-70-10, T-70-11 | A nonexistent feature in a docs snippet fires `UNKNOWN_FEATURE`; empty scan is a named failure (D-07) | harness + gate | `./tests/scripts/check-version-strings_test.sh && ./scripts/check-version-strings.sh` | ✅ (extend) | ⬜ pending |
| 70-04-T2 | 70-04 | 1 | DOCS-10 | T-70-11 | Feature-flag tables name only real features | harness + gate | `./tests/scripts/check-version-strings_test.sh && ./scripts/check-version-strings.sh` | ✅ (extend) | ⬜ pending |
| 70-05-T1 | 70-05 | 1 | DOCS-09 | T-70-12 | Missing, stale, duplicate and empty-need rows fire; empty scans fail (D-09) | harness | `./tests/scripts/check-ignore-inventory_test.sh` | ❌ W0 (created here) | ⬜ pending |
| 70-05-T2 | 70-05 | 1 | DOCS-09 | T-70-12, T-70-13 | Inventory table matches the `#[ignore]` sites; each group command lists its rows | harness + gate | `./tests/scripts/check-ignore-inventory_test.sh && ./scripts/check-ignore-inventory.sh` | ❌ W0 (created here) | ⬜ pending |
| 70-06-T1 | 70-06 | 2 | DOCS-11 | T-70-14 | `--version`, help and messages say `paladin-cli`; bare form and wrong command name fire (D-10, D-22) | harness + child process | `./tests/scripts/check-cli-name_test.sh && cargo test -p paladin-ai --features cli --test cli` | ❌ W0 (created here) | ⬜ pending |
| 70-06-T2 | 70-06 | 2 | DOCS-11 | T-70-14, T-70-15 | No bare `paladin <subcommand>` in docs, examples or CLI strings; no prose names the CLI by the daemon's name; anchors resolve | harness + gate + static | `./tests/scripts/check-cli-name_test.sh && ./scripts/check-cli-name.sh` plus the prose searches in the plan | ❌ W0 (created here) | ⬜ pending |
| 70-06-T3 | 70-06 | 2 | DOCS-11 | — | Output change in CHANGELOG and MIGRATION; public API unchanged | static | `./scripts/check-migration-allowlist.sh && ./scripts/check-changelogs.sh && make api-surface` | ✅ | ⬜ pending |
| 70-07-T1 | 70-07 | 3 | DOCS-11 | T-70-16, T-70-17 | An env var no code reads fires; no value in output; stale or unreasoned allowlist entry fires (D-08) | harness | `./tests/scripts/check-doc-env_test.sh` | ❌ W0 (created here) | ⬜ pending |
| 70-07-T2 | 70-07 | 3 | DOCS-11 | T-70-17, T-70-18 | No docs page names an unread Paladin variable | harness + gate | `./tests/scripts/check-doc-env_test.sh && ./scripts/check-doc-env.sh` | ❌ W0 (created here) | ⬜ pending |
| 70-08-T1 | 70-08 | 4 | DOCS-09, DOCS-10, DOCS-11 | T-70-19, T-70-20 | Three guards in `check-gates` and in the required CI job, unconditional (D-11) | static + gate | `make check-gates && make test-shell-guards` | ✅ | ⬜ pending |
| 70-08-T2 | 70-08 | 4 | DOCS-10, DOCS-11 | — | CI guide and CHANGELOG name the checks | gate | `make check-gates && ./scripts/check-changelogs.sh` | ✅ | ⬜ pending |
| 70-09-T1 | 70-09 | 5 | DOCS-14 | T-70-21, T-70-22 | CONCERNS.md and TESTING.md refreshed and stamped, no other map changed (D-19) | static | `grep -n 'Analysis Date\|last_mapped_commit' .planning/codebase/CONCERNS.md .planning/codebase/TESTING.md` plus the path check in the plan | ✅ | ⬜ pending |
| 70-09-T2 | 70-09 | 5 | DOCS-14 (phase gate) | — | Full local gate and manual credential review recorded | full suite | `make check-gates && make test-shell-guards && make test-cli && cargo test --workspace && make doc-check && make api-surface && make security` | ✅ | ⬜ pending |
| 70-10-T1 | 70-10 | 5 | CIREL-11 | T-70-24 | Maintainer adds the secret before the change is committed; the token never enters the session (D-05) | manual | checkpoint: maintainer confirmation | manual | ⬜ pending |
| 70-10-T2 | 70-10 | 5 | CIREL-11 | T-70-23, T-70-26 | Step carries token, `fail_ci_if_error: true`, `disable_search: true` and a fork guard; statuses stay informational (D-02..D-06) | static (parsed YAML) | the `python3 -I` assertions in the plan, `make check-gates` | ✅ | ⬜ pending |
| 70-10-T3 | 70-10 | 5 | CIREL-11 | T-70-24, T-70-25 | Authenticated upload succeeds on a real run, one file sent | manual + static | CI run id recorded in `70-CI-EVIDENCE.md`; `./scripts/check-key-shapes.sh` | manual | ⬜ pending |
| 70-11-T1 | 70-11 | 6 | CIREL-12 | T-70-28 | Bare-host walk done by the maintainer (D-17) | manual | checkpoint: result block from the runbook | manual | ⬜ pending |
| 70-11-T2 | 70-11 | 6 | CIREL-12 | T-70-27, T-70-28 | Walk recorded; guide and messages match it; coverage script behaviour unchanged (D-18) | static + gate | `make check-gates && make test-shell-guards` plus the evidence greps in the plan | ✅ | ⬜ pending |
| 70-12-T1 | 70-12 (gap closure) | 1 | DOCS-11 | T-70-29 | A name only `tests/` reads fires on operator pages and is accepted in the testing guide; the onboarding page names `APP_MINIO_*` and `APP_REDIS_*` and labels `REDIS_URL` and `QDRANT_URL` as `setup-check` inputs (D-08) | harness + gate + static | `./tests/scripts/check-doc-env_test.sh && ./scripts/check-doc-env.sh` plus the page checks in the plan | ✅ (extend) | ⬜ pending |
| 70-12-T2 | 70-12 (gap closure) | 1 | DOCS-11 | T-70-30 | The generated `.env` lines, uncommented, change `FileStorageConfig` and `QueueConfig`; the other lines name `setup-check` | unit | `cargo test -p paladin-ai --features cli --lib templates::env` | ✅ (extend) | ⬜ pending |
| 70-12-T3 | 70-12 (gap closure) | 1 | DOCS-11 | T-70-30, T-70-31 | Container variables carry the names the application reads; Secret keys keep theirs and every reference resolves | static (parsed YAML) + gate | the `python3 -I` assertions in the plan, `make check-gates` | ✅ | ⬜ pending |
| 70-13-T1 | 70-13 (gap closure) | 1 | CIREL-11 | T-70-32, T-70-33, T-70-34, T-70-35 | No earlier report survives a failed run; `lcov.info` untracked; the upload condition is right for every row of its table (D-02, D-03) | harness + static (parsed YAML) | `./tests/scripts/coverage_test.sh` | ❌ W0 (created here) | ⬜ pending |
| 70-13-T2 | 70-13 (gap closure) | 1 | CIREL-11 | — | Guide and CI page describe the file as this run's own; todo closed | static + gate | `make check-gates` plus the greps in the plan | ✅ | ⬜ pending |
| 70-14-T1 | 70-14 (gap closure) | 2 | DOCS-14, DOCS-11 | T-70-36, T-70-37 | Maps repeat no claim the finished tree disproves; no other map changed (D-19) | static | the greps and path check in the plan, `./scripts/check-key-shapes.sh` | ✅ | ⬜ pending |
| 70-14-T2 | 70-14 (gap closure) | 2 | DOCS-14 (phase gate) | T-70-37 | Local gate and manual credential review recorded for the gap-closure diff | full suite | `cargo fmt --all --check && make check-gates && make test-shell-guards && cargo test -p paladin-ai --features cli --lib templates::env` | ✅ | ⬜ pending |
| 70-15-T1 | 70-15 (UAT gap closure) | 1 | DOCS-11 (G-70-8-WR03) | T-70-38, T-70-40 | Every agent file and garrison block of the CLI configuration page loads and builds a garrison, no key is ignored, no documented path is opened | loader run over the page | `cargo test -p paladin-ai --features cli --test cli doc_garrison_yaml` | ❌ W0 (created here) | ⬜ pending |
| 70-15-T2 | 70-15 (UAT gap closure) | 1 | DOCS-11 (G-70-8-WR03) | T-70-39 | The same for the usage and vision pages; no `encryption` or `sanctum` key an agent file ignores | loader run over the page | `cargo test -p paladin-ai --features cli --test cli doc_garrison_yaml` | ✅ (extend) | ⬜ pending |
| 70-15-T3 | 70-15 (UAT gap closure) | 1 | DOCS-11 (G-70-8-WR03) | T-70-40 | Example agent files load; the one exception must still fail | loader run over the examples | `cargo test -p paladin-ai --features cli --test cli doc_garrison_yaml` | ✅ (extend) | ⬜ pending |
| 70-16-T1 | 70-16 (UAT gap closure) | 1 | DOCS-11 (G-70-8-WR06) | T-70-41, T-70-42, T-70-43, T-70-44 | Secret commands are merge patches in the namespace `paladin`, on keys the manifests read, with a restart | harness | `./tests/scripts/doc-secret-commands_test.sh` | ❌ W0 (created here) | ⬜ pending |
| 70-17-T1 | 70-17 (UAT gap closure) | 2 | DOCS-11 (G-70-8-WR03) | T-70-45, T-70-47 | Garrison sections for `config.yml` load and validate on four guide and operations pages | loader run over the page | `cargo test -p paladin-ai --features cli --test cli doc_garrison_yaml` | ✅ (extend) | ⬜ pending |
| 70-17-T2 | 70-17 (UAT gap closure) | 2 | DOCS-11 (G-70-8-WR03) | T-70-45, T-70-46 | The same on three deployment pages; an unlisted garrison example or an unused exception fails | loader run over the book | `cargo test -p paladin-ai --features cli --test cli doc_garrison_yaml` | ✅ (extend) | ⬜ pending |
| 70-18-T1 | 70-18 (UAT gap closure) | 3 | DOCS-11 (G-70-8-WR08) | T-70-48, T-70-49 | Prompts, option order and next steps match the source; the page names the Merge losses exactly while they exist | page against source and against `EnvTemplate` | `cargo test -p paladin-ai --features cli --test cli onboarding_page` | ❌ W0 (created here) | ⬜ pending |
| 70-18-T2 | 70-18 (UAT gap closure) | 3 | DOCS-14 (phase gate) | T-70-50 | Records true of the finished tree; local gate and manual credential review recorded | full suite | `make check-gates && make test-shell-guards && make test-cli && make check-doc-config` plus the checks in the plan | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/scripts/check-ignore-inventory_test.sh` — harness for DOCS-09
- [ ] `tests/scripts/check-doc-env_test.sh` — harness for DOCS-11 (env vars)
- [ ] `tests/scripts/check-cli-name_test.sh` — harness for DOCS-11 (rename)
- [ ] `tests/cli/setup_check_test.rs` registered in `tests/cli/mod.rs` — snapshot for DOCS-12
- [ ] fixture extensions in the version-strings and codeql-dismissals harnesses
- [ ] `tests/scripts/coverage_test.sh` — harness for the stale coverage report (CIREL-11, gap closure 70-13)
- [ ] `tests/cli/doc_garrison_yaml_test.rs` registered in `tests/cli/mod.rs` — documented garrison YAML run through the loaders (G-70-8-WR03, 70-15 and 70-17)
- [ ] `tests/scripts/doc-secret-commands_test.sh` — harness for the `paladin-secrets` commands (G-70-8-WR06, 70-16)
- [ ] `tests/cli/onboarding_page_test.rs` registered in `tests/cli/mod.rs` — onboarding page against the wizard (G-70-8-WR08, 70-18)

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Row 28's new review date is on `main` before 2027-01-01 | DOCS-14 | Merging to `main` is the maintainer's action | Follow the first section of `70-01-SUMMARY.md`; then `git fetch origin main && git show origin/main:CODEQL-DISMISSALS.md \| grep '^review_date' \| sort \| head -1` shows no date in 2026 |
| Authenticated Codecov upload goes green | CIREL-11 | Needs the `CODECOV_TOKEN` repository secret, which only the maintainer can add | Add the secret, let CI run on the branch, record the run id and the upload log line in `70-CI-EVIDENCE.md` |
| Bare-host coverage path | CIREL-12 | Needs a Docker-capable bare host; the executor's container has no Docker daemon | Follow the runbook: `make services-up`, then `make coverage`; record host, commands, figure, date and any trap |
| The upload step still runs under its new condition (70-13) | CIREL-11 | Needs a pushed commit and a finished CI run | On the first push run that contains 70-13, open job `Coverage`: `Upload coverage to Codecov` is green, not skipped, and its log lists one file, `lcov.info` |
| A merge patch leaves the other keys of `paladin-secrets` in place (70-16) | DOCS-11 (G-70-8-WR06) | Needs a cluster and `kubectl`; neither is on the executor's host | With the `k8s/` manifests applied, run the first pair of commands with a throwaway value; `kubectl -n paladin get secret paladin-secrets -o jsonpath='{.data}'` still shows all eight keys |
| `mdbook-linkcheck` passes on the changed pages (70-15 to 70-18) | DOCS-11 | mdbook is not installed on the executor's host | On the first push run, workflow `docs.yml`, step `mdbook build docs/` is green |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
