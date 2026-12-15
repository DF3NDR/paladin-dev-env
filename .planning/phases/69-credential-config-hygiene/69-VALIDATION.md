---
phase: 69
slug: credential-config-hygiene
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-15
---

# Phase 69 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `69-RESEARCH.md` §"Validation Architecture". Task IDs are filled in by the planner.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust `cargo test` (threads in one process, not nextest) + bash shell-guard harnesses |
| **Config file** | none for Rust; `tests/scripts/*_test.sh` auto-discovered by `make test-shell-guards` |
| **Quick run command** | `cargo test -p <touched crate> --lib <module> --offline` (e.g. `cargo test -p paladin-ai --lib config::treasurer --offline`) |
| **Full suite command** | `cargo test --workspace --lib --bins` plus `cargo test --features web-server --bin paladin-server --test config_example_roundtrip` and `make test-shell-guards check-gates api-surface` |
| **Estimated runtime** | quick ~60 seconds per crate; full suite several minutes |

---

## Sampling Rate

- **After every task commit:** Run the quick command for the touched crate, plus `cargo fmt --check` and `cargo clippy -p <crate> -- -D warnings`
- **After every plan wave:** Run `cargo test --workspace --lib --bins`, `make test-shell-guards`, `make check-gates`
- **Before `/gsd-verify-work`:** Full suite green, `make api-surface`, `make security`
- **Max feedback latency:** 120 seconds (per-crate quick run)

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| TBD | TBD | TBD | HYG-01 | TBD | Key sent in a header, absent from the request line; a 302 is not followed; error text and `Debug` omit the key | unit (mockito) | `cargo test -p paladin-content --features news-api --lib news_api_fetcher --offline` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | HYG-02 | TBD | `${` in the final webhook secret is refused; placeholder in YAML with a real env value boots | unit | `cargo test -p paladin-ai --lib config::treasurer --offline` | ✅ | ⬜ pending |
| TBD | TBD | TBD | HYG-03 | TBD | Empty env keeps the YAML secret; empty env with no YAML is `None` | unit | `cargo test -p paladin-ai --lib config::treasurer --offline` | ✅ | ⬜ pending |
| TBD | TBD | TBD | HYG-04 | TBD | Worker manifests reference no `paladin-server-secrets`; worker example has no `http.auth.api_keys` | shell gate + bin unit | `./tests/scripts/check-worker-secrets_test.sh`; `cargo test --features web-server --bin paladin-server` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | HYG-05 | TBD | Odd `<Code>` shapes become `unknown`; real codes preserved | unit | `cargo test -p paladin-storage --lib minio --offline` | ✅ | ⬜ pending |
| TBD | TBD | TBD | HYG-06 | — | Success line only at zero failures and at least one validated key | unit | `cargo test -p paladin-ai --lib onboarding --offline` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | HYG-07 | — | No `set_var`/`remove_var` outside the allowlist; overlays read the injected lookup; round-trip test independent of ambient `APP_*` | gate + unit + integration | `./tests/scripts/check-env-mutation_test.sh`; `cargo test -p paladin-ai --lib config:: --offline`; `cargo test --test config_example_roundtrip` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | HYG-08 | — | Dockerfile pin equals the `release.toml` version | grep | `grep -n "1.1.7" .devcontainer/Dockerfile.dev` | ✅ | ⬜ pending |
| TBD | TBD | TBD | HYG-09 | TBD | Payload condition, cooldown and enabled notifications are refused with typed errors; disabled paths unchanged | unit | `cargo test -p paladin-ai-core --lib trigger --offline`; `cargo test -p paladin-ai --lib orchestration --offline` | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `crates/paladin-content` News API tests with a base-URL seam (header, redirect, error, `Debug`) — HYG-01
- [ ] `tests/scripts/check-env-mutation_test.sh` plus fixtures — HYG-07
- [ ] `tests/scripts/check-worker-secrets_test.sh` plus fixtures — HYG-04
- [ ] A pure onboarding validation-summary function with unit tests — HYG-06
- [ ] Spike: one `run_api_wiring` test with a literal provider key and no env (research assumption A2) — HYG-07
- [ ] A worker-role boot test in the `paladin-server.rs` tests — HYG-04

Red-first rule (house rule, Phase 59 D-04): each new gate and each refusal is shown red on a planted
failure before the fix and green after, and the run is recorded in the plan SUMMARY.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Manual credential-handling review recorded in the phase | HYG-01, HYG-05 | No Rust SAST gates a merge; the review is the primary control (`.github/instructions/security.instructions.md`) | Walk the checklist in `security.instructions.md` against the News API fetcher and `s3_error_code` diffs and record the result in the phase |
| News API accepts the key in an `X-Api-Key` header | HYG-01 | `newsapi.org` is unreachable from the planning session (research assumption A1) | Confirm against the provider documentation or one live call with a real key |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
