---
phase: 65
slug: z-ai-full-provider
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
created: 2026-12-10
---

# Phase 65 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.
> Register authored at plan time (65-01..65-12 `<threat_model>` blocks); ASVS L1, block_on `high`.
> Verified at L1 (grep-depth) against the implementation; no SUMMARY raised a new threat flag.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| operator YAML / env -> `LlmConfig.zai` | API key enters a config type that is Debug-formatted, serialised and logged elsewhere | credential (high) |
| `${ZAI_API_KEY}` placeholder -> bearer header | An unresolved placeholder could be sent as the credential | credential (high) |
| published paladin-llm / paladin-ai -> downstream users | New field on a constructible struct is a compile break | public API surface |
| vendor 2xx body -> shared engine | Finish string is untrusted vendor text deciding error vs answer | untrusted vendor text |
| engine -> treasury ledger | A billed response mapped to an unbilled error loses recorded spend | billing data |
| vendor 429 body -> override -> Cadence / fallback / retry | Untrusted JSON decides permanent halt vs pacing and chain routing | untrusted vendor JSON |
| vendor body -> error text / transcript | Bodies may echo the configured key | credential echo (high) |
| operator key -> harness -> z.ai | Real credential and real spend cross to the vendor | credential, spend |
| raw transcript -> committed evidence / seeded registry rows | Vendor text becomes tracked files and request-shaping defaults | untrusted text, defaults |
| shipped example / docs / release notes -> operators | Text copied into real deployments and used for spend/fallback decisions | configuration guidance |
| final tree -> release | Seal requires security and lint gates green | dependency graph |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-65-01 | Information disclosure | `LlmConfig` Debug/serialisation with z.ai block | high | mitigate | `LlmProviderConfig` redacts Debug, `api_key` skip_serializing; test `a_zai_block_key_never_reaches_debug_or_serialised_output` (crates/paladin-llm/src/config/llm.rs) | closed |
| T-65-02 | Spoofing / disclosure | placeholder resolution in `zai_from_layers` | high | mitigate | `SecretSource::MissingEnv` named error; tests `zai_llm_block_from_yaml_builds_the_adapter_and_reaches_the_mock_wire`, `zai_unset_placeholder_is_a_named_error_and_not_configured` (provider_factory.rs) | closed |
| T-65-03 | Tampering (config confusion) | env vs block precedence | medium | mitigate | Tests `zai_env_never_overrides_the_block_end_to_end`, `zai_block_without_base_url_reaches_the_zai_base_url_variable` (provider_factory.rs); MIGRATION rows | closed |
| T-65-04 | Elevation of privilege (governance) | crate-wide allow in crates/paladin-llm/Cargo.toml | medium | mitigate | Only `constructible_struct_adds_field` allowed; mirrored entry with justification in `.cargo/semver-checks-allowlist.toml` (retired at 0.12.0 re-pin) | closed |
| T-65-05 | Information disclosure | credential forwarded on redirect | medium | accept | `redirect_policy: Policy::none()` (zai/adapter.rs:569); test `a_redirect_is_not_followed_and_the_second_host_is_never_contacted` | closed |
| T-65-06 | Repudiation (lost spend) | `map_finish_reason` for `model_context_window_exceeded` | medium | mitigate | Test `zai_context_window_exceeded_with_empty_text_is_a_billed_empty_completion_without_length_advice` (zai/adapter.rs) | closed |
| T-65-07 | Tampering | vendor-supplied finish string | low | mitigate | Closed exact-match arms; test `map_finish_reason_matches_exact_wire_strings_only` (compat/engine.rs) | closed |
| T-65-08 | Denial of service (masked failure) | `sensitive` with empty text now `Ok` | low | accept | Matches `content_filter` contract; MIGRATION 12.1 row | closed |
| T-65-09 | Information disclosure | `stop_check` cell rendering | medium | mitigate | Test `stop_check_cell_never_echoes_response_text` (examples/live_vendor_smoke.rs) | closed |
| T-65-10 | Information disclosure | business code from flat error body | medium | mitigate | Rendered via `excerpt(.., &built.api_key)` redact-then-bound path (65-03) | closed |
| T-65-11 | Denial of wallet | new stop probes add calls | low | mitigate | Dry-run call counts and owner-approved ceiling recorded in 65-SEED-PROBE.md (65-09 SUMMARY) | closed |
| T-65-12 | Tampering (evidence) | 65-SEED-PROBE.md template | low | mitigate | Template valueless; single-source rule written in (65-03) | closed |
| T-65-13 | Elevation of privilege (governance) | root `Cargo.toml` crate-wide allow | medium | mitigate | No facade allow written (65-04 SUMMARY; 65-SEMVER-MEASUREMENT.md) | closed |
| T-65-14 | Denial of service (build volume) | local facade semver run | medium | mitigate | Disk 35G before/after, nothing under `target/` deleted (65-04 SUMMARY) | closed |
| T-65-15 | Repudiation | register marker | low | mitigate | Owner option id and reason quoted in 65-SEMVER-MEASUREMENT.md and 65-04 SUMMARY | closed |
| T-65-16 | Tampering / DoS | `zai_error_override` | medium | mitigate | Status-gated to 429, closed list, strict digit/`u32` rules (zai/adapter.rs:282) | closed |
| T-65-17 | Information disclosure | error built from quota body | high | mitigate | Reads only redacted `diagnostic_excerpt`; `regain_hint: None` (zai/adapter.rs:291); key-echo test on quota path | closed |
| T-65-18 | DoS (fleet pacing) | Cadence on balance wall | medium | mitigate | `note_failure` ignores all but `RateLimitExceeded` (cadence.rs:288); tracer asserts gate clear | closed |
| T-65-19 | Repudiation (behaviour change) | fallback chains with z.ai | medium | mitigate | Contrast test (quota no hop, 1302 hops); MIGRATION 12.1 row; docs cell labelled inferred | closed |
| T-65-20 | Information disclosure | config.example.yml and full fixture | medium | mitigate | `${ZAI_API_KEY}` placeholder only; `check-key-shapes.sh` OK (0 shapes, 2026-12-10); `serialised_settings_carry_no_llm_api_key_and_no_webhook_secret` | closed |
| T-65-21 | Repudiation (misleading docs) | example comment | low | mitigate | Comment states probe date, profiled models and per-field fallback rule (post-probe update by 65-12) | closed |
| T-65-22 | Tampering (test weakening) | swap-matrix shared cases | low | mitigate | No name-keyed branch; stop expectation derived from declared profile (65-06) | closed |
| T-65-23 | Repudiation (overclaimed evidence) | z.ai docs rows | medium | mitigate | `unverified` / fallback labels; drift tests hold rows to adapter (65-07) | closed |
| T-65-24 | Tampering (docs drift) | the two docs pages | low | mitigate | Ten-provider drift tests (65-07) | closed |
| T-65-25 | Repudiation (unannounced change) | quota 429, finish reasons, newly read section | medium | mitigate | MIGRATION 12.1 rows, 12.8 steps, CHANGELOG `### Changed` (65-08) | closed |
| T-65-26 | Information disclosure | docs YAML snippet | low | mitigate | `${ZAI_API_KEY}`; `make check-doc-config`; `check-key-shapes` in `make check-gates` | closed |
| T-65-27 | Repudiation (overclaimed evidence) | README and reference pages | low | mitigate | Unverified/unprofiled statements kept (65-08 acceptance greps) | closed |
| T-65-28 | Denial of wallet | live probe | medium | mitigate | Run inside owner-approved 140-call ceiling, all exit 0 (65-09 SUMMARY) | closed |
| T-65-29 | Information disclosure | raw transcript | high | mitigate | Raw transcript kept untracked outside the repo; never committed (65-09/65-10 SUMMARY); key-shapes gate OK | closed |
| T-65-30 | Elevation of privilege / abuse | quota-body provocation | medium | mitigate | Only owner-approved method (a) run (65-09 SUMMARY) | closed |
| T-65-31 | Spoofing (evidence) | transcript provenance | low | mitigate | `date (UTC):` / `commit:` lines quoted in provenance header (65-10) | closed |
| T-65-32 | Information disclosure | 65-SEED-PROBE.md | high | mitigate | Scratch-copy scrub with firing scanner; raw file never committed; `check-key-shapes.sh` OK (65-10 SUMMARY) | closed |
| T-65-33 | Tampering (evidence) | `seeded::ZAI` rows | medium | mitigate | `// Source: 65-SEED-PROBE.md ... (2026-12-09)` per row (registry/seeded.rs:3198+); test `zai_seed_matches_the_transcript` | closed |
| T-65-34 | Repudiation | owner rulings | low | mitigate | Recorded verbatim under `## Owner rulings` in 65-SEED-PROBE.md | closed |
| T-65-35 | Information disclosure | `regain_hint` from vendor message | high | mitigate | Not ruled; `regain_hint` stays `None`, no vendor text reaches operators (65-11 SUMMARY; zai/adapter.rs:291) | closed |
| T-65-36 | Tampering (evidence) | default model, stop cap, effort | medium | mitigate | Each change cites a transcript row (65-11) | closed |
| T-65-37 | Denial of wallet | default model change | low | mitigate | Owner choice on recorded evidence (ADR-0061); MIGRATION row (65-12) | closed |
| T-65-38 | Repudiation (overclaimed evidence) | post-probe docs and CHANGELOG | medium | mitigate | Entries cite 65-SEED-PROBE.md and date; unverified quota label kept (65-12 SUMMARY) | closed |
| T-65-39 | Tampering (supply chain) | dependency graph at seal | medium | mitigate | `make security` exit 0, cargo-deny all ok (65-12 gate 11); no package added | closed |
| T-65-40 | Information disclosure | committed tree | medium | mitigate | `make check-gates` incl. `check-key-shapes` and `check-first-log-line` (65-12 gate 6); re-run 2026-12-10 OK | closed |
| T-65-SC | Tampering | package installs | low | accept | No package installed this phase (65-RESEARCH Package Legitimacy Audit) | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-65-01 | T-65-05 | Control unchanged: z.ai preset never follows redirects (`Policy::none()`), test-pinned; this phase only adds YAML as a second way to set `base_url` | plan 65-01 threat model | 2026-12-09 |
| AR-65-02 | T-65-08 | `sensitive` with empty text returns `Ok` matching the existing `content_filter` contract; finish reason is on the response; MIGRATION 12.1 announces it | plan 65-02 threat model | 2026-12-09 |
| AR-65-03 | T-65-SC | No package was installed in any plan of this phase | plans 65-01..65-12 threat models | 2026-12-09 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-10 | 41 | 41 | 0 | /gsd-secure-phase 65 (orchestrator, L1 grep verification; short-circuit: plan-time register, ASVS 1) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-10
