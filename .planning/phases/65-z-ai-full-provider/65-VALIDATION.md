---
phase: 65
slug: z-ai-full-provider
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-09
---

# Phase 65 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `65-RESEARCH.md` § Validation Architecture.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust libtest via `cargo test` (`tokio::test`), `mockito` 1.7.2 wire mocks, `serial_test`, shell guard tests under `tests/scripts/` |
| **Config file** | none per crate; `[[test]] provider_swap_matrix` has `required-features = ["llm-all"]` (`Cargo.toml:452-456`); coverage floor 82% workspace lines (`cargo llvm-cov --fail-under-lines`, ADR-0006) |
| **Quick run command** | `cargo test -p paladin-llm --no-default-features --features zai --lib zai` and `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory` |
| **Full suite command** | `cargo test -p paladin-llm --all-features --lib`, then `cargo test -p paladin-ai --features llm-all,web-server --test provider_swap_matrix --test config_example_roundtrip`, then `make check-gates test-shell-guards api-surface` and `make security` |
| **Estimated runtime** | quick run: about 4 minutes cold in the research sandbox, seconds warm |

---

## Sampling Rate

- **After every task commit:** Run the quick command for the touched module plus `cargo fmt --check` and `cargo clippy -p paladin-llm --features zai -- -D warnings`
- **After every plan wave:** Run `cargo test -p paladin-llm --all-features --lib`, the swap matrix, the roundtrip test, `bash scripts/check-migration-allowlist.sh`, `make check-gates`
- **Before `/gsd-verify-work`:** Full suite plus `make security`, `make api-surface`, `scripts/check-semver.sh` for `paladin-llm` and `paladin-ai`, and coverage at or above the 82% workspace floor must be green. The ZAI-05 transcript and seeded rows are verified separately after the operator gate.
- **Max feedback latency:** 240 seconds (cold); seconds when warm

---

## Per-Task Verification Map

Task IDs are assigned by the planner; the requirement-level map below is the contract each task row must trace to. Where this table and a PLAN.md differ, the PLAN.md command is the one to run.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| TBD | TBD | TBD | ZAI-01 | TBD | `llm.zai` block deserialises; `get_provider_config("zai"/"ZAI")` returns it; factory builds from the block with `${ZAI_API_KEY}` and from the env fallback; an unset placeholder is a named error that does not echo a key | unit | `cargo test -p paladin-llm --no-default-features --features zai --lib config::llm provider_factory::tests::from_config` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | ZAI-01 | — | MIGRATION 12.2 row, allowlist entries and crate-wide allows are set-equal | shell guard | `bash scripts/check-migration-allowlist.sh && bash tests/scripts/check-migration-allowlist_test.sh` | ✅ (new rows) | ⬜ pending |
| TBD | TBD | TBD | ZAI-01 | — | Semver gate reports a non-zero check count with the allow in force | gate | `bash scripts/check-semver.sh` (per package) | ✅ | ⬜ pending |
| TBD | TBD | TBD | ZAI-02 | — | The three vacuity-guard tests pass z.ai-only | unit | `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory` | ✅ (helpers edited) | ⬜ pending |
| TBD | TBD | TBD | ZAI-02 | — | z.ai in the swap matrix (case macros, `PROVIDERS` 10, `matrix_covers_every_provider`) | integration | `cargo test -p paladin-ai --features llm-all --test provider_swap_matrix` | ✅ (rows added) | ⬜ pending |
| TBD | TBD | TBD | ZAI-02 | — | Example and full fixture carry `llm.zai`; the exact key set includes `zai` | integration | `cargo test -p paladin-ai --test config_example_roundtrip` | ✅ (edited) | ⬜ pending |
| TBD | TBD | TBD | ZAI-02 | — | The shipped example builds an agent per compiled provider including z.ai | unit | `cargo test -p paladin-ai --lib --features web-server,llm-all the_shipped_example_config_builds_every_agent_it_describes` | ✅ (skip removed) | ⬜ pending |
| TBD | TBD | TBD | ZAI-03 | — | `sensitive` maps to `ContentFilter` (buffered and streamed); `model_context_window_exceeded` does not map to `Length` and carries no `Length` advice | unit | `cargo test -p paladin-llm --features zai --lib compat::engine zai::adapter response_guards` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | ZAI-04 | TBD | Quota 429 (both documented body shapes, elided body) is a permanent usage-limit error with one HTTP call and no Cadence gate; rate/capacity and unknown codes stay rate-limited and record a gate; a key echoed in the body is redacted | unit (mockito + paused tokio + in-memory cadence port) | `cargo test -p paladin-llm --features zai --lib zai::adapter cadence` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | ZAI-05 | — | Harness gap closure appears in `--dry-run` and the offline unit tests | unit + dry-run | `make test-llm-examples` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | ZAI-05 | TBD | A dated, scrubbed probe transcript exists; every seeded row, effort profile, stop cap and default cites it; `PROBE_DATES` carries its date | doc + unit | `cargo test -p paladin-llm --all-features --lib registry::seeded_tests` | ❌ operator gate | ⬜ pending |
| TBD | TBD | TBD | ZAI-06 | — | No "is not read" statement remains; docs rows for z.ai match the adapters | unit (drift) + grep | `cargo test -p paladin-llm --all-features --lib switching_page_tests reasoning_page_tests` | ✅ (edited) | ⬜ pending |
| TBD | TBD | TBD | ZAI-06 | — | The unread-pin test is gone | grep | `grep -rn "a_zai_yaml_section_still_loads_but_is_not_read" crates` returns nothing | n/a | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `65-SEMVER-MEASUREMENT.md` — `cargo-semver-checks` run for `paladin-llm` and `paladin-ai` with the field added (research assumption A1: the facade run did not finish)
- [ ] `crates/paladin-llm/src/config/llm.rs` — unit tests for the block and the generic `default_provider: "zai"` validation
- [ ] z.ai buffered and stream tests for `sensitive` and `model_context_window_exceeded`, plus engine arm tests in `compat/engine.rs`
- [ ] z.ai 429 tests (quota, rate, unknown code, body shapes, elided body, redaction) and one Cadence no-gate test
- [ ] Harness: stop-2 and stop-4 probe kinds and a quota-capture procedure, with offline tests and `--dry-run` output
- [ ] `65-SEED-PROBE.md` header template (provenance, runs table, scrub check) following `50.1-SEED-PROBE.md`
- [ ] Framework install: none (all frameworks present)

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Dated live probe against z.ai (stop-sequence cap, quota-body shapes, default model) | ZAI-05 | Needs the owner's `ZAI_API_KEY` and real spend; a quota body cannot be provoked on demand (ADR-0061) | Run `crates/paladin-llm/examples/live_vendor_smoke.rs` in `--probe` mode per the tail plan, scrub the transcript, record it as `65-SEED-PROBE.md`; seed rows only from that transcript |
| Re-verify the 429 balance-versus-rate mapping against captured bodies | ZAI-04 | The split is an inference from documentation until real bodies exist | Compare captured body codes to the override table; record agreement or the correction in the probe file |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 240s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
