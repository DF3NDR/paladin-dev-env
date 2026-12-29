# Phase 65: z.ai Full Provider - Research

**Researched:** 2026-12-09
**Domain:** Rust LLM provider integration (`paladin-llm` config block, compat-engine preset, registry seeding, deliberate semver break, operator-gated live probe)
**Confidence:** HIGH on code structure, gate machinery and the three failing tests (all measured in this session); MEDIUM on z.ai wire behaviour (vendor documentation only, no live call is possible here); LOW on the 429 balance-versus-rate split until the probe captures real bodies.

<user_constraints>
## User Constraints (no CONTEXT.md exists)

No discuss-phase was run for Phase 65. The owner chose on 2026-12-09 to plan without a CONTEXT.md, so there are **no locked D-XX decisions, no Claude's-Discretion list and no Deferred Ideas to copy**. The binding scope is the ROADMAP Phase 65 section plus requirements ZAI-01..ZAI-06 (ZAI-07, the Coding Plan recipe, is v2 and out of scope).

The design calls a discuss-phase would normally settle are therefore **open and owner-undecided**. Section "Owner-Undecided Design Calls" below grounds each in the code, lays out the options with their consequences, and gives one recommendation. The planner must record each as a decision (or gate it behind a `checkpoint:decision`) rather than inherit it silently.

ROADMAP scope notes that bind regardless (verbatim intent):

- ZAI-05 is a **human gate** (needs the owner's `ZAI_API_KEY`). Everything in success criteria 1-4 builds against scripted vendor bodies. The probe and the seeded rows are a **separate, evidence-gated tail plan, never seeded from vendor documentation.**
- The 429 balance-versus-rate split is an inference from documentation until the probe captures real bodies; criterion 3's mapping is re-verified then. The stop-sequence cap (4 versus 1) also needs the probe.
- Exactly one registered break is accepted: `LlmConfig.zai`. Making `LlmConfig` `#[non_exhaustive]` was raised and **not taken**.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| ZAI-01 | `llm.zai` YAML block (`${ZAI_API_KEY}` placeholder, env fallback); `LlmConfig.zai` ships with its MIGRATION 12.2 row and allowlist entries for `paladin-llm` and the facade | The D-13 layering (`config/layers.rs`, `bridge.rs::zai_from_layers`) and the factory row already accept a block; the only missing piece is the `LlmConfig.zai` field and its `get_provider_config` arm. Gate machinery and exact steps in "Semver / MIGRATION Gate Machinery". Lint id measured. |
| ZAI-02 | z.ai in `tests/provider_swap_matrix.rs` and the `config_example_roundtrip` fixtures; the three `provider_factory` tests pass under `--no-default-features --features zai` | The three tests are named and their cause measured. Swap-matrix and roundtrip edit points listed with line numbers. |
| ZAI-03 | `sensitive` maps to a content-filter result; `model_context_window_exceeded` maps to something other than `Length` | `FinishReason` is a closed enum; mapping lives in the shared `CompatEngine::map_finish_reason`. Recommendation avoids a second public-API break. |
| ZAI-04 | z.ai 429 distinguishes transient rate limits from balance/plan limits so Cadence does not pace on a quota failure | `LlmError::UsageLimitExceeded` already exists; Cadence paces only on `RateLimitExceeded`; the compat engine has an `error_override` hook. No new public API. Precedent: OpenAI `insufficient_quota`. |
| ZAI-05 | Dated live probe with a real `ZAI_API_KEY` recorded (stop cap, quota-body shapes, right default model); model table and effort profile seeded from it (operator-gated, ADR-0061) | Harness is `live_vendor_smoke` (`--probe`, `--usage`, `--effort`). Two harness gaps found (stop probe covers only 1 and 5; quota bodies cannot be provoked on demand). Recording precedent and the "unprofiled" mechanics documented. |
| ZAI-06 | Docs, rustdoc, `config.example.yml` and the switching-providers and reasoning-effort tables describe z.ai as a full provider; the test pinning the block as unread is removed | Every "is not read" site enumerated with file and line. The two drift modules pinned to nine providers are in `registry/mod.rs`. |
</phase_requirements>

## Project Constraints (from CLAUDE.md)

Source: `/home/user/paladin-dev-env/CLAUDE.md` and the three imported `.github` instruction files. The planner must verify compliance.

- **TDD (Red-Green-Refactor).** Failing test first. Coverage floor **82 % workspace line coverage** (ADR-0006), gated by `cargo llvm-cov --fail-under-lines` in CI. All public APIs need doc tests.
- **Dependencies flow inward only.** Core imports nothing; ports import core; adapters import core and ports. Nothing in this phase may import infrastructure from core or application.
- **Ubiquitous language.** Medieval-military terms (Paladin, Battalion, Garrison, Arsenal, Citadel, Herald, Quest, Cadence, Commissary). `Entity<T>` is generic; "node" means only a WarGraph/Campaign vertex.
- **Before committing a parent task:** `cargo test`, `cargo fmt --check`, `cargo clippy` (and `-- -D warnings` for security), `make api-surface` (an intentional public-surface change is refreshed with `make api-surface-update` plus a CHANGELOG entry), then a conventional-commit message. Stop after each major task and wait for go-ahead.
- **Security.** Run `make security` (cargo-audit + cargo-deny) and `cargo clippy -- -D warnings` on new or modified code, plus the **manual credential-handling review** in `security.instructions.md`. CodeQL is advisory-only; **do not reintroduce Snyk** and do not record a phase as blocked on a Snyk scan.
- **No `unwrap()`/`expect()`/`panic!` in library code.** Return `Result`. Prefer borrowing over cloning.
- **Errors:** layer-specific `thiserror` enums converted at boundaries with `From`.
- **Manual credential review (this phase moves a key into a config block):** response bodies redacted **before** truncation when embedded in errors or logs (`crates/paladin-llm/src/redaction.rs`); no log line interpolates a key; no config type carrying a key is `Debug`-formatted or serialised outward; HTTP clients carrying a credential header do not follow redirects.
- **Phase seal:** `make security` must pass before a phase is sealed.

## Summary

z.ai is already 90 % wired. The adapter (`crates/paladin-llm/src/zai/adapter.rs`, a preset on `CompatEngine`), the factory registry row (`provider_factory.rs:333-338`), the D-13 layering (`config/bridge.rs:544-615`, `zai_from_layers`) and the facade feature (`llm-zai`) all exist and already accept an `Option<&LlmProviderConfig>` block. **The single missing structural piece is the `LlmConfig.zai` field.** Once `get_provider_config("zai")` returns a block, `create_from_config_with_env` (`provider_factory.rs:556`) and `is_configured` (`:598`) honour it with no further code. Config precedence needs no new design: block, then `ZAI_*` environment, then compiled default, field by field, with `${VAR}` placeholders resolved by the shared exact-grammar rule.

The deliberate break was **measured in this session**: adding `pub zai: Option<LlmProviderConfig>` to `LlmConfig` makes `cargo-semver-checks 0.50.0` fail `paladin-llm` with exactly one lint, `constructible_struct_adds_field` (223 checks: 222 pass, 1 fail). Whether the facade `paladin-ai` also fires could **not** be measured (the build exhausted the sandbox disk); prior milestone research asserts it does because the facade re-exports `LlmConfig` (`src/lib.rs:230`), so the first plan task must measure it (A1). The three failing `provider_factory` tests under `--no-default-features --features zai` were also **measured**: they are vacuity guards that find no block-driven provider, and they pass once z.ai has a block and the test helpers stop excluding it.

The two genuinely open design calls (finish-reason target, quota-429 representation) both have **zero-public-API-change** solutions already proven by precedent in this crate: extend the shared finish-reason match (no new `FinishReason` variant), and use the compat engine's `error_override` hook to map z.ai's documented balance/plan business codes to the existing `LlmError::UsageLimitExceeded`, exactly as OpenAI maps `insufficient_quota`. That keeps the phase at the one registered break the roadmap allows. ZAI-05 is a real operator gate and the existing harness has two gaps the planner must close **before** asking the owner to spend: it probes stop sequences at 1 and 5 only (cannot settle 1 vs 4), and it cannot provoke a quota body.

**Primary recommendation:** Land the `LlmConfig.zai` field plus its register row, allowlist entries and the three-test repair first (Wave 1); then do config/docs/matrix/fixtures, the finish-reason mapping and the `error_override` quota split as independent plans against scripted vendor bodies; close the two harness gaps offline; and gate the probe and every seeded row, default-model change, stop-cap change and effort wire behind one `checkpoint:human-action` tail plan that never reads vendor documentation as evidence.

## Architectural Responsibility Map

This is a Rust library/framework phase, so "tier" means hexagonal layer or crate responsibility, not browser/server.

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| `llm.zai` config field and block deserialisation | `paladin-llm::config::llm` (`LlmConfig`) | facade re-export (`src/lib.rs:230`) | Config types live in `paladin-llm`; the facade only re-exports. |
| Precedence (block, env, compiled default), `${VAR}` placeholders | `paladin-llm::config::layers` / `bridge` | — | One shared layering for every provider; no per-provider logic. Already built for z.ai. |
| Provider construction by name | `paladin-llm::provider_factory` | — | Registry row already present; reads the block via `get_provider_config`. |
| Finish-reason mapping (`sensitive`, `model_context_window_exceeded`) | `paladin-llm::compat::engine` (shared protocol engine) | `response_guards` (empty-completion rule) | The engine maps the wire string before `classify_completion` runs, so it must be mapped in the engine, not post-hoc in the adapter. |
| Quota-vs-rate 429 split | `paladin-llm::zai` preset via `CompatEngineConfig.error_override` | `paladin-ports::LlmError::UsageLimitExceeded` (existing variant) | Vendor-specific body parsing belongs to the preset; the typed result already exists. |
| Pacing (Cadence) and retry | `paladin-llm::cadence` (decorator), compat-engine retry loop, `Transience` | `FallbackLlmAdapter` | Cadence records only `RateLimitExceeded`; retry and fallback key on `Transience`. No change needed beyond emitting the right variant. |
| Per-model profile and effort profile | `paladin-llm::registry` (`seeded.rs`, `ModelRegistry`) | docs drift tests | Evidence-gated; empty table today, which is the "unprofiled" state. |
| Live evidence capture | `crates/paladin-llm/examples/live_vendor_smoke.rs` | `.planning/phases/65-.../65-*-PROBE.md` | Operator-run; transcripts curated and scrubbed before commit. |
| Deliberate-break register | `MIGRATION.md` 12.2, `.cargo/semver-checks-allowlist.toml`, per-crate `Cargo.toml` lint tables | `scripts/check-migration-allowlist.sh` | Gate is set-equality plus crate-wide-allow mirror. |
| Operator documentation | `docs/src/**`, `config.example.yml`, crate README, rustdoc | in-source drift tests in `registry/mod.rs` | Two modules pin docs tables to the provider list. |

## Standard Stack

### Core

No new dependencies. Everything this phase needs is already a dependency of `paladin-llm`.

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `serde` / `serde_json` | workspace | `llm.zai` block deserialisation; parsing the z.ai error body inside the override | Already used by `LlmConfig` and by `openai/adapter.rs::signals_insufficient_quota`. [VERIFIED: codebase, `config/llm.rs`, `openai/adapter.rs:88-98`] |
| `mockito` | 1.7.2 (resolved in this session's build) | Scripted vendor bodies for finish-reason and 429 tests | Existing z.ai adapter tests use it (`zai/adapter.rs` tests, `compat::test_support`). [VERIFIED: codebase, build log] |
| `cargo-semver-checks` | 0.50.0 (installed) | Measure the lint ids for the deliberate break | The project's own gate tool (`scripts/check-semver.sh`). [VERIFIED: `cargo semver-checks --version`] |
| `cargo-public-api` + `nightly-2026-09-20` | installed | `make api-surface` | Pinned in the Makefile (`PUBLIC_API_TOOLCHAIN`). [VERIFIED: `rustup toolchain list`] |

### Supporting

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `tokio` (`start_paused`) | workspace | Deterministic Cadence/retry-count tests | Cadence "does not pace on quota" test. |
| `live_vendor_smoke` example | in-tree | Operator probe (`--probe`, `--usage`, `--effort`, `--dry-run`) | The ZAI-05 tail plan only. |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `error_override` in the z.ai preset | A new `LlmError` variant (e.g. `QuotaExceeded`) | A second public-API break on a `#[non_exhaustive]` enum. Rejected: `UsageLimitExceeded` already means exactly "do not retry, do not pace, account is out of budget". |
| Extending the shared `map_finish_reason` match | A per-preset `finish_reason_override` field on `CompatEngineConfig` | The field is a public-struct addition on a non-`#[non_exhaustive]` struct (six construction sites). Invisible to the default-features semver gate, but a real public change for feature-enabled consumers. See Open Question 1. |
| New `FinishReason::ContextWindowExceeded` variant | `FinishReason::Error("model_context_window_exceeded")` | New variant = second registered break (`FinishReason` is not `#[non_exhaustive]`) and a `paladin-ports` crate-wide allow. Rejected. |

**Installation:** none. **Version verification:** no external package is added, so there is nothing to look up on a registry.

## Package Legitimacy Audit

No external packages are installed or added by this phase (the adapter, config and tests use only existing workspace dependencies). The audit table is therefore empty by design.

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| (none) | — | — | — | — | — | — |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```
YAML  llm.zai { api_key: "${ZAI_API_KEY}", base_url?, default_model?, ... }
   |                                   ZAI_API_KEY / ZAI_BASE_URL / ZAI_MODEL / ZAI_TIMEOUT_SECONDS (env)
   v                                              |
Settings --> LlmConfig.zai: Option<LlmProviderConfig>  (NEW field)       |
   |                                              |
   v                                              v
LlmProviderFactory::create_from_config_with_env  ---- get_provider_config("zai") ----+
   |   (provider_factory.rs:556)                                                      |
   v                                                                                  |
construct_zai --> zai_from_layers(block, agent_model, env)  [precedence per field:    |
   |              agent model > block > ZAI_* env > compiled default;  ${NAME} exact] |
   v
ZaiAdapter::new(ZaiConfig) --> CompatEngine (preset: no stop>1, no penalties, unprofiled)
   |
   +--> request:  POST {base}/chat/completions  (Bearer, redirects refused)
   |
   +--> 2xx body --> map_finish_reason --> [stop|length|content_filter|function_call|
   |                  NEW: sensitive -> ContentFilter,
   |                       model_context_window_exceeded -> Error("model_context_window_exceeded")]
   |                  --> classify_completion (refusal / empty-completion rule)
   |
   +--> non-2xx --> error_override(status, redacted excerpt)         [NEW for z.ai]
                      429 + code in {1113,1308-1321 ...}  --> UsageLimitExceeded  (Permanent)
                      429 + code in {1302,1305} / unknown --> falls through --> RateLimitExceeded (Transient)
                      other statuses                      --> shared map_http_status_with_hints
   |
   v
Pricing( Cadence( ZaiAdapter ) )        Cadence.note_failure: records ONLY RateLimitExceeded
   |                                    retry/fallback: key on LlmError::transience()
   v
Fallback chain: Permanent errors short-circuit (UsageLimitExceeded does NOT hop)
```

### Recommended Project Structure

No new directories in code. New planning artifacts:

```
.planning/phases/65-z-ai-full-provider/
├── 65-RESEARCH.md                # this file
├── 65-VALIDATION.md              # created by the orchestrator from "Validation Architecture"
├── 65-SEMVER-MEASUREMENT.md      # precedent: 62-SEMVER-MEASUREMENT.md (lint ids per crate)
├── 65-SEED-PROBE.md              # operator probe transcript, curated header + verbatim body (tail plan)
└── 65-EFFORT-PROBE.md            # only if the effort wire is seeded (tail plan)
```

### Pattern 1: A full provider is "field + arm + row", not new machinery
**What:** every existing provider is wired through (1) a `LlmConfig.<name>` field, (2) a `get_provider_config` arm, (3) a registry row with `construct_<name>`, (4) `<name>_from_layers` in `config/bridge.rs`, (5) feature gates on both crates, (6) a swap-matrix row and a roundtrip fixture entry. For z.ai, (3)-(5) exist; (1), (2) and (6) are the work.
**Closest analog:** Kimi (`config/llm.rs:262-263`, `get_provider_config` arm `"kimi" => self.kimi.as_ref()` at `:375`, factory test arm `config_with` `"kimi" => config.kimi = Some(block)` at `provider_factory.rs:~1296`, matrix row `"kimi" => config.kimi = block` at `tests/provider_swap_matrix.rs:213`). Kimi is also compat-engine-backed.

### Pattern 2: Quota 429 as a typed, non-pacing error (precedent in-tree)
**What:** OpenAI maps `429` with `insufficient_quota` to `LlmError::UsageLimitExceeded` "so it is neither retried nor paced" (`openai/adapter.rs:797-830`, predicate `signals_insufficient_quota` at `:88-98`). Anthropic does the same for `enforced_spend_limit_reached` (`anthropic/adapter.rs:721`). The compat engine exposes this seam to presets as `CompatEngineConfig.error_override: Option<fn(u16, &str) -> Option<LlmError>>` (`compat/engine.rs:245`), consulted **before** the shared mapping (`:1113`), handed the **redacted, 512-char-bounded excerpt** (`diagnostic_excerpt`), on all three request paths (buffered `:1259`, stream `:1461`, listing `:1638`).
**Example (shape only; the planner writes it TDD):**
```rust
// Source: pattern of crates/paladin-llm/src/openai/adapter.rs:88-98 and compat/engine.rs:245
// z.ai business codes documented as balance / plan limits (all HTTP 429).
// [CITED: https://docs.z.ai/api-reference/api-code, accessed 2026-12-09]
const ZAI_QUOTA_CODES: &[&str] = &[
    "1113", "1308", "1309", "1310", "1311", "1313", "1314", "1315",
    "1316", "1317", "1318", "1319", "1320", "1321",
];

fn zai_error_override(status: u16, excerpt: &str) -> Option<LlmError> {
    if status != 429 {
        return None; // every other status keeps the shared mapping
    }
    let code = business_code(excerpt)?; // tolerant: error.code as string OR number; see Pitfall 3
    ZAI_QUOTA_CODES.contains(&code.as_str()).then(|| LlmError::UsageLimitExceeded {
        provider: "zai".to_string(),
        regain_hint: None, // or the bounded, already-redacted error.message; see Open Question 2
    })
}
// In ZaiAdapter::new:  error_override: Some(zai_error_override),
```
Codes 1302 (request rate) and 1305 (service overload) and any unknown 429 code must return `None` so they stay `RateLimitExceeded` and **do** pace.

### Pattern 3: Finish-reason mapping lives in the shared engine
`CompatEngine::map_finish_reason` (`compat/engine.rs:1069-1077`) is an associated function (no `self`) called on the buffered path (`:1306`) and the stream path (`:1581`). It maps `stop`, `length`, `content_filter`, `function_call`; **everything else becomes `FinishReason::Error("Unknown finish reason: <s>")`**; `None` becomes `Stop`. Because `classify_completion` (`response_guards.rs:51-80`) runs on the mapped value (a `ContentFilter` finish is exempt from the empty-text rule; an `Error` finish with empty text becomes `EmptyCompletion`), the mapping must happen **inside the engine**, before classification. A post-hoc rewrite in `ZaiAdapter` would be too late and would have to string-match the formatted `Unknown finish reason: ...` message.

### Anti-Patterns to Avoid
- **Seeding a model row, a stop cap, a default model or an effort wire from docs.z.ai.** ZAI-05 and ADR-0061 forbid it; `seeded.rs` header: "a value with no evidence in a probe transcript is not written here ... not from the vendor's documentation, not from memory."
- **Mapping a balance 429 to `RateLimitExceeded`.** Cadence would open a gate and the fleet would pace on a wall that backoff cannot clear.
- **Mapping `model_context_window_exceeded` to `Length`.** `Length` with empty text yields "retry with a larger `max_tokens`", which is wrong advice for a context-window failure (`response_guards.rs::empty_payload`).
- **Making `LlmConfig` `#[non_exhaustive]` here.** Explicitly not taken; it would break `..LlmConfig::default()` callers.
- **Hand-parsing the whole body as the only path.** The override receives a bounded excerpt; fall back to a substring scan if JSON parse fails (Pitfall 3).

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| `${ZAI_API_KEY}` placeholder resolution and env fallback | A z.ai-specific resolver | `config/layers.rs::resolve_secret_placeholder` and `resolve_layers` via the existing `ZAI_ENV`/`ZAI_DEFAULTS` | Exact grammar `${[A-Z0-9_]+}`, missing-variable errors that name the variable but never the value, never sends the placeholder text as a credential. Already tested. |
| Block-to-adapter construction | A new constructor | `zai_from_layers` (`bridge.rs:593`) via `construct_zai` | Already registered; takes `Option<&LlmProviderConfig>`. |
| Quota error type | New `LlmError` variant | `LlmError::UsageLimitExceeded` | Already `Permanent`, already non-retried by the engine retry loop (`engine.rs:1195`), already ignored by Cadence (`cadence.rs:288`). |
| Redaction of vendor bodies | Own truncation | `redaction::diagnostic_excerpt` / the excerpt the engine hands the override | Redact-then-bound ordering is load-bearing (security.instructions.md). |
| Probe harness | A new script | `live_vendor_smoke` modes | Existing, tested, credential-gated, never prints response content or keys. |
| API-surface / semver evidence | Hand-written diff | `scripts/check-semver.sh --package <published name>` and `make api-surface` | The project's own gates. |

**Key insight:** this phase adds almost no new mechanism. Every hard part (layering, redaction, typed quota error, pacing exemption, probe harness, register gate) already exists; the risk is in the many small, easily-missed edit points (drift tests pinned to nine providers, an exact-set assertion, three vacuity guards, an exact-key-set list) rather than in design.

## Common Pitfalls

### Pitfall 1: The three vacuity guards stay red if only the field is added
**What goes wrong:** adding `LlmConfig.zai` alone does not fix the three tests; they fail for different reasons each.
**Measured cause (this session, `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory`: 14 passed, 3 failed):**
1. `provider_factory::tests::every_config_recognised_and_compiled_provider_name_resolves_through_create` (`provider_factory.rs:813-856`): `CONFIG_RECOGNISED_SPELLINGS: [&str; 10]` (`:814`) has no `"zai"`, so `exercised == 0` and the assertion at `:853` ("no compiled-in spelling was exercised") fires. The doc comment says the array must track `config/llm.rs`'s recogniser list.
2. `from_config::create_from_config_builds_each_provider_from_its_block` (`:1438`): `wire_cases()` (`:1342-1415`) has no z.ai `WireCase`, so it is empty and `"this build compiles at least one provider"` fires (`:1440`).
3. `from_config::concurrent_create_from_config_builds_independent_adapters` (`:1908`): `block_driven_names()` (`:1279`) filters `"zai"` out, so the list is empty and `assert!(!names.is_empty())` fires (`:1910`).
**How to avoid:** add `"zai"` to the spellings array (and to `is_recognised_provider_field_name`, `config/llm.rs:396-410`); add `"zai" => config.zai = Some(block)` to `config_with` (`:1287`); drop the `.filter(|name| *name != "zai")` from `block_driven_names`; add a z.ai `WireCase` (`path: "/chat/completions"`, `keyed: true`) to `wire_cases` and add `feature = "zai"` to the `cfg(any(...))` gates on `chat_response` (`:1314-1325`) and on the `chat` closure inside `wire_cases` (otherwise a z.ai-only build does not compile the helper). Leave the `not(feature = "zai")` exclusions on the other-preset build-shape modules (`:873`, `:988`, `:1024`, `:1056`) alone: they correctly keep those exact-list assertions out of any build that includes z.ai.
**Warning signs:** the only test result that proves SC2 is the run under `--no-default-features --features zai`; CI does not run that build (`quick/261117-t5c-SUMMARY.md` line 130), so the plan must name the command explicitly.

### Pitfall 2: Exact-set and exact-count assertions pin "nine"
**What goes wrong:** several assertions hard-code the provider count and silently go red (or, worse, silently stay green over a partial list) when z.ai joins.
**Sites measured:**
- `tests/config_example_roundtrip.rs:238-271` `verbatim_example_round_trips_through_load_from_file`: `want` is an **exact** set of eight provider secret paths plus `llm_api_key`, with the message "must drop exactly the nine exempt secret paths". Adding `llm.zai.api_key` to `config.example.yml` requires adding `"zai"` to that list and fixing the count in the message. The `EXEMPT` row (`["llm","*","api_key"]`, `:48-52`) is a wildcard and already covers it.
- `tests/provider_swap_matrix.rs:89` `PROVIDERS: [&str; 9]`, `:1219` `assert_eq!(PROVIDERS.len(), 9)`, `provider()` (`:102-126`), `port_from_config` (`:206-227`), and five macro blocks (`:1137-1196`: prompt, model, context, same-agent, empty-stop).
- `crates/paladin-llm/src/registry/mod.rs`: `switching_page_tests` `PROVIDERS: [&str; 9]` (`:2365`, module starts `:2358`) and `reasoning_page_tests` `PROVIDERS: [&str; 9]` (`:2875`, module starts `:2865`), plus `seeded_for` (`:~2380`) and `build_adapter` (`:2957`), and `read_adapter` (`:~3115`).
- `src/infrastructure/web/agent_host.rs:2318-2339` `the_shipped_example_config_builds_every_agent_it_describes`: an explicit `[&mut llm.openai, ..., &mut llm.openai_compatible]` list that rewrites each block's key to a literal (a z.ai block would keep `${ZAI_API_KEY}` and fail to build with no environment) **and** a `if name == "zai" { continue; }` skip (`:2335-2340`) whose own comment says "Remove this skip when the block lands."
**How to avoid:** treat each as a named edit point in a plan; do not rely on a grep for `nine`.

### Pitfall 3: z.ai's error body shape is documented two ways
**What goes wrong:** docs.z.ai's business-codes page (accessed 2026-12-09) says the body has a top-level `error` object with `code` (**string**) and `message`; the chat-completion reference's `Error` schema says `code` is an **integer** and shows two required fields with no `error` wrapper. [CITED: https://docs.z.ai/api-reference/api-code ; https://docs.z.ai/api-reference/llm/chat-completion]
**Why it matters:** a parser that expects only `{"error":{"code":"1113"}}` misses `{"code":1113,...}` and the quota 429 silently becomes a rate limit again, which is the exact failure ZAI-04 exists to prevent.
**How to avoid:** the override must accept `error.code` or top-level `code`, as string **or** number; test all four shapes; and because the override only sees the 512-char bounded excerpt (`RESPONSE_EXCERPT_CHAR_BUDGET = 512`, `redaction.rs:21`), add a substring fallback for an elided body. The probe records the real shape.

### Pitfall 4: A quota 429 no longer hops the fallback chain
**What goes wrong:** `FallbackLlmAdapter` short-circuits on any `Permanent` error unless it is a refusal with `hop_on_refusal` (`fallback.rs:616-620`). Today a z.ai balance 429 is `RateLimitExceeded` (Transient), so a chain hops to the next provider. After ZAI-04 it is `UsageLimitExceeded` (Permanent), so the chain stops. This matches OpenAI/Anthropic/DeepSeek today, but it is a behaviour change for z.ai users.
**How to avoid:** record it as a MIGRATION 12.1 behavioural row (next free id after `M-B-60`; the file currently ends at `M-B-60`), state it in the docs "Usage cap" column, and test that a quota 429 makes exactly one call and records no Cadence gate while a 1302 does record one.

### Pitfall 5: Removing the `validate()` z.ai branch changes a feature-gated test
**What goes wrong:** `LlmConfig::validate` has a second branch (`config/llm.rs:334-344`) that accepts a registry-known name with no field (written for z.ai). Once `"zai"` joins `is_recognised_provider_field_name`, `default_provider: "zai"` validates **unconditionally** like every other name (the config surface is "decoupled from the feature-gated registry", `:363-369`). The existing `#[cfg(not(feature = "zai"))] validate_refuses_zai_as_the_default_provider_when_not_compiled_in` (`:1099-1110`) then fails, and the `[Unreleased]` CHANGELOG `### Changed` entry (both crate and root) is wrong.
**How to avoid:** this is the recommended direction (z.ai "like the others"); delete the dead branch and the `provider_names` import if unused, replace the two zai-validate tests with the generic ones, and rewrite the CHANGELOG entry.

### Pitfall 6: `PROBE_DATES` is a two-element pin
**What goes wrong:** `registry/mod.rs:1402` `const PROBE_DATES: [&str; 2] = ["2026-10-15", "2026-10-20"]` and `every_entry_carries_one_of_the_two_probe_dates` (`:1408`) reject any seeded row whose `verified_on` is not one of those dates. The first z.ai row fails it. Phase 66 (pro tier) will add its own date too, so the edit is a merge-order hazard between phases 65 and 66.
**How to avoid:** the tail plan appends the Phase 65 probe date and renames the test honestly; coordinate with Phase 66's plan.

### Pitfall 7: The harness cannot answer two of ZAI-05's three questions as written
**What goes wrong:** `--probe` records stop sequences at **1** and **5** only (`live_vendor_smoke.rs:1054-1064`, `ProbeKind::StopOne`/`StopFive` at `:962-963`, bodies at `:1193-1198`), and the seeded-row rule reads "unbounded when five accepted; the documented maximum from the operator's evidence when five were rejected; `NotSent` when one was rejected" (`seeded.rs` header). z.ai's conflict is 1 (prose) versus `maxItems: 4` (schema); a 5-rejected result does not tell 1 from 4. Separately, the transcript's quota section reads "none observed (a quota error cannot be provoked on demand)" (`:2111-2113`) and `error_shape` treats **every** 429 as quota-shaped (`:1675`), so it cannot tell balance from rate.
**How to avoid:** add offline-testable probe kinds for 2 and 4 stop sequences (ideally with a behavioural check that the stop word actually truncates output, since a vendor may accept and ignore extras) and a documented, operator-approved procedure for capturing a quota-class body, in a pre-gate plan that is verified with `--dry-run` and no key.

### Pitfall 8: `required-features` makes a z.ai-only harness run impossible
**What goes wrong:** the `live_vendor_smoke` example declares `required-features` for all ten providers (`crates/paladin-llm/Cargo.toml:110`), so `cargo run ... --features zai` does not build it.
**How to avoid:** the tail plan's commands use the full feature list (see "Code Examples").

### Pitfall 9: Sandbox disk
**What goes wrong:** a facade (`paladin-ai`) semver run in a scratch target directory exhausted the sandbox volume during this research (1.2 GB free afterwards; the repo's own `target/` is 52 GB). **How to avoid:** run the facade measurement on a machine with space (CI or the operator's devcontainer), and do not start a second target directory.

## Owner-Undecided Design Calls

Each of these is **owner-undecided**. The planner should record the recommendation as a decision or gate it with a `checkpoint:decision`.

### 1. Target of `model_context_window_exceeded` (ZAI-03)

**Code today.**
- `FinishReason` is defined at `crates/paladin-ports/src/output/llm_port.rs:1672-1684`: `Stop`, `Length`, `ContentFilter`, `FunctionCall`, `Error(String)`. It derives `Debug, Clone, Serialize, Deserialize` and is **not** `#[non_exhaustive]`. (Contrast `LlmError`, which is `#[non_exhaustive]`, `:381-383`.)
- The shared engine maps unknown strings to `FinishReason::Error(format!("Unknown finish reason: {}", other))` (`compat/engine.rs:1075`). So **today** `model_context_window_exceeded` already surfaces as an `Error`, and `sensitive` as an `Error`, not as `Length`/`ContentFilter`, but only by accident, with a message that says "Unknown". ZAI-03 asks for an explicit, shown-against-a-scripted-body mapping.
- Consumers do not special-case `FinishReason::Error` (no match arm in `src/` outside tests); the only consumers are `response_guards.rs` (empty-text rule; an `Error` finish with empty text is `EmptyCompletion`, advice "the model returned no text") and callers inspecting the response.
- docs.z.ai defines the six finish values only as a list: `stop`, `tool_calls`, `length`, `sensitive`, `model_context_window_exceeded`, `network_error`, with no per-value semantics. [CITED: https://docs.z.ai/api-reference/llm/chat-completion, accessed 2026-12-09]

**Options and consequences.**

| Option | Public-API cost | Billing / content | Verdict |
|---|---|---|---|
| A. Map to `FinishReason::Error("model_context_window_exceeded")` (stable constant text), `sensitive` to `ContentFilter`, via the shared match | **None** (private fn; `compat` is behind non-default features so the default-features semver gate does not see it) | Response stays `Ok`: partial text and billed usage are preserved and settle through the ledger | **Recommended** |
| B. New variant `FinishReason::ContextWindowExceeded` | **Second registered break**: `enum_variant_added` on `paladin-ports`, which needs a crate-wide allow (the crate already allows three lints, `crates/paladin-ports/Cargo.toml:39-42`); also changes serialised form | Same as A | Rejected (roadmap accepts one break) |
| C. Map to `Err(LlmError::TokenLimitExceeded)` | None | A unit variant carries no usage, and `bill()` attaches usage only to `EmptyCompletion`/`Refusal` (`response_guards.rs:84-90`), so the **billed spend is lost** from the ledger (regresses G-50-5a) and partial text is dropped | Rejected |
| D. Per-preset `finish_reason_override` on `CompatEngineConfig` | Public-struct field add on a non-`#[non_exhaustive]` struct, six construction sites (`zai`, `kimi`, `qwen`, `grok`, `ollama`, `openai_compatible` adapters) | Same as A | Viable only if the owner wants z.ai-only blast radius (Open Question 1) |

**Recommendation: A.** Add three arms to `map_finish_reason`: `sensitive` to `ContentFilter`, `model_context_window_exceeded` to `Error("model_context_window_exceeded")`, and (cheap and honest) `network_error` to `Error("network_error")`. Zero public change; it keeps text and billing; the other five presets never emit these strings; an `openai-compatible` gateway in front of GLM benefits. `tool_calls` currently also falls into `Unknown`; it is out of scope because the z.ai adapter reports no tool calling. Tests: extend the three engine tests at `engine.rs:1822-1851`, add a z.ai buffered test and a z.ai **stream** test (terminal chunk carries the mapped reason), plus a `response_guards` check that an empty-text `model_context_window_exceeded` yields `EmptyCompletion` and not the `Length` advice. Not a second break, so the roadmap's one-break rule holds.

### 2. How a balance/plan 429 is represented (ZAI-04)

**What makes Cadence pace:** only `LlmError::RateLimitExceeded`. `CadenceLlmAdapter::note_failure` returns immediately for any other error (`cadence.rs:288-290`) and records through `record_rate_limited` otherwise; the module docs (`cadence.rs:1-50`) say the same.
**What makes the retry layer retry:** the compat engine's loop returns immediately for `AuthenticationError | InvalidPrompt | EmptyCompletion | Refusal | UsageLimitExceeded | RateLimitExceeded` (`engine.rs:1190-1198`; a 429 is surfaced on the first attempt and the Cadence decorator owns waiting, D-02). Above that, retry and fallback key on `LlmError::transience()` (`llm_port.rs:1029-1067`): `RateLimitExceeded` is `Transient`; `UsageLimitExceeded` is `Permanent`; `FallbackLlmAdapter` short-circuits on `Permanent` (`fallback.rs:616-620`).
**Variants that exist:** `RateLimitExceeded { retry_after, hints }` (`#[non_exhaustive]` variant), `UsageLimitExceeded { provider, regain_hint }`, `ProviderError { provider, status, message }` (429 is `Transient` by value, `llm_port.rs:1064`).
**Other providers that split quota from rate:** OpenAI (`429` + `insufficient_quota` to `UsageLimitExceeded`, `openai/adapter.rs:823`), Anthropic (`429` + `enforced_spend_limit_reached`, `anthropic/adapter.rs:721`), DeepSeek (HTTP 402 via the shared table `http_status.rs:149`). Gemini deliberately does not (a 429 is a rate limit; documented in the switching page). The five compat presets (Kimi, Qwen, Grok, Ollama, openai-compatible) have `error_override: None` by owner reading R-2 (2026-10-16, "accept unverified").
**Documented z.ai codes (HTTP 429), [CITED: https://docs.z.ai/api-reference/api-code, accessed 2026-12-09]:**
- Balance / quota / plan: `1113` (no balance or resource package), `1308` (usage limit for N units, message has a reset time), `1309` (Coding Plan expired), `1310` (weekly/monthly limit, reset time), `1311` (plan does not include the model), `1313` (Fair Usage Policy, restorable by request), `1314` (enterprise package expired), `1315` (key restricted to enterprise coding package), `1316`/`1317` (5-hour / 7-day limit, extra usage unpayable: balance insufficient), `1318`/`1319`/`1320`/`1321` (5-hour / 7-day limit, extra usage blocked by monthly spend limit; 1320 and 1321 repeat 1318/1319's text).
- Rate / capacity (transient): `1302` (request rate; closest documented concurrency code), `1305` (service temporarily overloaded).
- Also relevant, HTTP 400: `1301` (input/output flagged unsafe or sensitive), `1261` (prompt too long). Out of ZAI-04/ZAI-03 scope; flag as an optional follow-up only (Open Question 6).

**Semver cost of each way of expressing the split.**

| Way | Cost |
|---|---|
| `error_override` in the z.ai preset returning `UsageLimitExceeded` | **Zero**: a `fn` pointer on an existing field; z.ai code is behind a non-default feature |
| Hard-code a z.ai arm in the shared `map_error_with_hints` | Zero API, but violates the engine's "no branching on provider identity" posture (`engine.rs` module docs) |
| New `LlmError` variant | Second break on a `#[non_exhaustive]` enum; every exhaustive downstream `match` adds an arm |
| Map to `ProviderError{status:429}` | `transience()` says 429 is `Transient`, so a chain still hops and the layer above may retry; Cadence is not engaged (only `RateLimitExceeded`), but the wrong retry signal results |

**Recommendation:** the `error_override` route, status-gated to 429 and code-keyed to the documented quota list; `1302`, `1305` and any unknown code fall through to `RateLimitExceeded` (conservative: when unsure, pace). Lift `regain_hint` from the vendor `error.message` only for the codes the docs say carry a reset time (`1308`, `1310`, `1316`-`1321`), bounded and already redacted (Open Question 2). The roadmap's caveat stands: this is an **inference from documentation** until the probe captures real bodies, so the mapping, the code list and the body-shape tolerance must be re-verified in the tail plan, and the docs "Usage cap" cell must say "unit-tested against a scripted body, not live-captured" (the OpenAI row is the wording precedent: "unit-tested; not part of owner reading R-2; no quota body in the probe").
**Tests required by SC3 ("each shown against a scripted vendor body"):** (a) buffered 429 `{"error":{"code":"1113",...}}` returns `UsageLimitExceeded`, one HTTP call, zero Cadence gate recorded; (b) 429 code `1302` returns `RateLimitExceeded` and **does** record a gate; (c) the four body shapes; (d) the **stream** pre-flight 429 path; (e) a key echoed in the body is redacted from `regain_hint`; (f) an unknown 429 code stays `RateLimitExceeded`.

### 3. ZAI-05 operator-gated probe

**The harness.** `crates/paladin-llm/examples/live_vendor_smoke.rs` (5,405 lines; the todo's name `live_vendor_smoke` is correct). Modes (`USAGE`, `:651-679`): no flag (smoke), `--probe` (listing, sampling, stop, output cap, JSON modes, usage fields, quota-shaped errors; markdown transcript), `--usage`, `--effort`, `--effort-smoke`, `--dry-run` (no network, no credential read), `--models <provider>=<id>[,<id>...]` (repeatable; provider name `Z.ai` matches case-insensitively). Credential gate: z.ai runs only when `ZAI_API_KEY` is set; an absent credential prints `SKIPPED` and a run with nothing configured exits non-zero. z.ai is already a row (`:296`, `:432-448`, effort plan `:2681-2715`, `:3423`) with `live_model_list: false` (no listing endpoint documented), so candidates are the curated `ZAI_FALLBACK_MODELS` plus any `--models` ids. Makefile target `test-llm-examples` (`Makefile:358`) runs its offline unit tests.
**How earlier probes were recorded.** Phase-directory files `NN-SEED-PROBE.md` / `NN-EFFORT-PROBE.md` (now archived under `.planning/milestones/v0.11.0-phases/`): `50-SEED-PROBE.md` (2026-10-15), `50.1-SEED-PROBE.md` (2026-10-20, runs at commit `8ad298dd`), `51-EFFORT-PROBE.md` (2026-10-22, commit `32ce9dd0`). Each file is a curated **Provenance header** (who ran it, where, keys used by name only, runs table with UTC date and commit, retry notes, a **scrub check** for secret shapes, "sole seed source") followed, after a `---` rule, by the **verbatim transcript**. The raw transcript was never committed; it was scrubbed then replaced. The seeded rows cite the transcript row in a `// Source ...` comment, and tests such as `*_seed_matches_the_transcript` (`registry/mod.rs:~1517-2090`) pin entries to it.
**What "unprofiled, explicit effort refused" is today (measured).**
- `seeded::ZAI` is `&[]` (`registry/seeded.rs:3148-3164`). `ModelRegistry::new("zai", seeded::ZAI, fallback)` (`zai/adapter.rs:451`) therefore uses the adapter-wide fallback profile from `fallback_from_compat(..., StopSupport::Supported { max: Some(1) })` (`:443-447`) for every model; each response carries metadata `paladin.unprofiled_model` and the build logs one `warn!` (ADR-0061 (f), D-07). Declared window is `None` unless the operator sets `context_window`.
- `request_parameters.reasoning: ReasoningWire::Unsupported` (`:422`) yields `EffortSupport::WireUnsupported`; any explicit effort, `off` included, is refused before an HTTP call (`check_reasoning`, `:509-516`); the message says "no configuration unlocks it" for a named vendor (`reasoning.rs:328-331`) and a block that sets `reasoning_wire` is refused for non-self-hosted providers.
- Pinned by tests that the tail plan must edit: `zai_default_model_is_unprofiled_and_the_response_says_so` (asserts `seeded::ZAI.is_empty()`, `adapter.rs:795-808`), `zai_declares_no_reasoning_wire` (`:1328`), `zai_refuses_an_explicit_reasoning_effort_before_any_http_call` (`:1343`).

**Gaps the pre-gate plan must close (offline, verified by `--dry-run` and unit tests):** the stop probe at 2 and 4 (Pitfall 7); a procedure and, if needed, a harness mode for capturing a quota-class and a rate-class 429 body. `1311` ("plan does not include the model", a 429) is a candidate cheap provocation for a Coding Plan key, and `1302` for a burst, but both are **[ASSUMED]** and spend or trip a vendor abuse policy; the owner must approve the method and the spend. If a quota body cannot be provoked, the honest outcome (precedent R-2) is "owner-accepted unverified", recorded as such, not an invented capture.
**Whether the existing reasoning wires fit z.ai.** z.ai documents `thinking: {type: enabled|disabled}` plus a **separate** top-level `reasoning_effort`; `ReasoningWire` has `TopLevelEffort` (`reasoning_effort`), `ThinkingObject` (`thinking: {type, effort}`, a different shape) and `EnableThinking` (`reasoning.rs:98-107`, `#[non_exhaustive]`). Kimi uses `ThinkingObject`, Grok `TopLevelEffort`. Neither may match z.ai exactly, and the existing `zai_effort_plan` probes each form separately. A new additive variant may be needed after the probe (**[ASSUMED]**, A7); do not pre-build it.
**Plan shape (recommended):** Plan A offline harness gap-closing; Plan B `checkpoint:human-action` (operator or the owner-directed devcontainer run; `.devcontainer/paladin-env.sh` and `docker-compose.yml` already pass `ZAI_API_KEY` through) running `--dry-run` first to record the call count, then `--probe`, `--usage`, `--effort`, scrubbing and committing `65-SEED-PROBE.md` / `65-EFFORT-PROBE.md`; Plan C seeding from the transcript only (rows, `PROBE_DATES`, stop cap in the adapter fallback, default model, effort wire and docs rows), and re-verifying the 429 mapping and body-shape tolerance against captured bodies. Nothing in Plan C may cite docs.z.ai as the source of a value.

### 4. Config precedence (item 4)

- **Resolution order, field by field** (`config/layers.rs` module docs; `provider_factory.rs:466-498` doc): per-agent model > `llm.zai` block > the provider's legacy environment variables > compiled default. An environment variable never overrides a value written in the block.
- **Key.** The block's `api_key` is used as written unless empty (then `ZAI_API_KEY` supplies it) or an **exact** `${NAME}` placeholder with `NAME` in `[A-Z0-9_]` (then variable `NAME` supplies it). `abc${X}`, `$X`, `${x}`, `${}` are literals. A placeholder whose variable is unset is an error naming the variable, never sent as the credential (`layers.rs:76-135`).
- **What happens to the env path.** Nothing is removed. `ZAI_ENV` (`bridge.rs:546-554`) stays: `ZAI_API_KEY`, `ZAI_BASE_URL`, `ZAI_MODEL`, `ZAI_TIMEOUT_SECONDS` are read **per field** when the block leaves that field unset, and the no-block path (`create("zai")`, `default_provider: "zai"` with no block) is unchanged (`ZaiConfig::from_env`, tests `zai_builds_from_env_vars_and_reaches_the_mock_wire` and `zai_without_its_key_is_a_named_configuration_error` at `provider_factory.rs:1568-1634` stay valid). `retries` and `max_tokens` have no env variable (`None`), unchanged.
- **Operator consequence to document:** an operator who today points `ZAI_BASE_URL` at the Coding Plan endpoint and then adds a block **without** `base_url` keeps the env value; a block `base_url` wins over the env. The billing rule (key type decides billing; `https://api.z.ai/api/coding/paas/v4`, [CITED: https://docs.z.ai/devpack/notice/api-key-management], recorded in `zai/adapter.rs:75-90`) must be restated next to `llm.zai.base_url`. The Coding Plan **recipe** is ZAI-07 (v2) and out of scope.
- **Recommendation:** no change to the layering code; edit only the stale comment at `bridge.rs:544-545`. Reasoning keys: `reasoning_effort`/`reasoning_fallback` are accepted in the block but refused at use while the wire is `Unsupported`; `reasoning_wire` is refused for named vendors (`config/llm.rs:86-95` doc names the vendor list and must add Z.ai).

### 5. Default model (item 5)

- The adapter pins `glm-5.3` (`ZAI_DEFAULT_MODEL`, `zai/adapter.rs:150`); fallback list `["glm-5.3","glm-5.2","glm-5.1","glm-5"]` (`:161`). docs.z.ai's chat-completion reference **now lists `glm-5.4` as its default** and the model enum is `glm-5.4`, `glm-5.3-flashx`, `glm-5.3-flash`, `glm-5.3-flashx-legal`, `glm-5.3`, `glm-5.2`, `glm-5.1`, `glm-5`, `glm-4.7`, `glm-4.6` (read 2026-12-09, [CITED: https://docs.z.ai/api-reference/llm/chat-completion]). `glm-5.3` is still a listed id.
- **What stays until the probe settles it:** everything. `glm-5.3` remains `ZAI_DEFAULT_MODEL`, the block's example `default_model`, the factory/bridge default, the literal-pinned test (`zai_config_defaults_to_the_documented_endpoint_and_model_by_literal`, `adapter.rs:622-631`), the docs and the fixture. The repo convention is that an example block's `default_model` equals the adapter's own default (see the Kimi/Gemini notes in `config.example.yml`).
- **What the tail plan changes if the owner picks `glm-5.4`:** `ZAI_DEFAULT_MODEL`, `ZAI_FALLBACK_MODELS` head, the literal test, `bridge.rs::ZAI_DEFAULTS` (derives from the constant), `.env.example:96`, `config.example.yml` and the roundtrip fixture, `docs/src/getting-started/configuration.md:143`, `crates/paladin-llm/README.md:37`, the harness unit test `the_zai_row_is_built_from_the_adapters_own_constants`, and the registry tests that build `ZaiConfig::new(..., "glm-5.3")` (`registry/mod.rs:3690`, `:3836`). Choosing the default is a **judgement on probe evidence** (which candidates answered the default call, cost, reasoning-by-default), so it is an owner decision at the gate, not a planner call. [ASSUMED] that `glm-5.4` accepts calls on a given account; unmeasured.

## Semver / MIGRATION Gate Machinery (what Phase 59 left)

| Piece | Location | What it requires for the `LlmConfig.zai` break |
|---|---|---|
| Register | `MIGRATION.md` section `## 12.2 Rust API changes` (heading at line 24; table header at line 30; terminator `## 12.3` at line 53) | One new row, `Crate \| Type / Trait \| Change \| Mitigation \| Deliberate-breaking? \| Req`. The **Crate** cell is the crates.io package name (`paladin-llm`; the facade is `paladin-ai`, `Cargo.toml:67`). First backtick identifier of the Type cell is the type (`LlmConfig`). Marker cell begins `Y` followed by space, em dash or hyphen. Req: `ZAI-01`. |
| Allowlist | `.cargo/semver-checks-allowlist.toml` (currently 155 lines, entries for Phase 61 and 62) | One `[[entry]]` per `crate`/`lint` pair with `crate`, `lint`, `migration_row`, `requirement_id`, `justification`. The header says to add it "in the SAME commit as its MIGRATION.md 12.2 `Y` row". |
| Crate-wide allow | `[package.metadata.cargo-semver-checks.lints]` in the crate's `Cargo.toml` (precedents: `paladin-ports`, `paladin-eval`, `paladin-core`); `paladin-llm` and the root `paladin-ai` manifests have **no** table today | Add `constructible_struct_adds_field = "allow"` to `crates/paladin-llm/Cargo.toml`. cargo-semver-checks has no finer granularity than the crate, so the allow is crate-wide until the 0.12.0 baseline re-pin (comment it like `crates/paladin-eval/Cargo.toml:94-98`). |
| Gate script | `scripts/check-migration-allowlist.sh` (321 lines; `OPEN_REGISTER="12"`) and `tests/scripts/check-migration-allowlist_test.sh` | Set-equality between §12.2 `Y` crate\|type pairs and allowlist pairs, **plus** every crate-wide manifest allow must be mirrored by an allowlist entry for that crate (`MANIFEST_ROOT`). Run in this session: green. A workspace-level lints table is the named failure `WORKSPACE_LINT_OVERRIDE`. **No script change is needed** for this phase; re-run the guard test only if the script is touched. |
| Semver gate | `scripts/check-semver.sh` (`--default-features --baseline-version 0.11.1 --release-type patch`, zero-check tripwire); package names come from `scripts/publish-crates.sh` | Run per published name. **Measured here:** `paladin-llm` with the field added: `223 checks: 222 pass, 1 fail`, lint `constructible_struct_adds_field` ("field LlmConfig.zai", `config/llm.rs`). Expected after the allow: `223 checks: 223 pass`. |
| API surface | `make api-surface` / `make api-surface-update`, baseline `.project/current-exports.txt` | Facade-only, default features, and cross-crate items collapse to one `pub use` line (`pub use paladin::config::LlmConfig`, line 4239; `pub use paladin::LlmConfig`, line 21), so the snapshot **will not change** for `LlmConfig.zai` and will print "unchanged", which proves nothing about review (milestone ARCHITECTURE.md). The semver run is the evidence. Run `make api-surface` anyway (CLAUDE.md pre-commit rule). |
| CHANGELOG | root `CHANGELOG.md` and `crates/paladin-llm/CHANGELOG.md`, both with `## [Unreleased]` | Add `### Added` for `LlmConfig.zai` / the block, `### Changed` for the finish-reason and 429 behaviour; **rewrite the two existing z.ai entries** that say "no `llm.zai` config block yet" and the `LlmConfig::validate` `### Changed` entry. `scripts/check-changelogs.sh` only asserts every publishable crate has a file. |
| Behavioural / config registers | `MIGRATION.md` 12.1 (last id `M-B-60`), 12.5 (Configuration) | Add rows for: the new `llm.zai` key now being read (a previously ignored section starts to take effect), the quota 429 no longer hopping a fallback chain, the finish-reason mapping. |
| ADR | `.planning/decisions/0045-additional-llm-provider-selection.md` lines 150-175 | Add an amendment (the "no `llm.zai` block ... not in the swap matrix" bullets are superseded). |

**"Allowlist entries for both `paladin-llm` and the facade" concretely means:** two `[[entry]]` blocks (`crate = "paladin-llm"` and `crate = "paladin-ai"`, both `lint = "constructible_struct_adds_field"`, `requirement_id = "ZAI-01"`), two §12.2 `Y` rows (or one row per crate\|type pair; `paladin-ai | LlmConfig` re-export is a distinct pair), and a crate-wide manifest allow for each crate whose semver run fails. **The facade half is unmeasured:** whether `cargo semver-checks` reports a lint on `paladin-ai` for a re-exported struct from a dependency crate is not established (milestone PITFALLS.md says it fires "in the facade `paladin-ai`" but tells the planner to "read the exact id from the first red run"; the sandbox disk filled before this session's facade run finished). **First plan task (RED):** add the field, run `scripts/check-semver.sh`-equivalent for `paladin-llm` **and** `paladin-ai`, record both in `65-SEMVER-MEASUREMENT.md` (precedent `62-SEMVER-MEASUREMENT.md`), and only then write the register rows and allows that the measurement justifies. If the facade reports nothing, the register row for `paladin-ai` is a manual `N` row and the roadmap's "both" wording needs an owner clarification.

## Where the "is not read" statements live (ZAI-06 must replace every one)

| Kind | Location |
|---|---|
| The pinning test (remove) | `crates/paladin-llm/src/config/llm.rs:1044-1076` (`a_zai_yaml_section_still_loads_but_is_not_read`; section comment at `:1044`) |
| Rustdoc | `config/llm.rs:244-255` (`default_provider` doc), `config/llm.rs:86-95` (`reasoning_wire` vendor list lacks Z.ai), `config/bridge.rs:544-545` (comment), `provider_factory.rs:1568-1572` (test doc), `provider_factory.rs:1275-1278` (`block_driven_names` doc), `zai/adapter.rs` module docs (provenance banner stays accurate; the config section needs a sentence that `llm.zai` now exists) |
| Other code comments / tests | `src/infrastructure/web/agent_host.rs:2335-2340` (skip), `config/llm.rs:1078-1110` (two `validate` tests), `config/llm.rs:334-344` and `:251-254` |
| `config.example.yml` | lines 100-108 (the "Deliberately NO `zai:` block" comment) |
| Crate README | `crates/paladin-llm/README.md:24` ("environment-only: no `llm.zai` block yet") and `:37-42` (the "not live-verified ... `llm.zai` section is not read" callout) |
| mdBook | `docs/src/user-guides/switching-providers.md:17-20` and the whole section `:162-188` ("Z.ai (environment-only, unprofiled)"), `docs/src/user-guides/reasoning-effort.md:472-481`, `docs/src/getting-started/configuration.md:20-22`, `:125`, `:132-151`, `:164`, `docs/src/appendix/provider-expansion.md:58-64`, `docs/src/api-reference/feature-flags.md:55`, `:63` |
| CHANGELOGs | root `CHANGELOG.md:18` and the `### Changed` `LlmConfig::validate` entry; `crates/paladin-llm/CHANGELOG.md:14` and its `### Changed` entry |
| ADR | `.planning/decisions/0045-additional-llm-provider-selection.md:168-173` |

**Drift tests that pin the tables** (both in `crates/paladin-llm/src/registry/mod.rs`, compiled only with all ten features, so run with `--all-features`): `switching_page_tests` (`:2358`; `PROVIDERS` `:2365`; behaviour table 11 columns, per-provider "adapter-wide fallback" row for providers with an empty seeded table; response-mapping table asserts the nine in fixed order, `:~2634`) and `reasoning_page_tests` (`:2865`; `PROVIDERS` `:2875`; mapping table, declared-wire rows with `unverified: <reason>` for providers with no wire, per-model effort table). Because Ollama already has an empty seeded table and an `unverified` wire row, **z.ai can honestly take its rows before the probe** as an adapter-wide-fallback row and an `unverified:` wire row; the probe tail then replaces them with seeded rows. Skip rule: the checks skip only when the tree has no `docs/` directory (Docker image). The page order is fixed per page; pick where z.ai sits (recommended: append after `openai-compatible`, least churn) and apply it to both tests and both pages consistently.

## Code Examples

### The shared finish-reason arms (recommended shape)
```rust
// Source: crates/paladin-llm/src/compat/engine.rs:1069-1077 (current), extended per Open Call 1
fn map_finish_reason(reason: Option<String>) -> FinishReason {
    match reason.as_deref() {
        Some("stop") => FinishReason::Stop,
        Some("length") => FinishReason::Length,
        Some("content_filter") | Some("sensitive") => FinishReason::ContentFilter,
        Some("function_call") => FinishReason::FunctionCall,
        // Not `Length`: that would advise "retry with a larger max_tokens" for a context failure.
        Some("model_context_window_exceeded") => {
            FinishReason::Error("model_context_window_exceeded".to_string())
        }
        Some("network_error") => FinishReason::Error("network_error".to_string()),
        Some(other) => FinishReason::Error(format!("Unknown finish reason: {}", other)),
        None => FinishReason::Stop,
    }
}
```

### Scripted vendor bodies for the tests (shapes from docs; probe confirms)
```rust
// Balance 429, nested-string-code shape (api-code page): must be UsageLimitExceeded, no gate
json!({"error": {"code": "1113", "message": "Insufficient balance or no resource package. Please recharge."}})
// Flat-integer-code shape (chat-completion Error schema): must ALSO be UsageLimitExceeded
json!({"code": 1113, "message": "..."})
// Rate 429: must stay RateLimitExceeded and DO record a Cadence gate
json!({"error": {"code": "1302", "message": "..."}})
// 200 with sensitive finish and empty text: Ok(ContentFilter), not EmptyCompletion
json!({"choices":[{"index":0,"message":{"role":"assistant","content":""},"finish_reason":"sensitive"}],
       "usage":{"prompt_tokens":5,"completion_tokens":0,"total_tokens":5}})
```
(The message strings are illustrative; the documented meanings are in the code table above. Never copy a vendor message into a test as if it were captured evidence.)

### The commands that prove each success criterion
```bash
# SC2: the three provider_factory tests, z.ai-only (measured red today, must be green)
cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory

# SC3/SC4 drift modules need every adapter
cargo test -p paladin-llm --all-features --lib

# Swap matrix (root crate; required-features = llm-all)
cargo test -p paladin-ai --features llm-all --test provider_swap_matrix

# Roundtrip fixtures and the example-builds-every-agent test
cargo test -p paladin-ai --test config_example_roundtrip
cargo test -p paladin-ai --lib --features web-server,llm-all the_shipped_example_config_builds_every_agent_it_describes

# SC1 gates
bash scripts/check-migration-allowlist.sh        # register vs allowlist vs manifest allows
bash scripts/check-semver.sh                      # per published package, patch, default features
make api-surface && make check-gates && make test-shell-guards

# Probe harness, offline only (no key) -- plan check before the operator gate
cargo run -p paladin-llm --example live_vendor_smoke \
  --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible \
  -- --probe --dry-run --models z.ai=glm-5.4

# Operator gate (needs ZAI_API_KEY; same --features list; after --dry-run recorded the call count)
#   ... -- --probe  --models z.ai=glm-5.4,glm-5.3
#   ... -- --usage  --models z.ai=glm-5.4,glm-5.3
#   ... -- --effort --models z.ai=glm-5.4   (each call capped at 2048 output tokens)
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| z.ai flagship `glm-5.3` (read 2026-11-17) | docs.z.ai reference lists `glm-5.4` as default; `glm-5.3` still in the enum | Observed 2026-12-09 | The adapter default is now one version behind the vendor's own default; the probe settles it. |
| Finish reasons: OpenAI four | z.ai adds `sensitive`, `model_context_window_exceeded`, `network_error`, `tool_calls` | Documented | Shared engine's unknown-string path currently handles them as `Error("Unknown ...")`. |
| `thinking` cannot be disabled on `glm-5.4`/`glm-5.3`/`glm-5.3-flash*`; effort `low`/`high`/`max`, default `max`; `glm-5.2` also `none`/`minimal`, coerces `low`/`medium` to `high` | Milestone FEATURES.md reading of the same docs | 2026-12-02 | An unseeded `glm-5.2`-style coercion is exactly what `EffortSupport` refuses; only probe-distinct levels may be listed. |
| 429 business codes: `1302`, `1305` rate/capacity; `1113`, `1308`-`1321` balance/plan | api-code page (this session) is richer than the milestone note (adds `1309`, `1311`, `1313`-`1315`) | 2026-12-09 | Use the fuller table; all are inference until captured. |

**Deprecated/outdated:** the Phase 59 research assumption that `check-migration-allowlist.sh` reads §11.2 (it now reads §12.2, `OPEN_REGISTER="12"`); the allowlist file header still says "EMPTY AS OF PHASE 52" though it now carries Phase 61 and 62 entries (a stale header line the planner may refresh in the same commit).

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `cargo semver-checks` also reports a lint on the facade `paladin-ai` for the re-exported `LlmConfig` (the milestone PITFALLS note says so but "read the exact id from the first red run"; this session measured only `paladin-llm`) | Gate machinery | If it does not fire, the `paladin-ai` allowlist entry and manifest allow are unneeded, and the roadmap's "both" wording needs owner clarification. If it fires with a different lint id, the entry names the wrong lint and the gate fails. |
| A2 | z.ai's `1113`, `1308`-`1321` are balance/plan walls that backoff cannot clear, and `1302`/`1305` are transient | Open Call 2 | A transient code in the quota list would make a recoverable throttle a permanent halt that does not hop the chain; a quota code left out would keep pacing on a wall. Re-verify in the tail plan. |
| A3 | The real error body is `{"error":{"code":"..","message":".."}}` (api-code page) rather than the flat integer-code shape (reference schema) | Pitfall 3 | Parser tolerant of both mitigates; unmitigated, the split silently fails. |
| A4 | `sensitive` means "content blocked by policy" and `model_context_window_exceeded` means "prompt plus output filled the window"; docs define neither value | Open Call 1 | The mapping reads a name, not a definition; a probe may show different behaviour (for example a `sensitive` finish carrying partial text). |
| A5 | `1311` (plan lacks the model) on a Coding Plan key, or a request burst for `1302`, can provoke a quota-class or rate-class 429 body cheaply | ZAI-05 | The method may not work, may spend money, or may trip an abuse policy; it needs owner approval and may end as "owner-accepted unverified" (precedent R-2). |
| A6 | `glm-5.4` is serving and accepts calls on the owner's account | Open Call 5 | The probe default call may 404 for it; then `glm-5.3` stays. |
| A7 | Neither `ReasoningWire::TopLevelEffort` nor `ThinkingObject` matches z.ai's `thinking{type}` plus top-level `reasoning_effort` pair exactly | ZAI-05 tail | A new additive `#[non_exhaustive]` `ReasoningWire` variant and engine request code may be needed, enlarging the tail plan. |
| A8 | An operator wants a z.ai quota wall to short-circuit a fallback chain (matching OpenAI/Anthropic/DeepSeek) | Pitfall 4 | If the owner wants z.ai to hop on quota, a different mapping or a chain option is needed; it is a behaviour change either way. |
| A9 | Seeding z.ai in the docs tables before the probe as "adapter-wide fallback" rows is acceptable to the owner as "described as a full provider" for ZAI-06 | ZAI-06 | If the owner wants the tables to carry seeded z.ai models, ZAI-06 cannot complete before the operator gate. |
| A10 | The sandbox has no `ZAI_API_KEY` and no attached operator machine, so no live call can be made here | Environment | If a key arrives mid-phase the gate ordering changes; no research claim depends on it. |

## Open Questions

1. **Finish-reason scope: shared engine versus z.ai-only hook.**
   - What we know: the shared `map_finish_reason` is the only place that runs before `classify_completion`; adding arms is a zero-API change that also affects the five other presets (which never emit these strings); a per-preset hook is a public-struct addition on `CompatEngineConfig`.
   - What's unclear: whether the owner wants other presets (notably `openai-compatible` pointed at an arbitrary server) to inherit `sensitive` to `ContentFilter`.
   - Recommendation: shared arms (Open Call 1, option A); owner-undecided, record or gate it.

2. **`regain_hint` for a quota 429.**
   - What we know: `UsageLimitExceeded.regain_hint` is display-only prose lifted from the body; z.ai documents reset times in the message for `1308`, `1310`, `1316`-`1321`; the override receives only the redacted, bounded excerpt.
   - What's unclear: whether to lift the vendor message at all before a real body is seen.
   - Recommendation: lift `error.message` (bounded) only for the reset-time codes, `None` otherwise; revisit from captured bodies. Owner-undecided.

3. **Quota-body capture method and spend (ZAI-05).**
   - What we know: the harness cannot provoke a quota body and treats every 429 as quota-shaped.
   - What's unclear: whether the owner has an unfunded or plan-limited key, accepts a deliberate burst, or accepts "unverified" per R-2.
   - Recommendation: ask at the human gate before running; if no safe method exists, record "owner-accepted unverified" and keep the documentation-derived mapping labelled as unmeasured.

4. **Does the facade fire a semver lint (A1)?** Measure first (plan task 1), on a machine with disk space, then write the register rows the measurement justifies.

5. **Ordering of z.ai in the two docs tables and the ten-provider drift tests.** Recommended: append after `openai-compatible`; owner-undecided but low risk. Also coordinate the `PROBE_DATES` edit with Phase 66.

6. **Adjacent z.ai 400 codes (`1301` sensitive, `1261` prompt too long).** Today they fall to `InvalidPrompt`. Mapping them is plausible but outside ZAI-03/ZAI-04 and unevidenced; recommend deferring and recording it as a follow-up, not scoping it in silently.

7. **Which model becomes the default after the probe.** Owner decision on probe evidence (Open Call 5); until then `glm-5.3`.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| `cargo` / Rust toolchain | all builds | yes | 1.97.1 active; 1.94.0 and nightly-2026-09-20 installed | none needed |
| `cargo-semver-checks` | SC1 measurement | yes | 0.50.0 | CI `Semver Checks` job |
| `cargo-public-api` + `nightly-2026-09-20` | `make api-surface` | yes | installed | none needed |
| `python3` | gate scripts (tomllib) | yes | 3.13.18 | none needed |
| crates.io index | baseline fetch for semver | yes (HTTP 200 via proxy) | n/a | none needed |
| docs.z.ai | context only | yes (reachable via proxy, read 2026-12-09) | n/a | milestone FEATURES.md copy |
| `ZAI_API_KEY` | ZAI-05 probe | **no** | n/a | **None. The probe is the operator gate; criteria 1-4 build without it.** |
| Operator machine / attached host | running the probe | no attached machine listed | n/a | Owner-directed devcontainer run (`.devcontainer/` passes the key through) |
| Free disk | facade semver run | **tight: 1.2 GB free; repo `target/` is 52 GB** | n/a | Run the facade measurement in CI or on the operator's machine; do not create a second target directory |

**Missing dependencies with no fallback:** `ZAI_API_KEY` (blocks ZAI-05 only).
**Missing dependencies with fallback:** disk space for the facade semver measurement; an operator host for the probe.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in test harness (`cargo test`), `tokio::test`, `mockito` 1.7.2 wire mocks, `serial_test`, shell guard tests under `tests/scripts/` |
| Config file | per-crate `Cargo.toml`; `[[test]] provider_swap_matrix` has `required-features = ["llm-all"]` (`Cargo.toml:452-456`); no separate test config |
| Quick run command | `cargo test -p paladin-llm --no-default-features --features zai --lib zai` and `... provider_factory` (about 4 minutes cold in this sandbox, seconds warm) |
| Full suite command | `cargo test -p paladin-llm --all-features --lib` then `cargo test -p paladin-ai --features llm-all,web-server --test provider_swap_matrix --test config_example_roundtrip` then `make check-gates test-shell-guards api-surface` and `make security` |

### Phase Requirements to Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| ZAI-01 | `llm.zai` block deserialises, `get_provider_config("zai"/"ZAI")` returns it, factory builds from block with `${ZAI_API_KEY}` and from env fallback, unset placeholder is a named error | unit | `cargo test -p paladin-llm --no-default-features --features zai --lib config::llm provider_factory::tests::from_config` | New tests, Wave 0 |
| ZAI-01 | MIGRATION 12.2 row, allowlist entries, crate-wide allows are set-equal | shell guard | `bash scripts/check-migration-allowlist.sh && bash tests/scripts/check-migration-allowlist_test.sh` | Script and test exist; new rows and entries |
| ZAI-01 | Semver gate reports a non-zero check count with the allow in force | gate | `bash scripts/check-semver.sh` (per package) | Exists |
| ZAI-02 | The three vacuity-guard tests pass z.ai-only | unit | `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory` | Tests exist; helpers and arrays need edits |
| ZAI-02 | z.ai in the swap matrix (5 case macros, `PROVIDERS` 10, `matrix_covers_every_provider`) | integration | `cargo test -p paladin-ai --features llm-all --test provider_swap_matrix` | Add rows |
| ZAI-02 | Example and full fixture carry `llm.zai`; verbatim-example exact set includes `zai`; every example key is in the fixture | integration | `cargo test -p paladin-ai --test config_example_roundtrip` | Edit `want`, example, fixture |
| ZAI-02 | The shipped example builds an agent per compiled provider including z.ai | unit | `cargo test -p paladin-ai --lib --features web-server,llm-all the_shipped_example_config_builds_every_agent_it_describes` | Remove skip, add `&mut llm.zai` |
| ZAI-03 | `sensitive` to `ContentFilter` (buffered and streamed, empty text stays `Ok`); `model_context_window_exceeded` to `Error("model_context_window_exceeded")` not `Length`, empty text is `EmptyCompletion` without `Length` advice | unit | `cargo test -p paladin-llm --features zai --lib compat::engine zai::adapter response_guards` | New tests, Wave 0 |
| ZAI-04 | Quota 429 (codes `1113`, `1308`, `1316`, both body shapes, elided body) is `UsageLimitExceeded`, one HTTP call, no Cadence gate; `1302`, `1305`, unknown code stay `RateLimitExceeded` and record a gate; key echo is redacted | unit (mockito + `tokio start_paused` + in-memory cadence port) | `cargo test -p paladin-llm --features zai --lib zai::adapter cadence` | New tests, Wave 0 |
| ZAI-05 | Harness gap closure: stop 2 and 4 probes and quota-capture plan appear in `--dry-run` and in the offline unit tests | unit + dry-run | `make test-llm-examples` and `... --probe --dry-run` | New probe kinds, Wave 0 |
| ZAI-05 | A dated, scrubbed probe transcript exists and every seeded row/effort/stop/default cites it; `PROBE_DATES` carries its date | doc + unit | `cargo test -p paladin-llm --all-features --lib registry::seeded_tests` | **Operator gate; cannot run without `ZAI_API_KEY`** |
| ZAI-06 | No "is not read" statement remains; docs rows for z.ai match the adapters | unit (drift) + grep | `cargo test -p paladin-llm --all-features --lib switching_page_tests reasoning_page_tests` and a grep for `llm.zai`/`not read`/`environment-only` over the table in this file | Edit both drift modules to ten providers |
| ZAI-06 | The unread-pin test is gone | grep | `grep -rn "a_zai_yaml_section_still_loads_but_is_not_read" crates` must return nothing | n/a |

### Sampling Rate
- **Per task commit:** the quick command for the touched module plus `cargo fmt --check` and `cargo clippy -p paladin-llm --features zai -- -D warnings`.
- **Per wave merge:** the full `paladin-llm --all-features` run, the swap matrix, the roundtrip test, `bash scripts/check-migration-allowlist.sh`, `make check-gates`.
- **Phase gate:** full suite plus `make security`, `make api-surface`, `scripts/check-semver.sh` for `paladin-llm` and `paladin-ai`, and coverage at or above the 82 % workspace floor, green before `/gsd-verify-work`. The ZAI-05 transcript and seeded rows are verified separately after the operator gate.

### Wave 0 Gaps
- [ ] `65-SEMVER-MEASUREMENT.md` run for `paladin-llm` and `paladin-ai` with the field added (resolves A1).
- [ ] New unit tests in `crates/paladin-llm/src/config/llm.rs` for the block and the generic `default_provider: "zai"` validation (replacing the two z.ai-specific `validate` tests).
- [ ] New z.ai buffered and stream tests for `sensitive` and `model_context_window_exceeded`, plus engine arm tests (`compat/engine.rs` near `:1822`).
- [ ] New z.ai 429 tests (quota, rate, unknown code, four body shapes, elided body, redaction) and one Cadence no-gate test.
- [ ] Harness: stop-2 and stop-4 probe kinds (and a stop-truncation behaviour check), quota-capture procedure; offline tests and `--dry-run` output.
- [ ] Framework install: none (all frameworks present).
- [ ] Operator gate scaffolding: `65-SEED-PROBE.md` header template (provenance, runs table, scrub check) copied from `50.1-SEED-PROBE.md`.

## Security Domain

`security_enforcement` is not set to `false` in `.planning/config.json` (the key is absent), so the section applies. The phase moves a credential into a YAML block, adds an error-body parser and adds an operator probe that touches a real key.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | yes (outbound API key) | Exact `${NAME}` placeholder grammar; an unresolved placeholder is an error, never sent as the key (`layers.rs`); empty key refused at construction |
| V3 Session Management | no | n/a |
| V4 Access Control | no | n/a |
| V5 Input Validation | yes | Base URL must be `http://`/`https://` (`ZaiConfig::validate`); model id validated (`layers::validate_model_id`: length, whitespace, `..`, `?`, `#`, `%`, leading `/`); `max_retries` capped at 10; the vendor error body is parsed as untrusted JSON with a bounded excerpt |
| V6 Cryptography | no new | No hand-rolled crypto; key never logged or serialised |
| V7 Error Handling and Logging | yes | Redact-then-bound (`redaction.rs`); `regain_hint` built only from the redacted excerpt; `LlmProviderConfig` `Debug` prints `<redacted>`; `api_key` is `skip_serializing` (WR-04) |
| V10 Malicious Code / V14 Config | yes | `config.example.yml` and fixtures carry only `${ZAI_API_KEY}` or an obviously fake literal; `scripts/check-key-shapes.sh` knows the z.ai key shape (32 hex, dot, 16 alnum), so a fixture must not resemble one |

### Known Threat Patterns for this stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| API key leaks through an echoed error body into `regain_hint`, an error or a log | Information disclosure | The override is handed `diagnostic_excerpt(body)` (redacted first, then bounded); never read the raw body; test with a body that echoes the key |
| Key leaks through `Debug`/serialisation of `LlmConfig` now carrying a z.ai block | Information disclosure | Existing `LlmProviderConfig` `Debug` redaction and `skip_serializing`; the roundtrip test `serialised_settings_carry_no_llm_api_key_and_no_webhook_secret` must still pass with the zai block in the fixture |
| Credential forwarded on a redirect to another host | Information disclosure | z.ai preset already sets `redirect_policy: Some(Policy::none())` (`adapter.rs:436`); a config-supplied `base_url` is operator-chosen, so the redirect refusal is the control; no change |
| `${ZAI_API_KEY}` unset leads to the literal placeholder sent as a bearer token | Spoofing / disclosure of config | `SecretSource::MissingEnv` is an error naming the variable, never a value |
| A forged or malformed 429 body flips pacing or halts a run | Tampering / denial of service | Status-gate the override to 429, key it on a closed code list, fall through to the conservative `RateLimitExceeded` for anything unknown; a hostile gateway can at worst make z.ai calls permanent-fail, the same as any provider's `insufficient_quota` |
| Probe transcript commits a key or secret-shaped string | Information disclosure | Scrub scan before commit (precedent `50.1-SEED-PROBE.md` "Scrub check"); the raw transcript is never committed; `check-key-shapes.sh` runs in `make check-gates` |
| Probe spends money unboundedly | Denial of wallet | `--dry-run` first to record the call count; `--effort` calls are capped at 2048 output tokens; owner approves a ceiling before the human gate |

The manual credential-handling review in `security.instructions.md` applies to every changed file here; there is no merge-gating Rust SAST (CodeQL is advisory), so the review is the primary control and the plan must include it as an explicit verification step, not a tool run. Run `make security` and `cargo clippy -- -D warnings`. Do not add a Snyk step.

## Sources

### Primary (HIGH confidence) — measured or read in this session
- Codebase reads with line numbers: `crates/paladin-llm/src/{zai/adapter.rs, config/{llm,layers,bridge}.rs, provider_factory.rs, compat/engine.rs, response_guards.rs, http_status.rs, cadence.rs, fallback.rs, openai/adapter.rs, anthropic/adapter.rs, registry/{mod,seeded}.rs, reasoning.rs, redaction.rs}`, `crates/paladin-ports/src/output/llm_port.rs`, `tests/{provider_swap_matrix,config_example_roundtrip,consumer_surface_muster}.rs`, `src/infrastructure/web/agent_host.rs`, `crates/paladin-llm/examples/live_vendor_smoke.rs`, `scripts/{check-migration-allowlist,check-semver}.sh`, `.cargo/semver-checks-allowlist.toml`, `MIGRATION.md` 12.x.
- `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory` run: 14 passed, 3 failed (the three named tests, causes as in Pitfall 1).
- `cargo semver-checks check-release --package paladin-llm --default-features --baseline-version 0.11.1 --release-type patch` on a scratch copy with `pub zai: Option<LlmProviderConfig>` added: `223 checks: 222 pass, 1 fail`, lint `constructible_struct_adds_field`. The scratch worktree and target were removed afterwards.
- `bash scripts/check-migration-allowlist.sh`: green on the current tree.
- `.planning/milestones/v0.11.0-phases/{50,50.1,51}-*/…-PROBE.md` headers and `.planning/decisions/0061-per-model-parameter-support-policy.md`, `0045-additional-llm-provider-selection.md`.

### Secondary (MEDIUM confidence) — official vendor documentation, context only, never seed evidence
- https://docs.z.ai/api-reference/api-code (business codes, error shape), accessed 2026-12-09.
- https://docs.z.ai/api-reference/llm/chat-completion (finish values, `stop` prose versus `maxItems: 4`, default model `glm-5.4`, model enum, `Error` schema), accessed 2026-12-09.
- Prior z.ai facts F1-F12 recorded in `zai/adapter.rs` module docs (read 2026-11-17).
- `.planning/research/{FEATURES,ARCHITECTURE,PITFALLS,SUMMARY,STACK}.md` (milestone research, 2026-12-02), including the thinking/effort reading of docs.z.ai.

### Tertiary (LOW confidence) — marked for validation
- The facade semver lint (A1), the 429 balance-versus-rate split (A2), the real error-body shape (A3), the finish-value semantics (A4), quota provocation methods (A5), `glm-5.4` availability (A6), the need for a new `ReasoningWire` variant (A7).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH. No new dependencies; every mechanism verified in the tree.
- Architecture: HIGH for config, factory, engine hooks, Cadence and retry behaviour (read and, for the factory tests and the semver lint, executed).
- Pitfalls: HIGH for the code-structural ones (measured); MEDIUM for z.ai wire pitfalls (documentation only).
- ZAI-04 and ZAI-03 mappings: MEDIUM-LOW until the probe (inference by roadmap's own caveat).
- Gate machinery: HIGH for the `paladin-llm` lint; MEDIUM for the facade (A1).

**Research date:** 2026-12-09
**Valid until:** 2026-12-23 for vendor facts (z.ai moved its flagship between 2026-11-17 and 2026-12-09, so treat docs.z.ai as fast-moving); the in-tree structure claims stay valid until Phases 60-64 and 66-67 land conflicting edits to `registry/mod.rs`, `MIGRATION.md` 12.x and `.cargo/semver-checks-allowlist.toml` (re-read those three files at plan time).
