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

Task IDs follow `<plan>-T<task>`. Waves come from the plans' `depends_on` (wave 1: 66-01 to 66-04; 2: 66-05; 3: 66-06 to 66-09; 4: 66-10; 5: 66-11, 66-12; 6: 66-13 owner gate; 7 to 9: evidence-gated tail 66-14 to 66-16).

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 66-01-T1 | 66-01 | 1 | RESP-09 | T-66-01, T-66-04 | Live run refuses past `--max-calls`; every probe body has `store: false` | example unit | `make test-llm-examples` | ❌ W0 | ⬜ pending |
| 66-01-T2 | 66-01 | 1 | RESP-09 | T-66-02 | Stream recorder and rows never print content | example unit | `make test-llm-examples` | ❌ W0 | ⬜ pending |
| 66-01-T3 | 66-01 | 1 | RESP-09 | — | Probe record template with ten sections and 19 items | script | `./scripts/check-key-shapes.sh` | ❌ W0 | ⬜ pending |
| 66-02-T1 | 66-02 | 1 | RESP-01 | T-66-05 | Chat request bytes pinned for every seeded id plus an unprofiled id, buffered and streamed, before any production edit | golden | `cargo test -p paladin-llm --lib openai::adapter::tests::golden` | ❌ W0 | ⬜ pending |
| 66-02-T2 | 66-02 | 1 | RESP-01 | T-66-06, T-66-07 | Plumbing extracted with no behaviour change; test module byte-identical | unit | `cargo test -p paladin-llm --all-features --lib openai::` | ✅ existing | ⬜ pending |
| 66-03-T1 | 66-03 | 1 | RESP-04, RESP-05 | T-66-08, T-66-09 | `PostSendFailure` is Permanent, carries its bill, no fallback hop, one LLM call through the retry middleware | unit | `cargo test -p paladin-ports --lib llm_port`; `cargo test -p paladin-llm --lib fallback::`; `cargo test -p paladin-ai --lib middleware::resilience` | ❌ W0 | ⬜ pending |
| 66-03-T2 | 66-03 | 1 | RESP-04 | T-66-10 | Labels render a fixed string, never the payload; surface gates pass | unit + gate | `cargo test -p paladin-battalion --lib llm_`; `make api-surface` | ❌ W0 | ⬜ pending |
| 66-04-T1 | 66-04 | 1 | RESP-01, RESP-05 | — | `wire` and `timeout_seconds` reach `OpenAIConfig.model_overrides` | unit | `cargo test -p paladin-llm --lib config::bridge` | ❌ W0 | ⬜ pending |
| 66-04-T2 | 66-04 | 1 | RESP-08 | T-66-11, T-66-12, T-66-13 | Keys refused outside `openai`; unprobed summary level refused at load; zero timeout refused | unit + config | `cargo test -p paladin-llm --all-features --lib config::` | ❌ W0 | ⬜ pending |
| 66-05-T1 | 66-05 | 2 | PROV-05, RESP-01, RESP-03 | T-66-15, T-66-16 | `generate` over `/responses` with usage once; selector truth table; `store: false`; no chaining keys | mockito | `cargo test -p paladin-llm --lib openai::responses`; `cargo test -p paladin-llm --lib openai::wire` | ❌ W0 | ⬜ pending |
| 66-05-T2 | 66-05 | 2 | RESP-05 | T-66-14, T-66-17, T-66-18 | Exactly one request on every post-send failure; pre-send retried; per-model and default timeout; no fallback hop | mockito + paused clock | `cargo test -p paladin-llm --lib openai::responses`; `cargo test -p paladin-llm --lib fallback::` | ❌ W0 | ⬜ pending |
| 66-06-T1 | 66-06 | 3 | RESP-07 | — | Flat `text.format` for JSON schema and JSON object | mockito | `cargo test -p paladin-llm --lib openai::responses` | ❌ W0 | ⬜ pending |
| 66-06-T2 | 66-06 | 3 | RESP-03 (D-20) | T-66-19, T-66-20 | Floor of 16 refused before HTTP; unprofiled sampling follows the adapter-wide fallback with no pre-probe mask (FA-02), override `not_sent` omits and records; vendor refusal not re-sent; stop never sent | unit + mockito | `cargo test -p paladin-llm --lib openai::responses::request` | ❌ W0 | ⬜ pending |
| 66-06-T3 | 66-06 | 3 | RESP-08 | T-66-21, T-66-22 | Summary field on opt-in; no tool, chaining, background or stop keys in any body | unit | `cargo test -p paladin-llm --lib openai::responses::request` | ❌ W0 | ⬜ pending |
| 66-07-T1 | 66-07 | 3 | RESP-04 | T-66-23 | `incomplete` with text is `Ok(Length)` with usage once | mockito | `cargo test -p paladin-llm --lib openai::responses` | ❌ W0 | ⬜ pending |
| 66-07-T2 | 66-07 | 3 | RESP-04 | T-66-24, T-66-25 | Status table; failed carries its bill; disagreeing total flagged; key never echoed; every message's text returned whatever its `phase` (FA-07); a reported cache-write count flagged `cache_write:...placement=unmeasured`, never placed (FA-08) | mockito + unit | `cargo test -p paladin-llm --lib openai::responses::parse`; `cargo test -p paladin-llm --all-features --lib usage_reconcile` | ❌ W0 | ⬜ pending |
| 66-07-T3 | 66-07 | 3 | RESP-08 | T-66-26 | Summaries only in `reasoning` when opted in; an opted-in refusal keeps its shared mapping and names the setting, no phrase matched (FA-09); never re-sent; `finish` delegates to `finish_with_summaries` | mockito | `cargo test -p paladin-llm --all-features --lib openai::` | ❌ W0 | ⬜ pending |
| 66-08-T1 | 66-08 | 3 | RESP-06 | T-66-27 | `wire: chat` honoured; measured 404 bodies give the typed error naming the fix; near-misses stay `ModelNotAvailable` | mockito | `cargo test -p paladin-llm --lib openai::` | ❌ W0 | ⬜ pending |
| 66-08-T2 | 66-08 | 3 | RESP-07, RESP-03, RESP-04 | T-66-28, T-66-29, T-66-30, T-66-58 | Vision over `/responses` with `detail` and `store: false`, settled only through the shared `responses::finish` (billed empty answer, unreconciled total flagged); chat vision bytes pinned | mockito (`vision`) | `cargo test -p paladin-llm --features vision --lib openai::vision` | ❌ W0 | ⬜ pending |
| 66-09-T1 | 66-09 | 3 | RESP-09, RESP-04 | T-66-32 | Adapter-direct pro call `cost: None` with warn-once; priced once; billed error priced once | mockito | `cargo test -p paladin-llm --lib pricing::` | ❌ W0 | ⬜ pending |
| 66-09-T2 | 66-09 | 3 | RESP-09 | T-66-31, T-66-33 | Treasurer refuses an unpriced pro id under a ceiling and admits a priced one | unit | `cargo test -p paladin-ai --lib treasurer::` | ❌ W0 | ⬜ pending |
| 66-10-T1 | 66-10 | 4 | RESP-02, RESP-04 | — | Deltas in order, one terminal item with usage once; chat stream unchanged; 32 MiB line cap labelled an unmeasured placeholder and pinned (FA-03) | mockito + unit | `cargo test -p paladin-llm --lib openai::responses::stream`; `cargo test -p paladin-llm --lib sse::` | ❌ W0 | ⬜ pending |
| 66-10-T2 | 66-10 | 4 | RESP-02, RESP-08 | T-66-34, T-66-35, T-66-36, T-66-37, T-66-38 | No terminal, `error` event, malformed frame, cut body, stall, over-long line: `PostSendFailure` after one request; streamed cache-write finding and every message's deltas as on the buffered path | mockito chunked body | `cargo test -p paladin-llm --all-features --lib` | ❌ W0 | ⬜ pending |
| 66-11-T1 | 66-11 | 5 | RESP-02, RESP-03, RESP-04, RESP-05 | T-66-39, T-66-40, T-66-41 | Conformance suite on the Responses wire incl. credential redaction and no-redirect | conformance | `cargo test -p paladin-llm --all-features --lib conformance` | ❌ W0 | ⬜ pending |
| 66-11-T2 | 66-11 | 5 | RESP-08, RESP-04 | T-66-58 | Summary opt-in round trip buffered and streamed; pro ids never reach chat; a Responses vision refusal carries its bill | mockito | `cargo test -p paladin-llm --all-features --lib responses_conformance_suite` | ❌ W0 | ⬜ pending |
| 66-12-T1 | 66-12 | 5 | RESP-10 | T-66-43, T-66-44 | Wire section, `store` default, timeout, interrupted-call guarantee; example config loads | docs gates | `make check-doc-config`; `cargo test -p paladin-ai --test config_example_roundtrip`; `cargo test -p paladin-llm --all-features --lib registry::switching_page_tests` | partial | ⬜ pending |
| 66-12-T2 | 66-12 | 5 | RESP-10 | T-66-42 | Pricing statement honest; registers complete | gates | `./scripts/check-migration-allowlist.sh`; `make check-changelogs`; `cargo test -p paladin-llm --all-features --lib registry::reasoning_page_tests` | partial | ⬜ pending |
| 66-13-T1..T3 | 66-13 | 6 | RESP-09 | T-66-45, T-66-46, T-66-47, T-66-48 | Planned runs recorded; owner approves bounds; owner-run probe, transcript outside the tree | script + manual | `./scripts/check-key-shapes.sh` | manual | ⬜ pending |
| 66-14-T1 | 66-14 | 7 | RESP-09 | T-66-49, T-66-50 | Scrubbed transcript is the seed source; pro rows pinned to it | script + unit | `./scripts/check-key-shapes.sh`; `cargo test -p paladin-llm --all-features --lib registry::` | tail plan | ⬜ pending |
| 66-14-T2 | 66-14 | 7 | RESP-09 | T-66-51 | Owner rulings and prices recorded verbatim with source and date | manual | — | manual | ⬜ pending |
| 66-15-T1 | 66-15 | 8 | RESP-05, RESP-08 | T-66-52, T-66-53 | Ruled timeout and summary levels, YAML to wire | unit | `cargo test -p paladin-llm --all-features --lib openai::wire`; `cargo test -p paladin-llm --all-features --lib config::` | tail plan | ⬜ pending |
| 66-15-T2 | 66-15 | 8 | RESP-09 | T-66-52 | Seeded-row window and output, Responses-only list, 404 phrases per ruling | unit | `cargo test -p paladin-llm --all-features --lib registry::`; `cargo test -p paladin-llm --all-features --lib openai::` | tail plan | ⬜ pending |
| 66-15-T3 | 66-15 | 8 | RESP-09 | T-66-52, T-66-54 | Neutral pre-probe readings replaced only on the owner's ruling: precise summary-refusal mapping (P-09), unprofiled sampling mask (P-08), line cap (P-06), `final_answer` filter (P-12), cache-write placement (P-04), incomplete usage; unchanged items byte-identical; stop-here changes nothing | unit | `cargo test -p paladin-llm --all-features --lib` | tail plan | ⬜ pending |
| 66-16-T1 | 66-16 | 9 | RESP-09 | T-66-55 | Owner-attested price rows load byte for byte; nothing compiled in | integration | `cargo test -p paladin-ai --test config_example_roundtrip` | tail plan | ⬜ pending |
| 66-16-T2 | 66-16 | 9 | RESP-10 | T-66-56 | Post-probe docs and registers, including which neutral readings still stand | gates | `make check-changelogs`; `./scripts/check-migration-allowlist.sh` | tail plan | ⬜ pending |
| 66-16-T3 | 66-16 | 9 | (all) | T-66-57 | Every phase gate on the final tree; manual credential review; RESP-08 configuration opt-in and RESP-09 recorded operator-gated (not complete) when the gate is deferred | gates | `make security && make check-gates && make api-surface && cargo test --workspace` | tail plan | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] Golden chat-request pins captured before any source edit: every seeded id plus one unprofiled id, stream false and true (RESP-01) — plan 66-02 Task 1
- [ ] `openai/wire.rs` selector tests; `openai/responses/` request, parse, stream, usage, retry and timeout test modules — plans 66-05, 66-06, 66-07, 66-10
- [ ] Conformance fixture for the Responses wire — plan 66-11
- [ ] `paladin-ports` unit tests and `# Examples` for the new `LlmError` variant; `paladin-battalion` label/origin arms — plan 66-03
- [ ] `config::layers` tests for the three new keys on a non-openai provider and for YAML parse errors — plan 66-04
- [ ] Treasurer `ModelUnpriced` test for a pro id; adapter-direct `cost: None` test — plan 66-09
- [ ] `66-SEED-PROBE.md` template and the Responses probe mode of `live_vendor_smoke` with dry-run tests — plan 66-01

No new framework install is needed.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Dated live probe of the pro ids under the owner's spend ceiling | RESP-09 | Needs an OpenAI key with pro-tier access and spends money; owner-run (ADR-0061) | Follow the probe plan: dry-run call counts, owner `checkpoint:decision` on candidates and ceiling, owner runs the live probe, raw transcript stays outside the tree |
| Post-probe rulings: seeded model rows, price rows, final default timeout, accepted summary levels, and each pre-probe neutral reading (summary-refusal mapping, unprofiled sampling, line cap, message phases, cache-write placement) | RESP-09, D-02, D-08, D-14, D-15 | Owner-attested values; no agent fetches or recalls prices; LOW/MEDIUM research items become behaviour only on probe evidence | Owner supplies values with source and date at the post-probe checkpoint; the tail plan applies them. If the gate is deferred, RESP-08's configuration opt-in (SC4) and RESP-09 are recorded operator-gated, not complete (plan 66-16 SUMMARY) |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency recorded and acceptable
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
