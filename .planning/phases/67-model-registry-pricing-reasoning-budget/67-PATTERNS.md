# Phase 67: Model Registry, Pricing & Reasoning Budget - Pattern Map

**Mapped:** 2026-12-13
**Files analyzed:** 24 new/modified (plus the repo-wide `gpt-4` sweep, treated as one work item)
**Analogs found:** 23 / 24 (every file has an in-tree sibling; the one weak match is the CodeWorkflow boot seam)

D-20..D-23 are applied: D-10 is a tested seam (no new server input), "reasons" = `profile.reasoning || effort Supported`, tests that need an unseeded id name `gpt-3.5-turbo`, and the Garrison tokenizer `gpt-4` stays as a documented exception. D-04 has no trigger (Treasurer admission never reads the cap), so there is no file for it.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match |
|---|---|---|---|---|
| `crates/paladin-llm/src/reasoning_budget.rs` (new) | utility (pure judge + warn-once log) | request-response (pre-HTTP guard) | `crates/paladin-llm/src/reasoning.rs` (`judge`, `SubstitutionLog`) | exact |
| `crates/paladin-llm/src/sampling.rs` (edit: `RequestNotes`, metadata consts) | utility | transform | itself, `RequestNotes::into_metadata` | exact |
| six request builders (`openai/adapter.rs`, `openai/responses/request.rs`, `deepseek/adapter.rs`, `anthropic/adapter.rs`, `gemini/adapter.rs`, `compat/engine.rs`) | adapter | request-response | `openai/adapter.rs:700-701` | exact |
| `crates/paladin-llm/src/registry/mod.rs` (`ModelOverride` +2 fields, `validate`) | model/config | CRUD (config) | `ModelOverride.timeout_seconds` | exact |
| `crates/paladin-llm/src/config/{llm,layers,bridge}.rs` | config | config plumbing | `reasoning_fallback` path | exact |
| `crates/paladin-llm/src/response_guards.rs` (REASON-09) | utility | transform | itself, `empty_payload` | exact |
| `crates/paladin-llm/src/pricing.rs` (MODEL-05 `pub fn`) | utility | pub-sub-like shared set | `UNPRICED_MODEL_WARNINGS` | exact |
| `crates/paladin-llm/src/conformance.rs` (policy hook) + `tests/golden/reasoning_unset/*.json` | test | request-response | `unset_reasoning_leaves_the_wire_body_unchanged` | exact |
| `crates/paladin-battalion/src/engine/{graph,graph_doc}.rs` (node-model enumerators) | utility | transform | `WarGraph::node_order`/`node` | role-match |
| `crates/paladin-ports/src/input/allowance_admission_port.rs` (`admit_for_models` default) | port | request-response | `admit_for_model` default | exact |
| `crates/paladin-ports/src/input/assistant_admin_port.rs` (`ModelUnpriced` variant) | port/error | request-response | sibling `AssistantAdminError` variants | exact |
| `src/application/services/treasurer/mod.rs` (override) | service | request-response | `Treasurer::admit_for_model` | exact |
| `src/application/services/run/submission.rs` (workflow admit; fork/schedule) | service | request-response | `submit` agent-model branch | exact |
| `src/application/services/run/resolver.rs` (default listing method) | port/service | request-response | `AssistantResolver` + `CodeWorkflowResolver` | role-match |
| `src/application/services/assistant/service.rs` (create/update guard) | service | CRUD | `Validated::Workflow` path | role-match |
| `src/infrastructure/web/run_api_wiring.rs` (boot scan, new line text, D-10 check) | composition root | batch (paged scan) | `scan_stored_agent_models`, `unpriced_reachable_models` | exact |
| `crates/paladin-web/src/{error,assistant_controller}.rs` (422) | controller | request-response | `map_admin_error`, `ApiError::model_unpriced` | exact |
| `scripts/check-doc-models.sh` (+ allowlist) | gate script | file-I/O batch | itself | exact |
| `tests/scripts/check-doc-models_test.sh` + `tests/scripts/fixtures/check-doc-models/<case>/` | test | file-I/O | existing 8 assertions | exact |
| `gpt-4` sweep: `paladin.rs`, `doc-examples/src/support.rs`, rustdoc in `herald.rs`/`allowance.rs`/`cost.rs`, tests | config/test | transform | `gpt-4o-mini` seeded row | n/a (mechanical) |
| docs: `reasoning-effort.md`, `configuration.md`, `treasurer.md`, `switching-providers.md`, `MIGRATION.md`, `CHANGELOG.md`, `config.example.yml` | docs | n/a | existing sections named in RESEARCH Pattern 5 | role-match |
| `crates/paladin-web/openapi.json` + `.project/current-exports.txt` | generated | n/a | regenerate (`UPDATE_OPENAPI=1`, `make api-surface-update`) | n/a |
| `tests/cli/snapshots/*.snap` (4) | test | n/a | hand edit | n/a |
| Garrison `tokenizer: "gpt-4"` (D-23) | config | n/a | no edit; allowlist/document | n/a |

## Pattern Assignments

### `crates/paladin-llm/src/reasoning_budget.rs` (utility, request-response)

**Analog:** `crates/paladin-llm/src/reasoning.rs` (refusal shape `judge` lines 430-482; once-per-instance log `SubstitutionLog` lines 184-238).

**Refusal shape to mirror** (reasoning.rs:443-457, 473-480): a local `refuse` closure that builds `LlmError::unsupported_parameter(param, value, provider, model, reason)` and names the config key that supplied the setting.
```rust
let refuse = |reason: String| {
    let reason = match source_key {
        Some(key) => format!("{reason} (set by `{key}`)"),
        None => reason,
    };
    LlmError::unsupported_parameter("reasoning_effort", requested.to_string(), provider, model, reason)
};
if let (ReasoningEffort::Budget(budget), Some(cap)) = (resolved.effective, max_tokens)
    && budget >= cap
{
    return Err(refuse(format!("a reasoning budget must be below max_tokens ({cap}); ...")));
}
```
For REASON-08 use param `"max_tokens"`, and the reason names the model, effective cap, floor and the exact key (`llm.<provider>.models.<id>.<floor key>` or provider-level key), per D-05.

**Warn-once log to copy** (reasoning.rs:189-237): `Mutex<HashSet<..>>`, capacity const 256, `PoisonError::into_inner`, `log::warn!(target: "paladin::reasoning", ...)`, text names provider, model, integers and metadata keys only.
```rust
let mut warned = self.warned.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
let key = (model.to_string(), requested, effective);
if warned.contains(&key) { return false; }
if warned.len() < SUBSTITUTION_LOG_CAPACITY { warned.insert(key); }
log::warn!(target: "paladin::reasoning", "provider '{provider}' model '{model}': ...");
```
Use key `(model, cap)` for `warn`, `(model, requested, effective)` for `raise`.

**Rules to pin (from RESEARCH Pattern 1):** fires only when floor set, cap `Some(c) < floor`, and model reasons (`profile.reasoning || matches!(profile.effort, EffortSupport::Supported(_))`, D-21); absent cap never fires; per-field precedence model override > provider block > default (`ignore`, no floor); policy runs BEFORE `check_max_tokens` is judged on the raised value (see call-site note).

---

### Six request builders (adapter, request-response)

**Analog:** `crates/paladin-llm/src/openai/adapter.rs:695-701`
```rust
let profile = self.wire_profile(&request.model);
let max_tokens = params.max_tokens.or(self.config.max_tokens);
sampling::check_max_tokens(OPENAI_PROVIDER, &request.model, &profile, max_tokens)?;
```
Add the `reasoning_budget::judge(...)?` call at the same spot in each builder (`openai/responses/request.rs:230`, `deepseek/adapter.rs:709`, `anthropic/adapter.rs:531`, `gemini/adapter.rs:647`, `compat/engine.rs:846`), shadow `max_tokens` with the effective cap, and push the raise record into that builder's `RequestNotes`. Buffered and streamed paths share the builder, so one edit covers both. Anthropic precedent for the refuse test: `a_budget_that_leaves_no_output_room_is_refused_and_never_raises_max_tokens`.

---

### `crates/paladin-llm/src/sampling.rs` (`RequestNotes`, metadata keys)

**Analog:** itself (lines 73, 377-414).
```rust
pub const PARAMS_OMITTED_METADATA_KEY: &str = "paladin.params_omitted";
pub(crate) struct RequestNotes { pub params_omitted: Option<String>, /* ... */
    pub reasoning_requested: Option<String>, pub reasoning_effective: Option<String> }
impl RequestNotes {
    pub(crate) fn into_metadata(self) -> HashMap<String, String> {
        let mut metadata = HashMap::new();
        if let Some(requested) = self.reasoning_requested {
            metadata.insert(REASONING_REQUESTED_METADATA_KEY.to_string(), requested);
        }
        ...
```
Add two `pub const` keys beside `PARAMS_OMITTED_METADATA_KEY` (for example `paladin.max_tokens_requested` / `paladin.max_tokens_effective`) and two `Option<String>` fields stamped only on a raise, so an unset policy leaves metadata unchanged. Update the module doc that lists the keys (line 26).

---

### `crates/paladin-llm/src/registry/mod.rs` (`ModelOverride`)

**Analog:** `timeout_seconds` field (lines 426-433) and `validate` (lines 579-602).
```rust
/// ... Must be at least 1. ... This is not a profile field, so [`apply_to`](Self::apply_to) ignores it.
pub timeout_seconds: Option<u64>,
...
if self.timeout_seconds == Some(0) {
    return Err("timeout_seconds must be at least 1".to_string());
}
```
Add the policy enum field and the floor field the same way (additive on a `#[non_exhaustive]` struct under `deny_unknown_fields`). Validate floor >= 1 here. Policy enum: copy the hand-written `Deserialize` of `OpenAiWire` (lines 452-465) so a misspelling names the valid values. Unlike `wire`, these apply to every provider, so they do NOT go in the "only the openai provider" refusal list.

---

### `crates/paladin-llm/src/config/{llm,layers,bridge}.rs`

**Analog:** `reasoning_fallback` path. `llm.rs:81-85` (field), `:111` (hand-written `Debug` lists it), `:133` (`new()`), `:216` (`with_*` builder); `layers.rs:218` (`Layered` field); `bridge.rs` constructors copy `reasoning_effort`/`reasoning_fallback` (about line 171); ten adapter configs declare `pub reasoning_fallback`.

**Load-time validation pattern** (layers.rs:505-558): collect into `problems`, name the full key path, e.g.
```rust
problems.push(format!(
    "{subject_text}: `llm.{provider}.models.<model>` is invalid: {reason}"
));
```
Add a check that a floor above a known profile `max_output_tokens` is flagged (Pitfall 10). Recommended names: `reasoning_budget_policy`, `min_output_tokens` (Claude's Discretion).

---

### `crates/paladin-llm/src/response_guards.rs` (REASON-09)

**Analog:** itself, lines 57-116.
```rust
pub(crate) fn classify_completion(provider, model, content, finish, refusal: Option<&str>, api_key) -> Result<(), LlmError> { ... }
fn empty_payload(raw_len: usize, finish: &FinishReason) -> String {
    match finish {
        FinishReason::Length => format!(
            "finish_reason=length with empty content ({raw_len} raw chars) — reasoning likely \
             consumed the entire max_tokens budget; retry with a larger max_tokens"
        ),
        other => format!("finish_reason={} with empty content ({raw_len} raw chars) — the model returned no text", finish_label(other)),
    }
}
```
Add a crate-private `CompletionFacts<'a> { effort, output_cap, reasoning_tokens }` argument; only the `Length` arm changes and keeps the sentence containing `max_tokens` (existing assertions at response_guards.rs:229-241, anthropic `:2066`, gemini `:2776`). The non-length arm must NOT contain `max_tokens`. "not reported" keys on `reasoning_tokens == None`, never on provider name. Update the 14 call sites (`bill(...)` already receives `usage` at each).

---

### `crates/paladin-llm/src/pricing.rs` (MODEL-05)

**Analog:** itself, lines 80-130 and 166-185.
```rust
const UNPRICED_MODEL_WARNING_CAPACITY: usize = 256;
fn should_warn(&self, model: &str) -> bool { /* lock, contains, capacity, insert */ }
static UNPRICED_MODEL_WARNINGS: LazyLock<UnpricedModelWarnings> =
    LazyLock::new(|| UnpricedModelWarnings::new(UNPRICED_MODEL_WARNING_CAPACITY));
...
if UNPRICED_MODEL_WARNINGS.should_warn(model) { log::warn!(target: PRICING_LOG_TARGET, ...) }
```
Add one `pub fn` (name is discretionary, for example `first_unpriced_model_warning(model: &str) -> bool`) delegating to `UNPRICED_MODEL_WARNINGS.should_warn`, with rustdoc + doc test, stating it shares the 256-name capacity and whether it normalises dated snapshots (Pitfall 6). Test next to the existing `UnpricedModelWarnings::new(2)` tests (lines 578, 686, 1454). Evidence: `scripts/check-semver.sh --package paladin-llm`.

---

### `crates/paladin-llm/src/conformance.rs` + goldens (REASON-08 golden request)

**Analog:** `unset_reasoning_leaves_the_wire_body_unchanged` (conformance.rs:2001-2042) and `tests/golden/reasoning_unset/<provider>.json`. Fixtures implement `ConformanceFixture` (`fn adapter(base_url: &str) -> Arc<dyn LlmPort>`, line 185). Add an optional trait method with a default so each of the 11 fixtures can build with a policy and floor; do not re-bless existing goldens (Pitfall 12).

---

### `crates/paladin-battalion/src/engine/graph.rs` / `graph_doc.rs` (node-model enumeration)

**Analog:** `WarGraph::node_order()` (graph.rs:704-707) and `node(&NodeId)` (:741-744); `NodeSpec::Paladin { paladin: Box<Paladin>, .. }` (graph.rs:42-50); `WarGraphDoc` (graph_doc.rs:124) and `NodeDoc` (:270).
```rust
pub fn node_order(&self) -> &[NodeId] { &self.node_order }
pub fn node(&self, id: &NodeId) -> Option<&NodeSpec> { self.nodes.get(id) }
```
Enumerator: walk `node_order()`, take `paladin.data.model` for `NodeSpec::Paladin`, recurse into `NodeSpec::Battalion { graph, .. }`, skip `Function`/`Gate`. Doc form: `nodes[].paladin.model`, recursing `nodes[].workflow.graph`. Both additive public items; run `scripts/check-semver.sh` for `paladin-battalion`. Tests: `cargo test -p paladin-battalion node_models`.

---

### `AllowanceAdmissionPort::admit_for_models` + `Treasurer` override (D-09/D-12)

**Analog:** `admit_for_model` default (allowance_admission_port.rs:167-175) and Treasurer impl (treasurer/mod.rs:623-630).
```rust
async fn admit_for_model(&self, subject: &RunAttribution, run_id: Option<&RunId>, model: &str)
    -> Result<Admission, AdmissionError> {
    let _ = model;
    self.admit(subject, run_id).await
}
// Treasurer:
self.admit_inner(subject, run_id, Some(model)).await
```
Add a default `admit_for_models(subject, run_id, models: &[String])` delegating to `admit` (with a doc test like the existing one at line 161), overridden in `Treasurer` to return `AdmissionError::ModelUnpriced { model }` when the principal has a ceiling and any model lacks a row (`PriceTable::row`), deriving NO budget. A principal with no ceiling stays unaffected.

### `src/application/services/run/submission.rs`

**Analog:** lines 614-625 (agent model derived only for `Runnable::Agent`) and error mapping at 93-98.
```rust
let agent_model = match &resolved.runnable {
    Runnable::Agent(paladin) => Some(paladin.data.model.as_str()),
    _ => None,
};
self.admit_and_persist(&mut run, use_latest, agent_model).await?;
// :98  AdmissionError::ModelUnpriced { model } => RunSubmissionError::ModelUnpriced { model },
```
`admit_and_persist` takes `model: Option<&str>` (line 492); extend it to carry the workflow model list for `Runnable::Workflow(graph)`; fork passes `None` today (line 798) and must resolve the frozen assistant first. Tests: extend the recording-Treasurer tests (e.g. `:3418-3427`).

### `src/application/services/run/resolver.rs` (listing method, D-20)

**Analog:** trait at lines 99-107 and `CodeWorkflowResolver` at 111-131 (`graphs: HashMap<String, Arc<WarGraph>>`, `register`). Add a default method returning per-assistant workflow node models (default empty so no implementor breaks); implement for `CodeWorkflowResolver`; aggregate in `ChainedResolver`. Trait change shows in `.project/current-exports.txt`: `make api-surface-update` + CHANGELOG entry. Tests exercise D-10 through `CodeWorkflowResolver`.

### `src/infrastructure/web/run_api_wiring.rs`

**Analogs (same file):**
- Pure filter, lines 781-797 (extend; keep report-only):
```rust
fn unpriced_reachable_models<'a>(treasurer_configured: bool, has_ceiling: bool, prices: &PriceTable,
    reachable: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    if !(treasurer_configured && has_ceiling) { return Vec::new(); }
    reachable.into_iter().filter(|model| prices.row(model).is_none())
        .map(str::to_owned).collect::<BTreeSet<String>>().into_iter().collect()
}
```
- Boot line, lines 806-817: rewrite the "workflow assistants are not refused" and "graph-node models ... not checked" clauses (existing test near `:2061-2068` asserts the old text); keep `model.escape_debug()`.
- Version walk, lines ~940-962: `collect_agent_version_models` filters `AssistantKind::Agent` and reads `body.get("model")`; extend to workflow-kind versions via the `WarGraphDoc` enumerator (D-12: list, do not stop boot).
- Call site, lines 1258-1274: the only caller passes `true, true`; add the code-graph check here (D-10: build ONE error listing every unpriced model per graph, return `Err(String)` like the neighbouring `format!("invalid treasurer configuration: {e}")`), and call the new MODEL-05 `pub fn` before each logged line.

### `AssistantService` + `paladin-web` 422 (D-11)

**Analog:** `map_admin_error` (assistant_controller.rs:272-297) and `ApiError::model_unpriced` (error.rs:208-218, `details = {"model": ..}`).
```rust
AssistantAdminError::AlreadyExists { assistant_id } => ApiError::new(
    StatusCode::CONFLICT, "already_exists", format!("assistant '{assistant_id}' already exists")),
...
other => ApiError::internal(other.to_string()),
```
Add `AssistantAdminError::ModelUnpriced { models }` (the enum is `#[non_exhaustive]`) and an arm before `other`. Decide the multi-model `details` shape; regenerate the OpenAPI baseline (`UPDATE_OPENAPI=1 cargo test -p paladin-web openapi_matches_committed_baseline`); the golden test lists `model_unpriced` four times (`openapi_golden_v0_9.rs`). `AssistantService` has no price table (`service.rs:61-83`); add an optional guard installed only where the Treasurer is built (`run_api_wiring.rs:1233`).

---

### `scripts/check-doc-models.sh` (MODEL-03)

**Analog:** itself. Keep: `DEPRECATED_IDS=("gpt-4")` (line 51), `discover()` (105-117), reason-required stale-detecting allowlist `path|substring|reason` (141-165, 198-207), named `ZERO_FILES` failure (171-174), `OK:`/`FAIL:` summary (209-224), `exec python3 - ... <<'PY'` embedding (90).
```python
def discover():
    for top, suffixes in (("docs/src", (".md",)), ("examples", EXAMPLE_SUFFIXES)): ...
if not files:
    print(f"ZERO_FILES: no file to scan under {root} (README.md, docs/src, examples)")
    sys.exit(2)
```
Add: a `--seeded <file>` flag defaulting to `crates/paladin-llm/src/registry/seeded.rs` that parses the `pub(crate) static OPENAI` block `model: "..."` rows (D-19, one source of truth) with a named failure when zero ids parse (mirror `ZERO_FILES`); the OpenAI-shaped token rule (exclude `text-embedding-*`, treat `<seeded>-YYYY-MM-DD` as seeded, mirroring `pricing.rs::undated_snapshot`); extra discovery of `src/`, `crates/*/src`, `crates/doc-examples` skipping test modules (cut only at `#[cfg(test)]` immediately followed by `mod`, Pitfall 9). Update the header comment, which today says a membership check "is deliberately not built here". Allowlist (with reasons): `openai/vision.rs:160-166` `VISION_MODELS`, `openai/wire.rs:34-35` `gpt-5-pro`, dated-snapshot lookalike rustdoc lines, `sentinel.md` line stays. Run `shellcheck` (`lint-shell`).

### `tests/scripts/check-doc-models_test.sh` + fixtures

**Analog:** itself. Helpers `run_case`, `assert_fire CASE WANT_STATUS DESC NEEDLE...`, `assert_silent CASE DESC NEEDLE...` (lines 51-122); failing cases first, passing second, real tree last (lines 124-174).
```bash
assert_fire quoted 1 "a double-quoted id in a docs page names file:line" \
    "docs/src/page.md:4: deprecated model id 'gpt-4' (double-quoted)" \
    "FAIL: 1 deprecated model literal(s) in 1 file(s)"
```
`run_case` passes only `--root` and `--allowlist`; extend it so a case dir with a `seeded.rs` fixture passes `--seeded`. New cases under `tests/scripts/fixtures/check-doc-models/<case>/`: planted unseeded OpenAI id red; seeded, embedding and dated-snapshot ids green; unparsable seeded file is the named failure. The "red on a planted id" proof must be a fixture, never an edit to real docs (D-19). Note that the real-tree summary regex at line 168 matches the old OK text; keep the OK line format stable or update both together.

---

### `gpt-4` sweep (MODEL-01/02, D-15, D-18, D-22, D-23)

**Analog:** seeded row `crates/paladin-llm/src/registry/seeded.rs:665-669` (`model: "gpt-4o-mini"`, `verified_on: "2026-10-15"`). Mechanical, but NOT a blind `sed` (RESEARCH Pitfalls 1-4):
- Real defaults: `crates/paladin-core/src/platform/container/paladin.rs`, `crates/doc-examples/src/support.rs`, rustdoc in `herald.rs`, `allowance.rs`, `cost.rs`, `temperature_service.rs:142`, content default `content_llm_analysis_service.rs:29` (`gpt-3.5-turbo`) and its comment `crates/doc-examples/src/content.rs:94`.
- Tests needing an unseeded or non-vision id (for example `vision.rs:1371`, `window.rs:274-434`) name `gpt-3.5-turbo` (D-22); list each in the plan.
- Do NOT touch: `VISION_MODELS`, `RESPONSES_ONLY_MODELS`, the Garrison `tokenizer: "gpt-4"` at `crates/paladin-memory/src/config/garrison.rs:35,106` and `config.test.yml:76` (tiktoken name, D-23; record the reason in the allowlist or a comment), `tests/fixtures/config/v0.9.0-config.test.yml`, `crates/paladin-web/tests/fixtures/openapi-v0.9.0.json`, `mock-gpt-4` lookalikes.
- Generated artifacts that move with doc comments: `agent_registry.rs:62`, `validator.rs:43`, `config/agents.rs:392` -> `crates/paladin-web/openapi.json:3070`; `tests/cli/help_output_test.rs:58` and 4 `.snap` files (`cargo-insta` absent, hand edit).
- MODEL-02 thirteen sites: `grove.md:944`, `cli-setup-check.md:106,281`, `cli-usage.md:234`, `cli-onboarding.md:102,118`, `configuration.md:516` (pricing key), `troubleshooting.md:290`, `paladin_full_config.yaml:63,263`, `basic_paladin.yaml:40`, `advanced_paladin.yaml:42`, `sentinel.md:877` (allowlisted, stays).

## Shared Patterns

### Refuse-or-record, never silently change (ADR-0062)
**Source:** `crates/paladin-llm/src/reasoning.rs:430-482`, `sampling.rs:349-366`
**Apply to:** `reasoning_budget.rs` and all six builders. Refusals are `LlmError::UnsupportedParameter` (Permanent, before the retry loop, no `paladin-ports` change); `check_max_tokens` still guards the effective cap against `profile.max_output_tokens` and never clamps.

### Log lines carry no secrets and escape caller text
**Source:** `reasoning.rs:227-235` (names provider, model, effort, keys only), `run_api_wiring.rs:806-817` (`model.escape_debug()`).
**Apply to:** the new warn/raise/refuse text, boot lines and the D-10 boot error. Never an API key, header, body or prompt; redact before truncating any vendor text.

### Additive public surface review
**Source:** `scripts/check-semver.sh --package <name>`; `make api-surface` for facade items.
**Apply to:** `pricing.rs` pub fn (`paladin-llm`), enumerators (`paladin-battalion`), admission method and error variant (`paladin-ports`), resolver method (facade; also `make api-surface-update` + CHANGELOG). The facade-only `api-surface` will not see `paladin-llm` items.

### Config at load: collect problems, name the full key path
**Source:** `crates/paladin-llm/src/config/layers.rs:505-558`
**Apply to:** policy value, floor, floor-above-known-max checks.

### Offline gates: reason-required, stale-detecting allowlist, named zero-scan failure
**Source:** `scripts/check-doc-models.sh:141-224`
**Apply to:** the membership rule and the self-test fixtures.

### TDD, doc tests, coverage floor
Each new `pub` item needs rustdoc plus a doc test (project rule); unit tests live in `#[cfg(test)] mod tests`; coverage floor 82% workspace-wide.

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| D-10 boot input for code graphs | composition root | batch | The shipped server registers no code graphs (`paladin-server.rs:653-654`, ADR-0039); build as a pure check plus resolver listing method tested through `CodeWorkflowResolver`, and say so in the docs (D-20) |
| Vendor budgeting figures in `reasoning-effort.md` | docs | n/a | Must not be written from memory (D-08); needs a `checkpoint:human-verify` task with source URL and date read. Paladin's own measured facts: 4096 chat default (`openai/adapter.rs`), 1000 `PromptParameters::default()` (`prompt.rs:149-159`), 66-SEED-PROBE P-04/P-18, `kimi-k3` table at `reasoning-effort.md:537-544` |

## Metadata

**Analog search scope:** `crates/paladin-llm/src`, `crates/paladin-ports/src`, `crates/paladin-battalion/src/engine`, `crates/paladin-web/src`, `src/application/services/{treasurer,run,assistant}`, `src/infrastructure/web`, `scripts/`, `tests/scripts/`
**Files read for excerpts:** 11 (plus CONTEXT and RESEARCH); line numbers are at HEAD of this session and drift with merges
**Pattern extraction date:** 2026-12-13
