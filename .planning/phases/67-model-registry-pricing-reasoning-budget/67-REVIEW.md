---
phase: 67-model-registry-pricing-reasoning-budget
reviewed: 2026-12-14T00:00:00Z
depth: standard
files_reviewed: 35
files_reviewed_list:
  - crates/paladin-battalion/src/engine/graph.rs
  - crates/paladin-battalion/src/engine/graph_doc.rs
  - crates/paladin-llm/src/anthropic/adapter.rs
  - crates/paladin-llm/src/compat/engine.rs
  - crates/paladin-llm/src/config/bridge.rs
  - crates/paladin-llm/src/config/layers.rs
  - crates/paladin-llm/src/config/llm.rs
  - crates/paladin-llm/src/deepseek/adapter.rs
  - crates/paladin-llm/src/gemini/adapter.rs
  - crates/paladin-llm/src/grok/adapter.rs
  - crates/paladin-llm/src/kimi/adapter.rs
  - crates/paladin-llm/src/ollama/adapter.rs
  - crates/paladin-llm/src/openai/adapter.rs
  - crates/paladin-llm/src/openai/responses/mod.rs
  - crates/paladin-llm/src/openai/responses/request.rs
  - crates/paladin-llm/src/openai_compatible/adapter.rs
  - crates/paladin-llm/src/pricing.rs
  - crates/paladin-llm/src/qwen/adapter.rs
  - crates/paladin-llm/src/reasoning_budget.rs
  - crates/paladin-llm/src/registry/mod.rs
  - crates/paladin-llm/src/response_guards.rs
  - crates/paladin-llm/src/sampling.rs
  - crates/paladin-llm/src/zai/adapter.rs
  - crates/paladin-ports/src/input/allowance_admission_port.rs
  - crates/paladin-ports/src/input/assistant_admin_port.rs
  - crates/paladin-web/src/assistant_controller.rs
  - crates/paladin-web/src/error.rs
  - scripts/check-doc-models.sh
  - src/application/services/assistant/resolver.rs
  - src/application/services/assistant/service.rs
  - src/application/services/run/resolver.rs
  - src/application/services/run/submission.rs
  - src/application/services/treasurer/coverage.rs
  - src/application/services/treasurer/mod.rs
  - src/infrastructure/web/run_api_wiring.rs
findings:
  critical: 0
  warning: 4
  info: 5
  total: 9
status: issues_found
---

# Phase 67: Code Review Report

**Reviewed:** 2026-12-14
**Depth:** standard
**Files Reviewed:** 35
**Status:** issues_found

## Summary

The reasoning-budget policy is consistently wired. `judge` runs on every adapter's max-tokens seam before `check_max_tokens`, and an absent cap never gains one. `raise` is logged on every call and recorded in response metadata. The 422 body builders are bounded and carry no credential material. The workflow admission and coverage paths agree with each other, because admission, the boot check and the create/publish check use the same exact `PriceTable::row` lookup.

The four warnings are an unbounded warn-log path in `BudgetLog`, exhaustion of the shared unpriced-model warn-once set by admin-triggerable create/publish traffic, and two gaps in `check-doc-models.sh` (scan scope, and a seeded-block parser that fails open). The info items are minor.

Review scope note (orchestrator): the phase changed 252 files by `git diff ff1c062..HEAD`; this review covers the 35 production files with real logic changes. The remaining ~215 files are one-line model-id sweeps in tests, rustdoc and docs, and test-only code, and were not reviewed.

## Structural Findings (fallow)

None provided.

## Narrative Findings (AI reviewer)

## Warnings

### WR-01: `BudgetLog` warns on every call once 256 distinct (model, cap) pairs are seen

**File:** `crates/paladin-llm/src/reasoning_budget.rs:403-417`
**Issue:** `record_warn` stops remembering new pairs once `warned.len() >= capacity`, but still falls through to `log::warn!` and returns `true`. After that point every request below the floor emits a warn line.

The cap is part of the key and is caller-controlled. Any client that computes `max_tokens` dynamically (remaining context, per-document sizing) produces hundreds of distinct values. With the default policy `warn` and any floor set, a production deployment reaches 256 pairs quickly. From then on, each below-floor request writes a warn line for the life of the process. That is the log-amplification pattern the dedup set exists to prevent, and a client can trigger it deliberately.

`pricing.rs` handles the same problem the opposite way: past capacity it suppresses and announces once. The doc comment ("memory stays bounded and the signal is never lost") hides that the volume is not bounded.

**Fix:** Do not key on the raw cap. Either dedup on (model) alone with the lowest cap seen, or bucket the cap (for example, by power of two). Otherwise, when full, emit one "capacity reached, further warnings suppressed" line via an `AtomicBool` and return `false`, as `UnpricedModelWarnings::should_warn` does.
```rust
if warned.len() >= self.capacity {
    if !self.cap_announced.swap(true, Ordering::SeqCst) {
        log::warn!(target: "paladin::reasoning", "reasoning-budget warn dedup capacity reached; further warn lines suppressed");
    }
    return false;
}
warned.insert(key);
```

### WR-02: Admin-driven create/publish can exhaust the process-wide unpriced-model warn-once set

**File:** `src/application/services/treasurer/coverage.rs:80-100` (called from `src/application/services/assistant/service.rs:154-156`), `crates/paladin-llm/src/pricing.rs:160`
**Issue:** Phase 67 routes boot, assistant create/publish and settle time through one process-wide set, bounded at 256 distinct names. When it is full, `claim_unpriced_model_warning` returns `false` for every new name, after one capacity line.

Before this phase only settle time fed the set. Now `AssistantService::check` claims every unpriced node-model string in a submitted workflow (the `Report` branch, no allowance configured) before persisting. The model strings are free-form admin input and are not validated against any registry.

Failing scenario: no allowance is configured, and automation or a typo-prone client publishes workflows with 256 distinct unpriced node model strings (templated or versioned ids). The set is full. A model that is later actually executed and settled unpriced never logs its "cost reported as unknown" warning. That line is the only runtime signal that spend is unmetered, and it is silently lost.

A model claimed at create time also suppresses the settle-time line. The create-time line says "nothing is refused", which is a different message from the settle-time one.

**Fix:** Keep the cap, but stop admin input from competing with runtime signals. Either give the create/publish/boot report its own bounded set separate from the settle-time set, or claim only models that appear in the compiled graph of a successfully persisted definition. Whichever is chosen, make the capacity-reached line distinguish which set is full.

### WR-03: `check-doc-models.sh` does not scan the per-crate READMEs or crate examples that ship to crates.io

**File:** `scripts/check-doc-models.sh:152-195` (`rust_candidates`, `discover`)
**Issue:** The header says the gate exists because the maintainer's first-run walk on the published crates hit a retired id. The scanned set is the root `README.md`, `docs/src/**/*.md`, `examples/**`, and `src/` plus `crates/*/src/` plus `crates/doc-examples/`.

It does not cover `crates/*/README.md` (ten files exist). Those are the crates.io landing pages for each published crate. It also does not cover `crates/*/examples/*.rs` (for example `crates/paladin-llm/examples/live_vendor_smoke.rs`) or `crates/*/benches`. They contain no stale ids today, so the gate is green, but a deprecated id reintroduced there will never turn it red. That is the exact failure the gate was written to prevent.

**Fix:** Add `crates/*/README.md` to `discover()` as markdown. Add `crates/*/examples` to the example walk with `EXAMPLE_SUFFIXES`. If it is deliberate that the gate stops short of them, say so in the header's "Scanned set" paragraph.

### WR-04: Seeded-id parser fails open when the OPENAI block's closing line changes

**File:** `scripts/check-doc-models.sh:246-279`
**Issue:** `load_seeded` stops reading only on the exact line `"    ];"` (`OPENAI_BLOCK_END`). If the block moves, is re-indented, or is closed differently, the loop never breaks. It then collects every later `model: "..."` row in `seeded.rs` into the set of "seeded OpenAI ids". That includes the ANTHROPIC, DEEPSEEK, KIMI and other tables and any test rows. The result is non-empty, so the `ZERO_SEEDED` guard does not fire. The membership rule silently weakens, because any id from another provider that merely looks OpenAI-shaped now passes.

**Fix:** Treat a block that never closes as a failure, as a missing block already is.
```python
closed = False
for text in lines:
    ...
    if text == OPENAI_BLOCK_END:
        closed = True
        break
...
if inside and not closed:
    return []   # surfaces as ZERO_SEEDED, never a silent widening
```
A stronger option is to end the block at the first line whose stripped text is `];`.

## Info

### IN-01: Rust lexer in the gate does not recognise C-string literals (`c"..."`, `cr"..."`)

**File:** `scripts/check-doc-models.sh:303` (`RUST_START`)
**Issue:** The lookbehind `(?<![A-Za-z0-9_])` on the plain-string alternative rejects a `"` preceded by `c`, so C-string literals (Rust 1.77+) are never lexed as strings. A model id inside one is never scanned. I confirmed this: a model id inside `c"gpt-4 // x"` was not reported, while a following normal string was. A `{`, `}`, `"` or `//` inside such a literal then lands in the code stream, so `balanced_end` can end a `#[cfg(test)] mod` region early or run it to EOF (the fail-open direction). No `c"` literals exist in `src/` or `crates/*/src` today.
**Fix:** Extend the string alternatives to `(?<![A-Za-z0-9_])(?:b|c)?r#*"` and `(?<![A-Za-z0-9_])(?:b|c)?"`, and update `RUST_RAW_HEAD` to match.

### IN-02: Minor consistency issues in the gate script

**File:** `scripts/check-doc-models.sh:119-122, 539, 190-194`
**Issue:**
- (a) A relative `--seeded` resolves against the workspace root, but a relative `--root` or `--allowlist` resolves against the cwd.
- (b) Doc files are split with `str.splitlines()`, which also breaks on `\x0b`, `\x0c`, `\x1c-\x1e`, `\x85` and U+2028/2029. Rust files use `split("\n")`, so reported line numbers and allowlist needle matches can drift in docs containing those characters.
- (c) `os.walk` does not follow directory symlinks, but a symlinked `.md` or `.rs` file pointing outside the root is read. Only matched id tokens are printed, so this is not a leak, but the scan scope is not strictly confined to `--root`.

**Fix:** Resolve all three path options the same way, use `source.split("\n")` for docs, and skip files where `os.path.realpath(path)` is not under `os.path.realpath(root)`.

### IN-03: Verdict-to-action mapping is copied three times

**File:** `crates/paladin-llm/src/openai/adapter.rs:746-768`, `crates/paladin-llm/src/openai/responses/request.rs:221-245`, `crates/paladin-llm/src/reasoning_budget.rs:447-475`
**Issue:** `BudgetLog::apply` already does resolve, judge, log and build `AppliedCap`. The OpenAI chat and Responses builders re-implement the same `match` on `BudgetVerdict`, and the compat engine and other adapters call `apply`. A later change, such as a new verdict or a metadata tweak, has to be made in three places, and a missed copy would change the cap on one OpenAI wire only.
**Fix:** Call `self.budget_log.apply(...)` in both OpenAI builders and use `AppliedCap { cap, requested, effective }`.

### IN-04: A reasoning-budget policy with no floor is silently inert at load

**File:** `crates/paladin-llm/src/config/layers.rs:521-550`
**Issue:** The loader refuses a zero floor and a floor above a model's known maximum output. It does nothing when `reasoning_budget_policy: refuse` (or `raise`) is set at provider level or per model but no floor is in force at either level. The request-side effect is documented as inert (D-01), but an operator who writes only the policy believes requests are guarded and gets no signal.
**Fix:** In `resolve`, when a policy other than `warn` or `ignore` is set and neither the block nor that model supplies a floor, push a load-time warning naming the missing `reasoning_budget_floor` key. Do not refuse, since D-01 says nothing ships by default.

### IN-05: The provided `admit_for_models` is fail-open for any wrapper that forgets to forward it

**File:** `crates/paladin-ports/src/input/allowance_admission_port.rs:237-245`
**Issue:** The default body ignores `models` and calls `admit`. A decorator around `Treasurer` that forwards `admit` and `admit_for_model` but not the new method would silently disable the workflow coverage check, with no compile error. Today only `Treasurer` and test doubles implement the port, so nothing is broken. This is a latent risk on a method whose purpose is enforcement. The CHANGELOG shows the provided method was chosen deliberately, to avoid a semver break.
**Fix:** Keep the default for compatibility, but add a doc warning on the trait that metering implementors and wrappers must forward `admit_for_models`, and add a test double in `paladin-web` or `src/` that asserts forwarding for any wrapper type added later.

---

_Reviewed: 2026-12-14_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
