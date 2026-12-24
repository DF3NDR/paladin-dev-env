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
| TBD | TBD | TBD | CIREL-11 | TBD | Upload step carries token, `fail_ci_if_error: true`, `disable_search: true` and a fork guard; the token is never echoed | static | `grep -n 'disable_search: true\|fail_ci_if_error: true' .github/workflows/ci.yml` | ✅ | ⬜ pending |
| TBD | TBD | TBD | CIREL-11 | — | Authenticated upload succeeds on a real run | manual | CI run id recorded in `70-CI-EVIDENCE.md` | manual | ⬜ pending |
| TBD | TBD | TBD | CIREL-12 | — | Bare-host walk recorded | manual | runbook; result in `70-CI-EVIDENCE.md` | manual | ⬜ pending |
| TBD | TBD | TBD | DOCS-09 | — | Inventory table matches the `#[ignore]` sites | harness + gate | `./tests/scripts/check-ignore-inventory_test.sh && ./scripts/check-ignore-inventory.sh` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | DOCS-10 | — | A nonexistent feature in a docs snippet fails | harness + gate | `./tests/scripts/check-version-strings_test.sh && ./scripts/check-version-strings.sh` | ✅ (extend) | ⬜ pending |
| TBD | TBD | TBD | DOCS-11 | — | An env var no code reads fails | harness + gate | `./tests/scripts/check-doc-env_test.sh && ./scripts/check-doc-env.sh` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | DOCS-11 | — | A bare `paladin <subcommand>` fails | harness + gate | `./tests/scripts/check-cli-name_test.sh && ./scripts/check-cli-name.sh` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | DOCS-12 | — | Fixed section order, no bare heading, exit 2 on a keyless run | snapshot | `cargo test -p paladin-ai --features cli --test cli setup_check` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | DOCS-13 | — | Rustdoc renders and its examples compile | doctest | `cargo test -p paladin-ports --doc && make doc-check` | ✅ | ⬜ pending |
| TBD | TBD | TBD | DOCS-14 | — | Every dismissal anchor points at its statement | harness + gate | `./tests/scripts/check-codeql-dismissals_test.sh && ./scripts/check-codeql-dismissals.sh` | ✅ (extend) | ⬜ pending |
| TBD | TBD | TBD | DOCS-14 | — | CONCERNS.md and TESTING.md refreshed, no other map changed | static | `grep -n 'Analysis Date' .planning/codebase/CONCERNS.md .planning/codebase/TESTING.md` | ✅ | ⬜ pending |
| TBD | TBD | TBD | DOCS-15 | — | Attestation replaced by quote, URL and fetch date | static | `! grep -n 'Confirmed by the operator' crates/paladin-llm/src/rate_limit_headers.rs` | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/scripts/check-ignore-inventory_test.sh` — harness for DOCS-09
- [ ] `tests/scripts/check-doc-env_test.sh` — harness for DOCS-11 (env vars)
- [ ] `tests/scripts/check-cli-name_test.sh` — harness for DOCS-11 (rename)
- [ ] `tests/cli/setup_check_test.rs` registered in `tests/cli/mod.rs` — snapshot for DOCS-12
- [ ] fixture extensions in the version-strings and codeql-dismissals harnesses

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Authenticated Codecov upload goes green | CIREL-11 | Needs the `CODECOV_TOKEN` repository secret, which only the maintainer can add | Add the secret, let CI run on the branch, record the run id and the upload log line in `70-CI-EVIDENCE.md` |
| Bare-host coverage path | CIREL-12 | Needs a Docker-capable bare host; the executor's container has no Docker daemon | Follow the runbook: `make services-up`, then `make coverage`; record host, commands, figure, date and any trap |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
