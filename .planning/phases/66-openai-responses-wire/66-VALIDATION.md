---
phase: 66
slug: openai-responses-wire
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-10
---

# Phase 66 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `66-RESEARCH.md` §"Validation Architecture". Task IDs are filled in once the plans exist.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust `cargo test` (unit, `mockito` 1.7.2 scripted vendor, golden files); coverage floor 82 % workspace lines in CI |
| **Config file** | `crates/paladin-llm/Cargo.toml` (default features `openai`, `mock`; `vision` for vision tests) |
| **Quick run command** | `cargo test -p paladin-llm --lib openai:: registry:: config::` |
| **Full suite command** | `cargo test -p paladin-llm --all-features --lib`, then `cargo test -p paladin-ai --test provider_swap_matrix --test config_example_roundtrip`, `make check-gates`, `make api-surface`, `scripts/check-semver.sh --package paladin-llm` |
| **Estimated runtime** | Not measured in this session (warm `target/`; record at the first task commit) |

---

## Sampling Rate

- **After every task commit:** Run `cargo test -p paladin-llm --lib openai::` (plus the touched module's filter) and `cargo fmt --check`
- **After every plan wave:** Run `cargo test -p paladin-llm --all-features --lib`, `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings`, the swap matrix and the config round-trip tests
- **Before `/gsd-verify-work`:** Full `cargo test`, `make clean-code`, `make api-surface`, `scripts/check-semver.sh`, `make security`, `make check-doc-config`, and CI coverage at or above 82 %
- **Max feedback latency:** Not measured (set after the first task commit records the quick-run time)

---

## Per-Task Verification Map

Task IDs, plans and waves are assigned by the planner. The rows below are the requirement-level contract each task row must trace to.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| TBD | TBD | 0 | RESP-01 | — | Chat request bytes unchanged for all seeded ids plus an unprofiled id, stream and non-stream; selector truth table | golden + unit | `cargo test -p paladin-llm --lib openai::wire openai::adapter::golden` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | PROV-05 | — | `generate` over `/responses` returns text, served model and usage once | mockito | `cargo test -p paladin-llm --lib openai::responses::generate` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | RESP-02 | — | One terminal event per stream; EOF without terminal, `error` event, malformed frame and over-long line are errors, never a truncated success | mockito chunked body | `cargo test -p paladin-llm --lib openai::responses::stream` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | RESP-03 | TBD | Body has `store:false` and no `previous_response_id`, `conversation`, `background` or tool keys; applies to vision too | unit | `cargo test -p paladin-llm --lib openai::responses::request` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | RESP-04 | TBD | Usage mapped once, reasoning tokens not added again, a billed error priced and settled exactly once | unit + integration | `cargo test -p paladin-llm --lib openai::responses::usage`; `cargo test -p paladin-ai --test provider_swap_matrix` | partial | ⬜ pending |
| TBD | TBD | TBD | RESP-05 | TBD | Post-send failure sends exactly one request; only pre-send failures retry; per-model and default timeout applied; Aegis and fallback do not retry or hop | mockito + core/fallback tests | `cargo test -p paladin-llm --lib openai::responses::retry fallback::` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | RESP-06 | — | Typed error names `llm.openai.models.<id>.wire: responses`; the D-09/D-11 reading is pinned | unit | `cargo test -p paladin-llm --lib openai::adapter::wire_error` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | RESP-07 | — | Vision dispatch on the Responses wire; flat `json_schema`; `detail` always sent | unit (`--features vision`) | `cargo test -p paladin-llm --features vision --lib openai::vision` | partial | ⬜ pending |
| TBD | TBD | TBD | RESP-08 | — | Summary opt-in sets the body field and fills `reasoning`; off leaves it `None`; unknown level refused at config load; vendor refusal is a typed error | unit + config | `cargo test -p paladin-llm --lib registry:: config::layers::` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | RESP-09 | TBD | Probe record sections and key-shape scan; seeded rows match the transcript; Treasurer refuses an unpriced pro id and admits a priced one; adapter-direct call returns `cost: None` | script + unit | `./scripts/check-key-shapes.sh`; `cargo test -p paladin-llm --lib registry::`; `cargo test -p paladin-ai --lib treasurer::` | ❌ W0 / tail plan | ⬜ pending |
| TBD | TBD | TBD | RESP-10 | — | Docs cover the wire, the `store` default and timeout behaviour; no stale sentences; drift tests pass | docs gates | `make check-doc-config`; `cargo test -p paladin-llm --lib registry::switching_page_tests registry::reasoning_page_tests` | partial | ⬜ pending |
| TBD | TBD | TBD | (cross) | — | Conformance suite instantiated for the Responses wire; new error variant's transience, billed carriage and labels | conformance + unit | `cargo test -p paladin-llm --lib conformance`; `cargo test -p paladin-ports --lib llm_port`; `cargo test -p paladin-battalion --lib llm_failure llm_decision` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] Golden chat-request pins captured before any source edit: every seeded id plus one unprofiled id, stream false and true (RESP-01)
- [ ] `openai/wire.rs` selector tests; `openai/responses.rs` request, parse, stream, usage, retry and timeout test modules
- [ ] Conformance fixture for the Responses wire
- [ ] `paladin-ports` unit tests and `# Examples` for the new `LlmError` variant; `paladin-battalion` label/origin arms
- [ ] `config::layers` tests for the three new keys on a non-openai provider and for YAML parse errors
- [ ] Treasurer `ModelUnpriced` test for a pro id; adapter-direct `cost: None` test
- [ ] `66-SEED-PROBE.md` template and the Responses probe mode of `live_vendor_smoke` with dry-run tests

No new framework install is needed.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Dated live probe of the pro ids under the owner's spend ceiling | RESP-09 | Needs an OpenAI key with pro-tier access and spends money; owner-run (ADR-0061) | Follow the probe plan: dry-run call counts, owner `checkpoint:decision` on candidates and ceiling, owner runs the live probe, raw transcript stays outside the tree |
| Post-probe rulings: seeded model rows, price rows, final default timeout, accepted summary levels | RESP-09, D-02, D-08, D-14 | Owner-attested values; no agent fetches or recalls prices | Owner supplies values with source and date at the post-probe checkpoint; the tail plan applies them |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency recorded and acceptable
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
