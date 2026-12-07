---
phase: 62
slug: base-layer-retirement
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-07
---

# Phase 62 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `62-RESEARCH.md` § Validation Architecture.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in test harness (`cargo test`), plus offline shell / awk / python gate scripts |
| **Config file** | `Cargo.toml` per crate; root integration tests under `tests/`; no extra framework config |
| **Quick run command** | `cargo test -p paladin-ai-core --lib base::service::field_version_service` |
| **Full suite command** | `cargo test --workspace` then `make check-gates` |
| **Estimated runtime** | Not measured (research ran no build: 151 MB free disk). Quick command is a single-crate lib filter; full suite is a workspace build. |

---

## Sampling Rate

- **After every task commit:** Run the quick command for the crate touched (see the map below), plus `cargo fmt --check`
- **After every plan wave:** Run `cargo check --workspace --all-features --all-targets`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --test entity_rename_guard`
- **Before `/gsd-verify-work`:** `make clean-code`, `cargo test --workspace`, `make doc-check`, `make check-api-examples`, `make check-gates`, `make api-surface`, `make security`, `git diff --exit-code -- Cargo.lock` must be green
- **Max feedback latency:** one single-crate test run per task commit (not measured; see Estimated runtime)

Known baseline: two sandbox-dependent failures were recorded in Phase 48
(`run_api_wiring::tests::build_run_api_persists_*`). Compare against the pre-phase baseline; do
not count them as regressions.

---

## Per-Task Verification Map

Task IDs are bound to the Phase 62 plans (`62-NN-TM` = plan NN, task M). Threat refs point at the
`<threat_model>` registers in those plans.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 62-01-T1, 62-01-T2, 62-08-T2 | 62-01, 62-08 | 1, 6 | ENTITY-06 | T-62-01 | N/A | scripted check | `test -f .planning/decisions/0067-*.md && grep -q 'FieldSpec' .planning/decisions/0067-*.md`; ordering `git merge-base --is-ancestor <adr-sha> <first-removal-sha>`; no Rust: `git show --name-only --format= <adr-sha> -- '*.rs'` prints nothing | ❌ W0 | ⬜ pending |
| 62-02-T1, 62-02-T2, 62-07-T1 | 62-02, 62-07 | 2, 5 | ENTITY-07 | T-62-05 | N/A | integration (guard) + file check | `cargo test --test entity_rename_guard`; `test ! -e crates/paladin-core/src/base/entity/field.rs && test ! -e crates/paladin-core/src/base/component/element.rs` | ✅ (guard extended) | ⬜ pending |
| 62-02-T1, 62-04-T2, 62-08-T1 | 62-02, 62-04, 62-08 | 2, 6 | ENTITY-07 | — | N/A | build | `cargo check --workspace --all-features --all-targets` | ✅ | ⬜ pending |
| 62-02-T1 | 62-02 | 2 | ENTITY-07 | T-62-04 | Phase 55 fences hold after the plain-parameter rework | unit | `cargo test -p paladin-ai-core --lib base::service::field_version_service` | ❌ W0 (restore test new) | ⬜ pending |
| 62-04-T1, 62-04-T2 | 62-04 | 2 | ENTITY-07 | T-62-10 | No code path left that returns success for an unperformed ingestion | build + integration | `cargo check -p paladin-ports -p paladin-storage -p paladin-content --all-features --all-targets`; `cargo test -p paladin-content --lib`; `cargo test --features content-processing --test content_ingestion_pipeline`; `cargo test -p paladin-ports --doc` | ✅ | ⬜ pending |
| 62-06-T1, 62-06-T3 | 62-06 | 4 | ENTITY-07 | T-62-15 | N/A | gate | `./scripts/check-migration-allowlist.sh` | ✅ | ⬜ pending |
| 62-06-T3, 62-08-T1 | 62-06, 62-08 | 4, 6 | ENTITY-07 | T-62-SC | N/A | gate | `./scripts/check-semver.sh --package paladin-ai-core` (and `paladin-ports`, `paladin-storage`, `paladin-content`) | ✅ (tool not installed locally) | ⬜ pending |
| 62-06-T1, 62-08-T1 | 62-06, 62-08 | 4, 6 | ENTITY-07 | — | N/A | gate | `make api-surface` | ✅ | ⬜ pending |
| 62-03-T1, 62-03-T2 | 62-03 | 3 | ENTITY-08 | T-62-07 | A document with both `node_id` and `entity_id` is rejected, not merged | integration + unit | `cargo test -p paladin-ai-core --test entity_serde_compat`; `cargo test -p paladin-ai-core --lib base::service::field_version_service` | ❌ W0 | ⬜ pending |
| 62-07-T1, 62-07-T2, 62-07-T3 | 62-07 | 5 | ENTITY-08 | T-62-18 | Guard names a failure when its input is missing | integration | `cargo test --test entity_rename_guard` (planted-defect controls red first, then green) | ✅ (guard extended) | ⬜ pending |
| 62-03-T2, 62-07-T3, 62-08-T2 | 62-03, 62-07, 62-08 | 3, 5, 6 | ENTITY-08 | T-62-21 | N/A | build + diff | `cargo check --workspace --all-features --all-targets`; `git diff --stat -- crates/paladin-battalion crates/paladin-core/src/platform` shows no change | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `crates/paladin-core/tests/fixtures/pre_rename/field_version.json` — captured from the unrenamed tree in its own commit
- [ ] `crates/paladin-core/tests/entity_serde_compat.rs` — old key loads and round-trips, new key loads, both keys rejected, new write has no `node_id`; plus an inline both-keys test in `field_version_service.rs`
- [ ] `restore_field_version` test (none exists) and rewritten `test_field_version_creation` / `test_field_version_history` using plain ids
- [ ] Guard planted-defect controls for each new rule in `tests/entity_rename_guard.rs` (red before the rules exist), plus the clean-tree alias look-alike
- [ ] ADR-0067 file and its `PROMOTION.md` row

No framework install is needed.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Semver diagnostic matches the register | ENTITY-07 | `cargo-semver-checks` is not installed locally; CI pins 0.50.0 | Install 0.50.0 (`cargo install cargo-semver-checks --version 0.50.0 --locked`) and run `./scripts/check-semver.sh`, or read CI's `Semver Checks` job on the register commit |
| 82% workspace line coverage floor | ENTITY-07, ENTITY-08 | `cargo-llvm-cov` is not installed locally | Read CI's `coverage` job on the phase branch |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency within one single-crate test run per task
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
