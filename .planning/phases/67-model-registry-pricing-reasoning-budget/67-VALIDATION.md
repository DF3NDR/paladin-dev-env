---
phase: 67
slug: model-registry-pricing-reasoning-budget
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-13
---

# Phase 67 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Source: `67-RESEARCH.md` "## Validation Architecture".

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | `cargo test` (unit, integration, doc tests), `tokio::test`, `mockito`, `insta` snapshots, committed golden JSON, bash harnesses under `tests/scripts/` |
| **Config file** | per-crate `Cargo.toml`; no extra runner config |
| **Quick run command** | `cargo test -p paladin-llm --lib reasoning_budget::` / `cargo test -p paladin-llm --lib pricing::` / `bash tests/scripts/check-doc-models_test.sh` |
| **Full suite command** | `cargo test --workspace` plus `make check-gates` and `make test-shell-guards` |
| **Estimated runtime** | quick: seconds once built (about 2m14s cold for `paladin-llm --lib`); full suite: several minutes |

---

## Sampling Rate

- **After every task commit:** the task's own quick command, plus `cargo fmt --check` and `cargo clippy -p <crate> -- -D warnings`
- **After every plan wave:** `cargo test --workspace`, `make check-gates`, `make test-shell-guards`, `make api-surface`
- **Before `/gsd-verify-work`:** full suite green, `scripts/check-semver.sh` clean for each crate gaining public items, `make security`
- **Max feedback latency:** about 150 seconds (cold `paladin-llm --lib` build)

---

## Per-Task Verification Map

Task IDs are assigned by the planner; rows are keyed by requirement until plans exist.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| TBD | TBD | TBD | MODEL-01 | — | N/A | sweep verification | `git ls-files '*.rs' \| grep -E '^(src/\|tests/\|crates/[^/]+/src/\|crates/doc-examples/)' \| xargs rg -c -P 'gpt-4(?![A-Za-z0-9._-])'` lists only documented exceptions; then `cargo test --workspace` | ❌ W0 (guard) | ⬜ pending |
| TBD | TBD | TBD | MODEL-02 | — | N/A | gate | `./scripts/check-doc-models.sh` | ✅ | ⬜ pending |
| TBD | TBD | TBD | MODEL-03 | — | retired or unseeded id cannot re-enter copyable material | shell regression | `bash tests/scripts/check-doc-models_test.sh` | ❌ W0 (new fixture cases) | ⬜ pending |
| TBD | TBD | TBD | MODEL-04 | TBD | no spend on an unpriced workflow node when the Treasurer is active | unit | `cargo test -p paladin-battalion node_models` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | MODEL-04 | TBD | boot warning lists workflow node models | unit | `cargo test -p paladin-ai --features web-server --lib run_api_wiring::` | ✅ extend | ⬜ pending |
| TBD | TBD | TBD | MODEL-04 | TBD | create/update returns 422 `model_unpriced`; runs refused at admission | unit + HTTP | `cargo test -p paladin-ai --lib assistant::` and `cargo test -p paladin-web assistant_controller` | ✅ extend | ⬜ pending |
| TBD | TBD | TBD | MODEL-04 | — | N/A | golden | `cargo test -p paladin-web openapi_matches_committed_baseline` | ✅ regenerate | ⬜ pending |
| TBD | TBD | TBD | MODEL-05 | — | N/A | unit | `cargo test -p paladin-llm --lib pricing::` | ✅ extend | ⬜ pending |
| TBD | TBD | TBD | MODEL-05 | — | N/A | semver | `scripts/check-semver.sh --package paladin-llm` | ✅ | ⬜ pending |
| TBD | TBD | TBD | REASON-08 | TBD | explicit `max_tokens` never raised without opt-in; raise logged and recorded | unit (pure fn) | `cargo test -p paladin-llm --lib reasoning_budget::` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | REASON-08 | — | unset policy and floor leave request bytes unchanged | golden + conformance | `cargo test -p paladin-llm --features "anthropic deepseek kimi qwen zai grok ollama openai-compatible gemini" --lib conformance` | ✅ goldens; ❌ W0 policy hook | ⬜ pending |
| TBD | TBD | TBD | REASON-08 | — | invalid policy or floor refused at config load | unit | `cargo test -p paladin-llm --lib config::` | ✅ extend | ⬜ pending |
| TBD | TBD | TBD | REASON-09 | — | N/A | unit per adapter family | `cargo test -p paladin-llm --lib response_guards::` | ✅ extend | ⬜ pending |
| TBD | TBD | TBD | REASON-10 | — | no vendor figure written from memory | manual + gates | `./scripts/check-doc-config.sh` | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/scripts/fixtures/check-doc-models/<case>/` — cases for unseeded id red, seeded green, embedding and snapshot green, zero-seeded failure, and a fixture seeded-source flag (MODEL-03)
- [ ] `crates/paladin-llm/src/reasoning_budget.rs` — module with its verdict-table tests, before any adapter edit (REASON-08)
- [ ] Conformance hook so each of the 11 fixtures can build its adapter with a policy and floor, plus goldens for the `raise` body (REASON-08)
- [ ] `WarGraph` / `WarGraphDoc` node-model enumerator tests in `paladin-battalion` (MODEL-04)
- [ ] Framework install: none

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Each vendor quote in the budgeting docs matches its source | REASON-10 (D-08) | Vendor documentation hosts are unreachable from the agent environment, and D-08 requires a human to confirm each quote | Open the cited URL, compare the quoted figure, confirm the source and the date read are printed beside it |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 150s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
