---
phase: 68
slug: local-embeddings-pr-68
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: true
wave_0_complete: false
created: 2026-12-14
---

# Phase 68 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | `cargo test` (Rust 2024, `#[tokio::test]`), plus shell gates under `scripts/` and `make` targets |
| **Config file** | none; feature `local-embeddings`; `[[test]] required-features` in `crates/paladin-llm/Cargo.toml:105-111`; root tests auto-discovered |
| **Quick run command** | `cargo test -p paladin-llm --features local-embeddings --lib local::embedding --locked` (add `cargo test -p paladin-ports --locked` when `Embedding` changes) |
| **Full suite command** | `cargo test --workspace --locked && cargo clippy --workspace --all-targets --all-features --locked -- -D warnings && make doc-check` (plan 68-09 Task 2 runs the complete phase gate) |
| **Estimated runtime** | quick ~100 seconds warm (RESEARCH: 1m38s warm compile); full suite several minutes |

---

## Sampling Rate

- **After every task commit:** Run the quick run command (and the task's own `<automated>` verify; every task that edits a `.rs` file leads its verify with `cargo fmt --all --check`, per CLAUDE.md's pre-commit order)
- **After every plan wave:** Run `cargo check --workspace --all-targets --all-features --locked`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `./scripts/check-migration-allowlist.sh`, `./scripts/check-advisory-register.sh`
- **Before `/gsd-verify-work`:** Full suite must be green (plan 68-09 Task 2 "Phase gate")
- **Max feedback latency:** ~120 seconds for the quick command

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 68-01-01 | 01 | 1 | EMBED-05 | T-68-01 | values carried byte-for-byte into `Embedding::new` | unit + doc | `cargo fmt --all --check && cargo test -p paladin-ports --locked && cargo test --test unit embedding_port_tests --locked && cargo test -p paladin-llm --features local-embeddings,openai-embeddings --lib --locked` | ✅ (tests added in task) | ⬜ pending |
| 68-01-02 | 01 | 1 | EMBED-05 | T-68-01 | N/A | unit | `cargo fmt --all --check && cargo test -p paladin-memory --lib --locked && cargo test -p paladin-battalion --lib grove_service --locked && cargo build -p paladin-doc-examples --locked` | ✅ | ⬜ pending |
| 68-01-03 | 01 | 1 | EMBED-05 | T-68-01 | N/A | compile + source scan | `cargo fmt --all --check &&` literal scan (only the struct and the ml_port variant) `&& cargo check --workspace --all-targets --all-features --locked && cargo test --test rag_commissary --locked` | ✅ | ⬜ pending |
| 68-02-01 | 02 | 1 | EMBED-02 | T-68-02 | `full` / `default` never compile the `ort` + tokenizer stack | integration (cargo metadata walk) | `cargo fmt --all --check && cargo test --test local_embeddings_feature_guard --locked` | ❌ W0 (created in task, RED first) | ⬜ pending |
| 68-02-02 | 02 | 1 | EMBED-08 | T-68-03 | register consistent; one `ort-sys` version | gate | `./scripts/check-advisory-register.sh && make security && cargo tree --locked --offline --workspace --all-features -i ort-sys` | ✅ | ⬜ pending |
| 68-03-01 | 03 | 1 | EMBED-09 | T-68-04 | N/A | doc build | `cargo fmt --all --check && RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-llm --all-features --no-deps --locked` | ✅ (red at HEAD, Pitfall 6) | ⬜ pending |
| 68-03-02 | 03 | 1 | EMBED-09 | T-68-04 | N/A | docs grep + gates | row-count greps `&& make check-doc-config check-doc-models check-version-strings` | ✅ | ⬜ pending |
| 68-04-01 | 04 | 1 | EMBED-10 | T-68-05 | coverage scope cannot drift silently | script (CI Python extracted, run red and green) | extracted `Coverage summary` Python against a planted and a clean `lcov.info` `&& make check-workflow-suppressions check-workflow-triggers` | ❌ W0 (synthetic lcov created by the verify command) | ⬜ pending |
| 68-04-02 | 04 | 1 | EMBED-10 | T-68-05 | N/A | docs grep | greps on testing-guide.md and ADR-0006 `&& make check-version-strings check-doc-config` | ✅ | ⬜ pending |
| 68-05-01 | 05 | 2 | EMBED-05 | T-68-07 | JSON without `truncated` still loads | unit + doc | `cargo fmt --all --check && cargo test -p paladin-ports --locked && cargo test --test unit embedding_port_tests --locked && cargo check --workspace --all-targets --all-features --locked` | ✅ (tests added in task) | ⬜ pending |
| 68-05-02 | 05 | 2 | EMBED-05 | T-68-06 | deliberate break registered and mirrored | gate | `./scripts/check-semver.sh --package paladin-ports && ./scripts/check-migration-allowlist.sh && make api-surface && make check-changelogs` | ✅ | ⬜ pending |
| 68-06-01 | 06 | 2 | EMBED-03 | T-68-11 | every setup error permanent, never `NetworkError` / `RateLimited` on the port | unit | `cargo fmt --all --check &&` quick run `&& cargo check -p paladin-ai --features local-embeddings --locked && make api-surface` | ✅ (tests added in task) | ⬜ pending |
| 68-06-02 | 06 | 2 | EMBED-04 | T-68-08, T-68-SC | wrong library or host refused, naming the scope | unit | `cargo fmt --all --check &&` quick run + pin greps | ✅ | ⬜ pending |
| 68-06-03 | 06 | 2 | EMBED-06, EMBED-07, EMBED-03 | T-68-09, T-68-10 | guard unconditional and cited; one library per process under a race | unit + clippy + doc | `cargo fmt --all --check &&` quick run `&& cargo clippy -p paladin-llm --all-targets --all-features --locked -- -D warnings && RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-llm --all-features --no-deps --locked` | ✅ | ⬜ pending |
| 68-07-01 | 07 | 3 | EMBED-05, EMBED-02 | T-68-13, T-68-14 | count never capped; no new package or HTTP client | unit + deps guard | `cargo fmt --all --check &&` quick run `&& cargo test -p paladin-llm --features local-embeddings --test local_embedding_deps --locked && git diff --quiet -- Cargo.lock` | ✅ | ⬜ pending |
| 68-07-02 | 07 | 3 | EMBED-05, EMBED-10 | T-68-13 | N/A | compile (ignored real-weights tests) + attribute count | `cargo fmt --all --check && cargo test -p paladin-llm --features local-embeddings --test local_embedding_real --no-run --locked` `&&` `^#\[ignore = ` and `^#\[tokio::test\]` each counted 5 `&&` clippy and `-D warnings` doc build for paladin-llm | ✅ | ⬜ pending |
| 68-08-01 | 08 | 3 | EMBED-04, EMBED-06 | T-68-16, T-68-18 | recipe digests equal the code's pins | docs grep cross-checked against code | runtime digest read from `LOCAL_BGE_SMALL_SPEC` and grepped in the page `&& make check-doc-config check-doc-models check-version-strings` | ✅ | ⬜ pending |
| 68-08-02 | 08 | 3 | EMBED-04, EMBED-07 | T-68-17, T-68-19 | no false enforcement claim; stage-verify-move recipe | docs grep | every pinned digest present `&& ! grep -rn 'refused by another' docs crates` | ✅ | ⬜ pending |
| 68-09-01 | 09 | 4 | EMBED-01 | T-68-21 | N/A | gate | `git merge-base --is-ancestor b5e7eb8 HEAD && cargo metadata --locked --offline --all-features --format-version 1 && ./scripts/check-version-strings.sh` | ✅ | ⬜ pending |
| 68-09-02 | 09 | 4 | EMBED-08, EMBED-09 | T-68-SC | whole phase gate | full suite | phase gate (fmt, clippy all-features, `make doc-check`, workspace tests, feature tests, `make api-surface`, `make security`, `make check-gates`, `check-semver.sh`) | ✅ | ⬜ pending |
| 68-09-03 | 09 | 4 | EMBED-10 | T-68-20 | evidence never fabricated | file check + human-check | `test ! -e .planning/phases/68-local-embeddings-pr-68/68-HUMAN-EVIDENCE.md && ./scripts/check-key-shapes.sh` | ❌ human (68-HUMAN-EVIDENCE.md) | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

No separate Wave 0 plan: each missing test is written RED first inside the task that needs it.

- [ ] `tests/local_embeddings_feature_guard.rs` — EMBED-02 (plan 68-02 Task 1)
- [ ] Constructor and `truncated` tests in `tests/unit/embedding_port_tests.rs` — EMBED-05 (plans 68-01 Task 1, 68-05 Task 1)
- [ ] Typed-error, boundary, platform-table, setup-order and runtime-claim tests in `crates/paladin-llm/src/local/embedding.rs` — EMBED-03, EMBED-04, EMBED-06 (plan 68-06)
- [ ] Count-seam tests on the fake backend in `crates/paladin-llm/src/local/embedding.rs` — EMBED-05 (plan 68-07 Task 1)
- [ ] Ignored real-weights tests `token_count_and_truncation_on_real_weights`, `dump_vectors_for_reference_comparison` — EMBED-05, EMBED-10 (plan 68-07 Task 2)
- [ ] Tripwire red/green harness (scratch files built by the verify command, nothing committed) — EMBED-10 (plan 68-04 Task 1)

No framework install: `cargo test` and every gate script already exist.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Real-weights run: five ignored tests pass, token counts equal the reference tokenizer, the 512 window holds, cosine with reference vectors at least 0.999, no outbound connection over the 150-second hold | EMBED-10 (also the EMBED-02 encoding backstop truth in plan 68-07) | huggingface.co is unreachable from the sandbox; CI holds no weights and no ONNX Runtime library | Follow `68-HUMAN-RUNBOOK.md` (plan 68-09 Task 3) and write `68-HUMAN-EVIDENCE.md` |
| The phase's coverage figure at or above 82 % and the tripwire silent | EMBED-10, D-09 | `cargo-llvm-cov` is not installed here and the gate needs Redis and RustFS | Read the `Lines:` line of the phase PR's `Coverage` job; record it in `68-HUMAN-EVIDENCE.md` |
| Model-file URL form and the five model-file pins | EMBED-04 (RESEARCH A1, A2) | huggingface.co is unreachable from the sandbox | Confirmed or corrected by the same human run |

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies (21 of 21 tasks)
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 covers all MISSING references (each created RED inside its task)
- [x] No watch-mode flags
- [x] Feedback latency < 120s for the quick command (warm)
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** pending (planner fill 2026-12-14; `status` stays `draft` until `/gsd-validate-phase`)
