# Phase 65: z.ai Full Provider - Pattern Map

**Mapped:** 2026-12-09
**Files analyzed:** 22 (create/modify)
**Analogs found:** 21 / 22 (the only gap is the evidence-gated probe transcript, which has an archived precedent)

Line numbers below were read from the live tree on 2026-12-09. Other phases (60-64, 66-67) may shift lines in `registry/mod.rs`, `MIGRATION.md` and the allowlist, so re-read those three at plan time. Excerpts marked "from RESEARCH" are line citations taken from 65-RESEARCH.md that were not re-read here.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `crates/paladin-llm/src/config/llm.rs` (add `zai` field, default, `get_provider_config` arm, recogniser, drop the validate zai branch, rustdoc, remove unread-pin test) | config | request-response | same file, `kimi` field and arms | exact |
| `crates/paladin-llm/src/config/bridge.rs` (stale comment at `:544-545` only) | config | transform | n/a, comment edit | n/a |
| `crates/paladin-llm/src/provider_factory.rs` (tests: `config_with`, `block_driven_names`, `wire_cases`, `CONFIG_RECOGNISED_SPELLINGS`, cfg gates) | test | request-response | same file, `kimi` arms | exact |
| `crates/paladin-llm/src/compat/engine.rs` (`map_finish_reason` arms plus engine tests near `:1822`) | service (protocol engine) | transform | same function | exact |
| `crates/paladin-llm/src/zai/adapter.rs` (`error_override`, tests, config rustdoc) | adapter | request-response | `crates/paladin-llm/src/openai/adapter.rs` (`signals_insufficient_quota`) | role-match |
| `crates/paladin-llm/src/response_guards.rs` (test only: empty-text `Error` finish yields `EmptyCompletion`) | utility | transform | same file | exact |
| `crates/paladin-llm/src/cadence.rs` (test only: quota 429 records no gate) | test | event-driven | existing cadence tests | role-match |
| `crates/paladin-llm/src/registry/mod.rs` (drift modules to ten providers, `PROBE_DATES`) | test | transform | same file, `switching_page_tests` and `reasoning_page_tests` | exact |
| `crates/paladin-llm/src/registry/seeded.rs` (tail plan only, `ZAI` rows) | config (seed table) | transform | `seeded::KIMI` and the `50.1-SEED-PROBE.md` precedent | role-match |
| `tests/provider_swap_matrix.rs` | test | request-response | same file, `kimi` rows | exact |
| `tests/config_example_roundtrip.rs` | test | file-I/O | same file, `:238-271` exact set | exact |
| `src/infrastructure/web/agent_host.rs` (`:2318-2340`) | test | request-response | same block | exact |
| `config.example.yml` | config | file-I/O | its own `kimi:` and `gemini:` blocks | exact |
| `crates/paladin-llm/Cargo.toml` and root `Cargo.toml` (`[package.metadata.cargo-semver-checks.lints]`) | config | n/a | `crates/paladin-eval/Cargo.toml:94-99` | exact |
| `MIGRATION.md` (12.2 `Y` row, 12.1 behavioural rows, 12.5) | config (register) | n/a | 12.2 `paladin-eval` / `paladin-ai-core` rows | exact |
| `.cargo/semver-checks-allowlist.toml` | config | n/a | `paladin-ai-core` `constructible_struct_adds_field` entries (`:108-141`) | exact |
| `CHANGELOG.md`, `crates/paladin-llm/CHANGELOG.md` | docs | n/a | their own `[Unreleased]` | exact |
| `crates/paladin-llm/examples/live_vendor_smoke.rs` (stop 2 and 4 probe kinds, quota-capture procedure) | utility (operator harness) | request-response | same file, `ProbeKind::StopOne` / `StopFive` | exact |
| `docs/src/**`, `crates/paladin-llm/README.md`, ADR-0045 | docs | n/a | each file's own Kimi/Ollama rows | role-match |
| `65-SEMVER-MEASUREMENT.md` | docs (evidence) | n/a | `62-SEMVER-MEASUREMENT.md` | exact |
| `65-SEED-PROBE.md`, `65-EFFORT-PROBE.md` (operator gate) | docs (evidence) | batch | `.planning/milestones/v0.11.0-phases/50.1-SEED-PROBE.md` | exact |
| `.cargo` / `scripts/*` | n/a | n/a | no change needed (set-equality gate already covers the new rows) | n/a |

## Pattern Assignments

### `crates/paladin-llm/src/config/llm.rs` (config, request-response)

**Analog:** the `kimi` field in the same file.

**Field and default** (lines 262-263, 289):
```rust
    /// Kimi (Moonshot AI) configuration.
    pub kimi: Option<LlmProviderConfig>,
    ...
            kimi: None,
```
Add `/// Z.ai configuration.` `pub zai: Option<LlmProviderConfig>,` after `gemini` (line 271) and `zai: None,` in `Default` (line 293). The struct has no `#[serde(default)]`, so `Option` absence is tolerated (doc at `:240-241`). This is the one registered semver break (`constructible_struct_adds_field`).

**Accessor arm** (lines 370-382): add `"zai" => self.zai.as_ref(),` beside `"gemini"`.

**Recogniser** (lines 396-410): add `| "zai"` to the `matches!`.

**validate** (lines 334-344): delete the second branch ("A provider this build registers but that has no `llm.<name>` field (Z.ai ...)"), because `zai` now passes `is_recognised_provider_field_name`. Update the "nine" wording at `:314-326`, `:365`, `:391`. Check whether the `provider_names` import is still needed (line 347 still uses it). Replace the two zai validate tests (`:1078-1110`) with the generic ones, and delete `a_zai_yaml_section_still_loads_but_is_not_read` (`:1044-1076`).

**Rustdoc** (lines 244-255): remove the "no `llm.zai` block ... section is silently ignored" paragraph. Also add Z.ai to the `reasoning_wire` vendor list at `:86-95`.

**Test pattern to copy** (YAML block deserialisation, `config/llm.rs:741-766`): the `kimi:` block test with `api_key: "${MOONSHOT_API_KEY}"` and `timeout_seconds`. Clone it for `zai` with `${ZAI_API_KEY}`.

---

### `crates/paladin-llm/src/provider_factory.rs` tests (test, request-response)

**Analog:** same module, `kimi` arms. Pitfall 1 in RESEARCH names all five edit points.

**`block_driven_names`** (lines 1275-1284): delete the `.filter(|name| *name != "zai")` and rewrite the doc comment above it.
```rust
        fn block_driven_names() -> Vec<&'static str> {
            provider_names()
                .into_iter()
                .filter(|name| *name != "zai")
                .collect()
        }
```

**`config_with`** (lines 1292-1303): add `"zai" => config.zai = Some(block),` before the `other =>` panic arm.

**`wire_cases`** (lines 1342-1371): add `#[cfg(feature = "zai")] cases.push(chat("zai", "zai-block-model", true));`. `chat` and `chat_response` are gated by `cfg(any(feature = "openai", ... "openai-compatible"))` at `:1317` and `:1345-1353`, so add `feature = "zai"` to both `any(...)` lists or a z.ai-only build will not compile the helper.

**`CONFIG_RECOGNISED_SPELLINGS`** (`:814`, `[&str; 10]`): add `"zai"` and bump the array length.

Leave the `not(feature = "zai")` exclusions at `:873`, `:988`, `:1024`, `:1056` alone.

**Proof command:** `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory`. Do not run it in the mapping sandbox (disk). CI does not run this build, so name it in the plan.

---

### `crates/paladin-llm/src/compat/engine.rs` (protocol engine, transform)

**Analog:** the current `map_finish_reason` (lines 1069-1078).
```rust
    fn map_finish_reason(reason: Option<String>) -> FinishReason {
        match reason.as_deref() {
            Some("stop") => FinishReason::Stop,
            Some("length") => FinishReason::Length,
            Some("content_filter") => FinishReason::ContentFilter,
            Some("function_call") => FinishReason::FunctionCall,
            Some(other) => FinishReason::Error(format!("Unknown finish reason: {}", other)),
            None => FinishReason::Stop,
        }
    }
```
Target shape is the RESEARCH "Code Examples" block: `Some("content_filter") | Some("sensitive") => ContentFilter`, plus `model_context_window_exceeded` and `network_error` to `Error("<constant text>")`. It is an associated fn with no `self`, called on the buffered path (`:1306`) and the stream path (`:1581`), so one edit covers both. Extend the three existing engine tests near `:1822-1851`.

**`error_override` seam** (lines 1113-1117), where the z.ai override plugs in:
```rust
        if let Some(override_fn) = self.config.error_override
            && let Some(err) = override_fn(status, &self.diagnostic_excerpt(body))
        {
            return err;
        }
```
The override receives the redacted, 512-char-bounded excerpt, and the hook is consulted on the buffered, stream and listing paths.

---

### `crates/paladin-llm/src/zai/adapter.rs` (adapter, request-response)

**Analog:** `crates/paladin-llm/src/openai/adapter.rs`, quota split (`signals_insufficient_quota`, lines 88-98; mapping at `:797-830`, "neither retried nor paced"). Secondary: `anthropic/adapter.rs:721` (`enforced_spend_limit_reached`).

**Parse pattern** (`openai/adapter.rs:88-98`):
```rust
fn signals_insufficient_quota(body: &str) -> bool {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(body) else {
        return false;
    };
    let Some(error) = value.get("error") else {
        return false;
    };
    ["code", "type"]
        .iter()
        .any(|field| error.get(field).and_then(|v| v.as_str()) == Some(INSUFFICIENT_QUOTA))
}
```
Differences z.ai needs: `code` can be a string or a number, the object can sit at `error.code` or top level `code` (RESEARCH Pitfall 3), and a substring fallback is needed because the excerpt is bounded to 512 chars. Compares only short identifiers and never renders body text.

**Insertion point** (`zai/adapter.rs:425-429`), replace this:
```rust
            // No usage-cap (quota) mapping for Z.ai: ... an override would be invented evidence
            // (the D-11a precedent). The shared status mapping applies.
            error_override: None,
```
with `error_override: Some(zai_error_override)` and rewrite the comment, labelling it "unit-tested against a scripted body, not live-captured". The `fn(u16, &str) -> Option<LlmError>` shape and the code table are in RESEARCH Pattern 2. It must status-gate to 429, return `LlmError::UsageLimitExceeded { provider: "zai".to_string(), regain_hint }`, and return `None` for `1302`, `1305` and unknown codes so they stay `RateLimitExceeded` and pace.

**Existing tests to edit:** `zai_default_model_is_unprofiled_and_the_response_says_so` (`:795-808`, tail plan only), `zai_declares_no_reasoning_wire` (`:1328`), `zai_refuses_an_explicit_reasoning_effort_before_any_http_call` (`:1343`). `zai_config_defaults_to_the_documented_endpoint_and_model_by_literal` (`:622-631`) stays unless the owner changes the default model at the gate.

**Test style to copy:** the existing `mockito` tests in `zai/adapter.rs` and `compat::test_support`.

**Credential review (security.instructions.md):** `regain_hint` may only be built from the already-redacted excerpt, and a test must echo a key in the body and assert it is absent from the error. `redirect_policy: Some(reqwest::redirect::Policy::none())` at `:436` stays.

---

### `crates/paladin-llm/src/cadence.rs` test (event-driven)

**Analog:** existing cadence tests using `tokio start_paused` and the in-memory cadence port. `note_failure` returns immediately for any error other than `RateLimitExceeded` (`cadence.rs:288-290`). Test: a 429 with code `1113` makes one HTTP call and records no gate. A 429 with code `1302` records one.

---

### `crates/paladin-llm/src/registry/mod.rs` drift modules (test, transform)

**Analog:** `switching_page_tests` (`:2358`, `PROVIDERS` at `:2365`) and `reasoning_page_tests` (`:2865`, `PROVIDERS` at `:2875`). Grow both `PROVIDERS: [&str; 9]` to ten, appended after `openai-compatible` (least churn). Also edit `seeded_for` (`~:2380`), `build_adapter` (`:2957`) and `read_adapter` (`~:3115`). Ollama is the model for a z.ai pre-probe row, since it has an empty seeded table, an "adapter-wide fallback" row and an `unverified: <reason>` wire row.

`PROBE_DATES: [&str; 2]` (`:1402`) and `every_entry_carries_one_of_the_two_probe_dates` (`:1408`): tail plan only. Coordinate with Phase 66, which also adds a date.

---

### `tests/provider_swap_matrix.rs` (test, request-response)

**Analog:** the `kimi` rows in the same file.

**Provider list** (lines 88-99): `PROVIDERS: [&str; 9]` becomes ten with `"zai"`. Also change `assert_eq!(PROVIDERS.len(), 9)` at `:1219`.

**Row lookup** (lines 102-126):
```rust
    use paladin_llm::kimi::adapter::KIMI_DEFAULT_MODEL;
    ...
        "kimi" => ("kimi", KIMI_DEFAULT_MODEL, Wire::OpenAiChat),
```
Add `use paladin_llm::zai::adapter::ZAI_DEFAULT_MODEL;` and `"zai" => ("zai", ZAI_DEFAULT_MODEL, Wire::OpenAiChat),`. Confirm that constant is public.

**Config switch** (lines 206-227): add `"zai" => config.zai = block,`.

**Case macros** (`:1137-1196`): add a z.ai invocation to each of the five blocks (prompt, model, context, same-agent, empty-stop). The z.ai stop cap is `Some(1)`, so the empty-stop and stop-count cases need the right expectation.

---

### `tests/config_example_roundtrip.rs` and `config.example.yml`

**Analog:** `verbatim_example_round_trips_through_load_from_file` (`:238-271`) keeps an exact set of provider secret paths. Add `"zai"` to the list and fix the "nine exempt secret paths" message. The `EXEMPT` wildcard row (`["llm","*","api_key"]`, `:48-52`) already covers it. Add the `zai:` block to the example (replacing the "Deliberately NO `zai:` block" comment at `config.example.yml:100-108`) and to the full fixture. Use `api_key: "${ZAI_API_KEY}"` and `default_model` equal to `ZAI_DEFAULT_MODEL` (repo convention). Any literal key in a fixture must not match the z.ai key shape checked by `scripts/check-key-shapes.sh` (32 hex, dot, 16 alnum). The test `serialised_settings_carry_no_llm_api_key_and_no_webhook_secret` must still pass.

---

### `src/infrastructure/web/agent_host.rs` (test)

**Analog:** the same block at `:2318-2340`. Add `&mut llm.zai` to the explicit `[&mut llm.openai, ..., &mut llm.openai_compatible]` key-rewriting list, and delete the `if name == "zai" { continue; }` skip, whose comment says "Remove this skip when the block lands."

---

### Semver and migration gate files (config)

**Cargo manifest allow** (analog `crates/paladin-eval/Cargo.toml:94-99`):
```toml
# FIXES-04 (Phase 61): ... The allow is crate-wide for paladin-eval until the
# semver baseline re-pins at the 0.12.0 release.
[package.metadata.cargo-semver-checks.lints]
enum_variant_added = "allow"
```
Add the same table to `crates/paladin-llm/Cargo.toml` with `constructible_struct_adds_field = "allow"`. Add it to the root `Cargo.toml` for `paladin-ai` only if the first measurement shows the facade fires (assumption A1). Neither manifest has the table today.

**Allowlist entry** (analog `.cargo/semver-checks-allowlist.toml:108-113`):
```toml
[[entry]]
crate = "paladin-ai-core"
lint = "constructible_struct_adds_field"
migration_row = "paladin-ai-core | `FieldVersion`"
requirement_id = "ENTITY-08"
justification = "The renamed entity_id is a new public field name on an exhaustively constructible struct (ADR-0067 (e))."
```
Write one entry per measured crate, with `crate = "paladin-llm"`, `migration_row = "paladin-llm | \`LlmConfig\`"`, `requirement_id = "ZAI-01"`, and a second for `paladin-ai` if A1 holds.

**MIGRATION 12.2 row** (analog: any `paladin-ai-core` `Y` row, `MIGRATION.md:35-41`). Columns are `Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req`. The Crate cell is the crates.io package name. The marker cell begins `Y —`, and the text names the measured lint and the crate-wide allow ("suppressed crate-wide for `paladin-llm` in its `Cargo.toml` and mirrored in `.cargo/semver-checks-allowlist.toml`; the allow is retired when the semver baseline re-pins at the 0.12.0 release"). Cite `65-SEMVER-MEASUREMENT.md` like those rows cite 62. The facade row is `Y` only if measured, otherwise a manual `N` row. Land the row, the allowlist entry and the manifest allow in the same commit, since `scripts/check-migration-allowlist.sh` enforces set-equality plus the manifest mirror. Add behavioural rows to 12.1 after `M-B-60` (new key now read, quota 429 no longer hops a fallback chain, finish-reason mapping) and a 12.5 configuration row. No script change is needed.

---

### `crates/paladin-llm/examples/live_vendor_smoke.rs` (operator harness)

**Analog:** `ProbeKind::StopOne` / `StopFive` (`:962-963`), the probe list (`:1054-1064`) and the request bodies (`:1193-1198`). Add `StopTwo` and `StopFour` kinds, ideally with a truncation-behaviour check. Add a quota-capture procedure (the transcript quota section reads "none observed" at `:2111-2113`, and `error_shape` at `:1675` treats every 429 as quota-shaped). Verify offline with `--probe --dry-run` and `make test-llm-examples`. The example's `required-features` lists all ten providers (`Cargo.toml:110`), so commands need the full feature list.

---

### Evidence files (docs)

`65-SEMVER-MEASUREMENT.md` follows `62-SEMVER-MEASUREMENT.md`. `65-SEED-PROBE.md` and `65-EFFORT-PROBE.md` follow `.planning/milestones/v0.11.0-phases/50.1-SEED-PROBE.md` (provenance header, runs table with UTC date and commit, scrub check, `---` rule, verbatim transcript). The tail plan seeds `seeded::ZAI` rows, each with a `// Source ...` comment citing a transcript row. Nothing is seeded from docs.z.ai.

## Shared Patterns

### Typed non-pacing quota error
**Source:** `crates/paladin-llm/src/openai/adapter.rs:88-98, :797-830`; engine hook `compat/engine.rs:1113-1117`.
**Apply to:** `zai/adapter.rs` only. Do not add an `LlmError` variant and do not hard-code a z.ai arm in the shared mapping.

### Redact-then-bound
**Source:** `crates/paladin-llm/src/redaction.rs` (`diagnostic_excerpt`, `RESPONSE_EXCERPT_CHAR_BUDGET = 512`).
**Apply to:** the override and any `regain_hint`. Never read the raw body.

### Block, then env, then default layering
**Source:** `config/bridge.rs::zai_from_layers` (`:593`) and `ZAI_ENV` (`:546-554`); `config/layers.rs` placeholder grammar. No code change; only the comment at `bridge.rs:544-545`.

### Block-driven provider registration
**Source:** `kimi` rows in `config/llm.rs`, `provider_factory.rs` tests and `tests/provider_swap_matrix.rs`. Each is one field, one accessor arm, one test arm and one matrix row.

### Gate co-commit rule
**Source:** `MIGRATION.md` 12.2 header paragraph (line 28). A deliberate break adds the 12.2 row, the allowlist entry and the manifest allow in one commit.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| `ReasoningWire` variant for z.ai (`thinking{type}` plus a top-level `reasoning_effort`) | config enum | request-response | Neither `TopLevelEffort` nor `ThinkingObject` (`reasoning.rs:98-107`) matches exactly (A7). Do not pre-build it. Decide only after the probe. |

## Metadata

**Analog search scope:** `crates/paladin-llm/src/{config,compat,zai,openai,provider_factory.rs}`, `tests/provider_swap_matrix.rs`, `.cargo/`, `MIGRATION.md`, `crates/paladin-eval/Cargo.toml`.
**Files read directly:** 12 (plus 65-RESEARCH.md, which supplied the remaining line citations).
**Pattern extraction date:** 2026-12-09
