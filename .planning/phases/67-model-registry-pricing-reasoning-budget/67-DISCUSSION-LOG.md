# Phase 67: Model Registry, Pricing & Reasoning Budget - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-13
**Phase:** 67-Model Registry, Pricing & Reasoning Budget
**Areas discussed:** Reasoning policy shape, Default output caps, Unpriced graph nodes, Id sweep and membership

---

## Reasoning policy shape

### What makes the policy warn or refuse, with no numeric floors allowed

| Option | Description | Selected |
|--------|-------------|----------|
| Operator-set floor (Recommended) | Operator supplies a minimum output cap in config, per provider and per model; nothing fires without one | ✓ |
| Any explicit cap + reasoning | Fires whenever a reasoning model gets an explicit cap, no number | |
| Cap vs Anthropic-style budget only | Fires only where a hard relation already exists | |

**User's choice:** Operator-set floor

### Where the policy and floor can be set

| Option | Description | Selected |
|--------|-------------|----------|
| Operator config only (Recommended) | `llm.<provider>` plus `llm.<provider>.models.<id>`; no `paladin-ports` change | ✓ |
| Request, agent and provider | Mirror `reasoning_fallback` on `LlmRequest`, agent and provider | |
| Provider-wide only | One setting per provider, no per-model override | |

**User's choice:** Operator config only

### What opt-in `raise` may raise

| Option | Description | Selected |
|--------|-------------|----------|
| Any cap, always recorded (Recommended) | Caller-set or default cap raised to the floor; logged and recorded in metadata | ✓ |
| Defaults only, never the caller's | Only a cap Paladin supplied is raised | |
| You decide | Left to the planner | |

**User's choice:** Any cap, always recorded

### A raise that would exceed Treasurer-admitted spend

| Option | Description | Selected |
|--------|-------------|----------|
| Refuse the call (Recommended) | Typed error naming both numbers | ✓ |
| Fall back to the original cap | Send unraised with a warning and a record | |
| Admit against the raised cap | Apply the raise before admission | |

**User's choice:** Refuse the call
**Notes:** User moved to the next area and left the default policy value, the "not reported" wording and adapter coverage to Claude.

---

## Default output caps

### The OpenAI chat wire's compiled 4096 default

| Option | Description | Selected |
|--------|-------------|----------|
| Keep 4096, document it (Recommended) | No request changes; docs explain the trap | ✓ |
| Drop it for reasoning models | Send no cap for a profiled reasoning model | |
| Drop it for all OpenAI models | Remove the compiled default | |

**User's choice:** Keep 4096, document it

### The `PromptParameters` default of 1000

| Option | Description | Selected |
|--------|-------------|----------|
| Keep it, policy and docs only (Recommended) | No default changes; todo closes as documented | ✓ |
| Treat 1000 as 'unset' on the Responses wire | Do not send a defaulted cap on that wire | |
| Change the default to None | Fix at the root in `paladin-core` | |

**User's choice:** Keep it, policy and docs only

### Unmeasured numbers in the budgeting docs

| Option | Description | Selected |
|--------|-------------|----------|
| Quote vendor advice, attributed and dated (Recommended) | Vendor figure as the vendor's, with source and date; human confirms | ✓ |
| Measured facts only | Only Paladin's own probe facts | |
| You decide | Left to the docs plan | |

**User's choice:** Quote vendor advice, attributed and dated

---

## Unpriced graph nodes

### An unpriced node model at graph registration

| Option | Description | Selected |
|--------|-------------|----------|
| Report only (Recommended) | Registration succeeds; one warn line per model | |
| Refuse when the Treasurer is active | Registration fails under spend governance; warns otherwise | ✓ |
| Report at registration, refuse at run | Registration reports; runs refused at admission | |

**User's choice:** Refuse when the Treasurer is active
**Notes:** Chosen over the recommendation. Reverses the Phase 55 D-07 operator contract.

### The refusal for a code-registered graph at boot

| Option | Description | Selected |
|--------|-------------|----------|
| Server refuses to start (Recommended) | Boot fails listing every unpriced node model per graph | ✓ |
| Graph is left unregistered | Server starts without that graph | |
| Registered but runs refused | Graph registers; runs refused at admission | |

**User's choice:** Server refuses to start

### API-created and already-stored workflow assistants

| Option | Description | Selected |
|--------|-------------|----------|
| Refuse new writes, refuse runs of old ones (Recommended) | 422 on create/update; stored versions warned at boot and refused at admission | ✓ |
| Refuse new writes, warn on old ones | Existing versions keep running | |
| Stored versions also stop boot | Any reachable stored version fails the start | |

**User's choice:** Refuse new writes, refuse runs of old ones
**Notes:** User accepted three stated defaults: "Treasurer active" is the boot warning's existing condition; no Treasurer means report only; a run-time-only node model is caught at admission.

---

## Id sweep and membership

### What replaces `gpt-4`

| Option | Description | Selected |
|--------|-------------|----------|
| `gpt-4o-mini` (Recommended) | Seeded and already the docs' default model | ✓ |
| The OpenAI adapter's own default | Reference the existing constant where reachable | |
| Obviously fake ids in tests | Synthetic ids for fixtures that never reach a vendor | |

**User's choice:** `gpt-4o-mini`

### What "the registry" is for the membership check

| Option | Description | Selected |
|--------|-------------|----------|
| Seeded rows only; sweep the rest (Recommended) | An id passes only with a seeded row; unseeded ids are replaced | ✓ |
| Seeded rows plus a dated allowlist | Unseeded ids stay, listed with reason and re-check date | |
| Probe first, then decide | Operator-gated live probe of unseeded ids | |

**User's choice:** Seeded rows only; sweep the rest

### What the check scans

| Option | Description | Selected |
|--------|-------------|----------|
| Copyable material + non-test Rust (Recommended) | Docs, examples, README, plus defaults and rustdoc in source crates | ✓ |
| Copyable material only | Existing scan set | |
| Everything, tests included | Every OpenAI-shaped id in the tree | |

**User's choice:** Copyable material + non-test Rust

### The thirteen illustrative tokens

| Option | Description | Selected |
|--------|-------------|----------|
| Replace all with `gpt-4o-mini` (Recommended) | Pricing-table key included; prices labelled illustrative | ✓ |
| Replace, but you supply the price row | Owner gives real prices at a checkpoint | |
| Flag in place | Allowlist each token | |

**User's choice:** Replace all with `gpt-4o-mini`
**Notes:** User accepted three stated defaults: the check stays an offline script reading `registry/seeded.rs`; the planted-id proof is a self-test fixture; the `sentinel.md` allowlist line stays.

---

## Todos

| Option | Description | Selected |
|--------|-------------|----------|
| Fold all seven (Recommended) | The seven todos marked `resolves_phase: 67` | ✓ |
| Fold none | List as reviewed only | |

**User's choice:** Fold all seven

## Claude's Discretion

- Default policy value and config key names; names of new typed errors
- Which adapters the policy covers
- Wording of the enriched `EmptyCompletion` detail, including "not reported" where a vendor gives no reasoning count
- Whether the membership rule extends `check-doc-models.sh` or sits beside it
- Shape of the `AssistantResolver` listing method and the shared warn-once `pub fn`
- Which seeded id replaces an unseeded one where `gpt-4o-mini` does not fit

## Deferred Ideas

- Per-request or per-agent reasoning-budget policy on `LlmRequest`
- Changing or removing the 4096 default or the 1000 default
- A live probe to seed `gpt-4o`, `gpt-3.5-turbo` and `gpt-4-turbo`
- REASON-11 and REASON-12 (out by roadmap decision)
