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
| 69-01-T1 | 69-01 | 1 | HYG-07 | T-69-01 | Round trip loads through an injected env map, no cwd change, no env mutation (D-12) | integration + unit | `cargo test -p paladin-ai --test config_example_roundtrip --offline` | ✅ | ⬜ pending |
| 69-01-T2 | 69-01 | 1 | HYG-07 | T-69-01 | Additive `apply_env_overrides_from`; `Settings::get_*_config_from`; precision edge (D-11) | unit + doc | `cargo test -p paladin-ai --lib --offline -- config::env_utils config::settings` | ✅ | ⬜ pending |
| 69-02-T1 | 69-02 | 1 | HYG-07 | T-69-03 | Gate fires on every planted mutation shape; silent on comments (D-10) | shell gate | `bash tests/scripts/check-env-mutation_test.sh` | ❌ W0 (created here) | ⬜ pending |
| 69-02-T2 | 69-02 | 1 | HYG-07 | T-69-04 | Allowlist exempts per path+snippet; stale/malformed/no-reason fail | shell gate | `bash tests/scripts/check-env-mutation_test.sh` | ❌ W0 (created here) | ⬜ pending |
| 69-03-T1 | 69-03 | 1 | HYG-01 | T-69-06, T-69-07, T-69-08 | Key in `X-Api-Key`, none in the request line; 302 not followed; errors and `Debug` omit key and URL | unit (mockito) | `cargo test -p paladin-content --features news-api --lib news_api_fetcher --offline` | ✅ (tests added) | ⬜ pending |
| 69-03-T2 | 69-03 | 1 | HYG-05 | T-69-09 | Odd `<Code>` shapes become `unknown`; real codes preserved | unit | `cargo test -p paladin-storage --lib minio --offline` | ✅ | ⬜ pending |
| 69-04-T1 | 69-04 | 1 | HYG-09 | T-69-10, T-69-11 | `validate()` refuses payload/cooldown; registration refuses; `matches_event` false; `start_processing` Err (D-21) | unit | `cargo test -p paladin-ai-core --lib trigger --offline`; `cargo test -p paladin-ai --lib orchestration --offline` | ✅ | ⬜ pending |
| 69-04-T2 | 69-04 | 1 | HYG-09 | — | Docs and doc example no longer advertise the features | doc gates | `make check-doc-examples && make check-changelogs` | ✅ | ⬜ pending |
| 69-05-T1 | 69-05 | 1 | HYG-06 | T-69-13 | Success line only at zero failures with at least one validated key | unit | `cargo test -p paladin-ai --lib onboarding --offline` | ✅ (tests added) | ⬜ pending |
| 69-05-T2 | 69-05 | 1 | HYG-08, HYG-09 | T-69-14 | Dockerfile pin equals `release.toml`; D-16 comment gone | grep | `grep -q -- '--locked --version 1.1.7 cargo-release' .devcontainer/Dockerfile.dev` | ✅ | ⬜ pending |
| 69-06-T1 | 69-06 | 1 | HYG-04 | T-69-15, T-69-16 | Worker role boots deny-all without `http.auth`; API role still fail-closed (D-18) | bin unit | `cargo test -p paladin-ai --features web-server --bin paladin-server --offline` | ✅ (tests added) | ⬜ pending |
| 69-06-T2 | 69-06 | 1 | HYG-04 | T-69-17 | Worker skips the key cross-check, still enforces allowances (D-19) | unit | `cargo test -p paladin-ai --lib run_api_wiring --offline` | ✅ | ⬜ pending |
| 69-07-T1/T2 | 69-07 | 2 | HYG-07 | T-69-19 | Agent-runtime, trace, engine, node-cache overlays map-fed; zero mutations | unit | `cargo test -p paladin-ai --lib config:: --offline` | ✅ | ⬜ pending |
| 69-08-T1..T3 | 69-08 | 2 | HYG-07 | T-69-21 | Ten run/waypoint/schedule/webhook/web-server overlays map-fed; zero mutations | unit | `cargo test -p paladin-ai --lib config:: --offline` | ✅ | ⬜ pending |
| 69-09-T1 | 69-09 | 2 | HYG-09 | T-69-23, T-69-25 | Explicit notifications opt-in refused with `NotificationSetupError`; no block boots as today (D-15, D-20) | unit | `cargo test -p paladin-ai --features notifications --lib --offline -- config::setup config::notifications` | ✅ | ⬜ pending |
| 69-09-T2/T3 | 69-09 | 2 | HYG-07 | T-69-24 | Storage, herald, citadel, queue overlays map-fed; zero mutations and direct reads | unit | `cargo test -p paladin-ai --lib config:: --offline` | ✅ | ⬜ pending |
| 69-10-T1 | 69-10 | 2 | HYG-02, HYG-03 | T-69-26, T-69-27, T-69-28 | `${` in the final secret refused; YAML placeholder + real env boots; empty env keeps the YAML secret (D-01..D-03) | unit | `cargo test -p paladin-ai --lib config::treasurer --offline` | ✅ | ⬜ pending |
| 69-10-T2/T3 | 69-10 | 2 | HYG-07, HYG-02 | — | Treasurer tests map-fed; docs say the placeholder is refused | unit + doc gates | `cargo test -p paladin-ai --test config_example_roundtrip --offline && make check-doc-config` | ✅ | ⬜ pending |
| 69-11-T1/T2 | 69-11 | 2 | HYG-07 | T-69-29 | Run-API wiring tests take the key from Settings (A2 spike); store builders read a lookup | unit | `cargo test -p paladin-ai --lib run_api_wiring --offline` | ✅ | ⬜ pending |
| 69-12-T1..T3 | 69-12 | 2 | HYG-07 | T-69-31 | No production env write; system log, provider factory, eval flag map-fed | unit + integration | `cargo test -p paladin-ai --test system_log_integration --offline`; `cargo test -p paladin-llm --lib provider_factory --offline` | ✅ | ⬜ pending |
| 69-13-T1..T3 | 69-13 | 3 | HYG-07 | T-69-34, T-69-35 | Server loads settings from a lookup, guard deleted; cadence/provisioner/e2e/settings tests map-fed | bin + integration | `cargo test -p paladin-ai --features web-server --bin paladin-server --offline`; `cargo test -p paladin-ai --test unit --offline` | ✅ | ⬜ pending |
| 69-14-T1/T2 | 69-14 | 3 | HYG-07 | T-69-36 | CLI export `_with_env`; subprocess env scoped to children | integration | `cargo test -p paladin-ai --test cli --offline` | ✅ | ⬜ pending |
| 69-15-T1 | 69-15 | 3 | HYG-04 | T-69-38, T-69-39 | Worker manifests reference no server Secret; worker config has no `http.auth`; role set (D-05..D-08) | shell gate | `bash tests/scripts/check-worker-secrets_test.sh` | ❌ W0 (created here) | ⬜ pending |
| 69-15-T2 | 69-15 | 3 | HYG-04, HYG-02 | T-69-40 | Every shipped config boots clean, planted placeholder fires (D-04) | integration | `cargo test -p paladin-ai --test shipped_config_boot_test --offline` | ❌ W0 (created here) | ⬜ pending |
| 69-16-T1/T2 | 69-16 | 4 | HYG-07, HYG-04 | T-69-42, T-69-44 | Real tree `STATUS: OK`; both gates in `check-gates` and CI | shell gate | `./scripts/check-env-mutation.sh && make check-gates` | ✅ | ⬜ pending |
| 69-17-T1/T2 | 69-17 | 5 | HYG-01..HYG-09 | T-69-45, T-69-46 | MIGRATION/CHANGELOG rows; API baseline refreshed; full phase gate | gates | `make check-migration-allowlist && make api-surface && make check-gates && make security` | ✅ | ⬜ pending |
| 69-18-T1 | 69-18 | 6 | HYG-07 (G-69-3) | — | All-features rustdoc passes under `-D warnings`; both causes fixed, the masked one included | doc gate | `make doc-check` | ✅ | ⬜ pending |
| 69-18-T2 | 69-18 | 6 | HYG-04 (G-69-3) | T-69-48, T-69-49 | Shipped-config test passes in the Docker image's tree shape and still fails on a checkout missing any shipped file (D-04); the Docker job itself is confirmed only by CI | integration | `cargo test -p paladin-ai --test shipped_config_boot_test --offline`, then the same target in the image-shaped tree from the plan | ✅ (tests added) | ⬜ pending |
| 69-19-T1 | 69-19 | 7 | HYG-09 (G-69-4) | T-69-50 | `Settings::default()` is not an opt-in; an explicit opt-in is still refused (D-22) | unit | `cargo test -p paladin-ai --offline --features notifications --lib -- config::setup config::notifications config::settings config::user_config` | ✅ (tests added) | ⬜ pending |
| 69-19-T2/T3 | 69-19 | 7 | HYG-09 (G-69-4) | T-69-51, T-69-52 | MIGRATION and CHANGELOG match the code; records closed; every local gate green on the final tree | gates | `make doc-check && make api-surface && make check-gates && make security` | ✅ | ⬜ pending |
| 69-20-T1 | 69-20 | 8 | HYG-07 (CR-01) | T-69-53, T-69-54, T-69-55, T-69-56 | A non-Unicode variable never prints its value: one without the `APP_` prefix is ignored, an `APP_*` one is refused by name | CLI subprocess + unit | `cargo test -p paladin-ai --offline --features cli --test cli && cargo test -p paladin-ai --offline --lib config::settings` | ❌ W0 (created here) | ⬜ pending |
| 69-20-T2 | 69-20 | 8 | HYG-07 (CR-01) | T-69-57 | MIGRATION M-B-97 and CHANGELOG describe the change; credential review recorded; WR-05 kept open; every local gate green | gates | `make doc-check && make api-surface && make check-gates && make security` | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `crates/paladin-content` News API tests with a base-URL seam (header, redirect, error, `Debug`) — HYG-01
- [ ] `tests/scripts/check-env-mutation_test.sh` plus fixtures — HYG-07
- [ ] `tests/scripts/check-worker-secrets_test.sh` plus fixtures — HYG-04
- [ ] A pure onboarding validation-summary function with unit tests — HYG-06
- [ ] Spike: one `run_api_wiring` test with a literal provider key and no env (research assumption A2) — HYG-07 (69-11 Task 1)
- [ ] A worker-role boot test in the `paladin-server.rs` tests — HYG-04 (69-06 Task 1)

Each Wave 0 item is created by the first task that needs it (listed in the map above), RED before GREEN.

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
