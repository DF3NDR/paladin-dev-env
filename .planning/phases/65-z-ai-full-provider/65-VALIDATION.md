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
| 65-01-T1 | 65-01 | 1 | ZAI-01 | T-65-01, T-65-02 | `llm.zai` block deserialises; `get_provider_config("zai"/"ZAI")` returns it; factory builds from the block with `${ZAI_API_KEY}` (tracer to the mock wire); Debug and serialisation never carry the key | unit | `cargo test -p paladin-llm --features zai --lib -- config::llm provider_factory` | ❌ W0 | ⬜ pending |
| 65-01-T2 | 65-01 | 1 | ZAI-01 | T-65-02, T-65-03 | Env fallback per field, block wins over env, unset placeholder is a named error and not configured; provider-to-field invariant | unit | `cargo test -p paladin-llm --features zai --lib provider_factory` | ❌ W0 | ⬜ pending |
| 65-01-T1, 65-04-T3 | 65-01, 65-04 | 1, 2 | ZAI-01 | T-65-04, T-65-13 | MIGRATION 12.2 rows (paladin-llm Y; facade Y or N per measurement and owner decision), allowlist entries and crate-wide allows are set-equal | shell guard | `./scripts/check-migration-allowlist.sh` | ✅ (new rows) | ⬜ pending |
| 65-01-T1, 65-04-T1 | 65-01, 65-04 | 1, 2 | ZAI-01 | T-65-04, T-65-14 | Semver gate fails with the measured lint before the allow and exits 0 with a non-zero check count after it (paladin-llm locally; paladin-ai locally only with at least 12G free, else via the owner) | gate | `CARGO_INCREMENTAL=0 SEMVER_PRUNE_LOCAL_CACHE=1 ./scripts/check-semver.sh --package paladin-llm` (and `--package paladin-ai`) | ✅ | ⬜ pending |
| 65-01-T2 | 65-01 | 1 | ZAI-02 | — | The three vacuity-guard tests pass z.ai-only | unit | `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory` | ✅ (helpers edited) | ⬜ pending |
| 65-06-T2 | 65-06 | 2 | ZAI-02 | T-65-22 | z.ai in the swap matrix (five case macros, `PROVIDERS` 10, `matrix_covers_every_provider`), no name-keyed skip | integration | `cargo test -p paladin-ai --features llm-all --test provider_swap_matrix` | ✅ (rows added) | ⬜ pending |
| 65-06-T1 | 65-06 | 2 | ZAI-02, ZAI-06 | T-65-20 | Example and full fixture carry `llm.zai`; the exact secret-path set has ten paths including `llm.zai.api_key` | integration | `cargo test -p paladin-ai --test config_example_roundtrip` | ✅ (edited) | ⬜ pending |
| 65-06-T1 | 65-06 | 2 | ZAI-02 | — | The shipped example builds an agent per compiled provider including z.ai | unit | `cargo test -p paladin-ai --lib --features web-server,llm-all the_shipped_example_config_builds_every_agent_it_describes` | ✅ (skip removed) | ⬜ pending |
| 65-02-T1, 65-02-T2 | 65-02 | 1 | ZAI-03 | T-65-06, T-65-07 | `sensitive` maps to `ContentFilter` (buffered and streamed, empty text stays `Ok`); `model_context_window_exceeded` maps to a named `Error`, never `Length`, empty text is a billed `EmptyCompletion` without `max_tokens` advice; exact-match only | unit | `cargo test -p paladin-llm --features zai --lib -- zai::adapter compat::engine response_guards` | ❌ W0 | ⬜ pending |
| 65-05-T1, 65-05-T2 | 65-05 | 2 | ZAI-04 | T-65-16, T-65-17, T-65-18, T-65-19 | Quota 429 (fourteen listed codes, both body shapes, cut body) is a permanent usage-limit error with one HTTP call, no Cadence gate and no fallback hop; 1302, 1305, unknown and unreadable codes stay rate-limited and record a gate; status and code-list edges; a key echoed in the body never reaches the error | unit (mockito + in-memory cadence port + fallback) | `cargo test -p paladin-llm --features zai --lib -- zai::adapter cadence fallback` | ❌ W0 | ⬜ pending |
| 65-03-T1, 65-03-T2 | 65-03 | 1 | ZAI-05 | T-65-09, T-65-10 | Harness probes stop counts 1, 2, 4, 5 with an honoured check and reads both z.ai error shapes, shown in `--dry-run` and the offline unit tests; probe template exists with no values | unit + dry-run | `make test-llm-examples` | ❌ W0 | ⬜ pending |
| 65-09-T1, 65-09-T2, 65-09-T3, 65-10-T1, 65-10-T2 | 65-09, 65-10 | 4, 5 | ZAI-05 | T-65-28, T-65-29, T-65-32, T-65-33 | A dated, scrubbed probe transcript exists; every seeded row cites it; `PROBE_DATES` carries its date; owner approvals and rulings are recorded | doc + unit | `cargo test -p paladin-llm --all-features --lib -- registry::` | ❌ operator gate | ⬜ pending |
| 65-11-T1, 65-11-T2 | 65-11 | 6 | ZAI-05, ZAI-04 | T-65-35, T-65-36 | Owner rulings applied exactly (stop cap, effort through an existing wire, quota list, default model); unchanged items byte-identical | unit | `cargo test -p paladin-llm --all-features --lib` and `cargo test -p paladin-ai --test config_example_roundtrip` | ❌ operator gate | ⬜ pending |
| 65-07-T1, 65-07-T2 | 65-07 | 3 | ZAI-06 | T-65-23, T-65-24 | Docs tables carry z.ai rows matching the adapter (fallback and unverified before the probe); no environment-only statement remains on the two pages | unit (drift) | `cargo test -p paladin-llm --all-features --lib switching_page_tests` and `cargo test -p paladin-llm --all-features --lib reasoning_page_tests` | ✅ (edited) | ⬜ pending |
| 65-08-T1, 65-08-T2, 65-08-T3 | 65-08 | 3 | ZAI-06, ZAI-01, ZAI-03, ZAI-04 | T-65-25, T-65-26, T-65-27 | No "is not read" statement remains in shipped docs or code; MIGRATION 12.1/12.5/12.8 and both CHANGELOGs record every behaviour change | grep + gates | `make check-doc-config && make check-changelogs && ./scripts/check-migration-allowlist.sh` | ✅ (edited) | ⬜ pending |
| 65-01-T1 | 65-01 | 1 | ZAI-06 | — | The unread-pin test is gone | grep | `grep -rn "a_zai_yaml_section_still_loads_but_is_not_read" crates` returns nothing | n/a | ⬜ pending |
| 65-12-T1, 65-12-T2 | 65-12 | 7 | ZAI-05, ZAI-06 | T-65-38, T-65-39, T-65-40 | Post-probe docs and register state the real evidence; every local phase gate green on the final tree | gates | `make check-gates && make test-shell-guards && make api-surface && make security` | ✅ | ⬜ pending |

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
