# Phase 61: Durable-Runtime Correctness - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-04
**Phase:** 61-durable-runtime-correctness
**Areas discussed:** Outcome-loss fix mechanism, Dropped submission behaviour, Fence-marker TTL cap, Unquoted price loading

---

## Outcome-loss fix mechanism

### How should a run's terminal status and outcome commit together?

| Option | Description | Selected |
|--------|-------------|----------|
| Atomic port operation | One status-plus-outcome operation on `RunRepositoryPort`; contract clause, three adapters, MIGRATION row; before Phase 63 | ✓ |
| Reorder + finish on redelivery | Outcome first; a redelivered `Running` row carrying an outcome gets its flip finished; no port change, but the intended status must be inferred | |
| Reorder, escalate if it fails | Plain reorder first; atomic operation only if fault injection shows a second execution or settlement | |

**User's choice:** Atomic port operation
**Notes:** Presented with the scout finding that settlement is keyed on `(run_id, attempt)` and a `Running` redelivery re-executes, so a plain reorder cannot meet the one-execution bar.

### Required or default port method?

| Option | Description | Selected |
|--------|-------------|----------|
| Required method | Every implementor atomic; a second deliberate break with its own 12.2 row | |
| Default method | Non-breaking (`insert_with_latest` precedent); fallback keeps the two-write gap for third parties | |
| You decide | Left to research and planning against the re-pinned baseline | ✓ |

**User's choice:** You decide

### Which terminal transitions move onto the atomic operation?

| Option | Description | Selected |
|--------|-------------|----------|
| Every terminal transition | Completion, `persist_failure`, graph branch, and the outcome-first halted/cancelled paths | ✓ |
| Only the status-first paths | The three CR-01 names; halted/cancelled keep their order and window | |

**User's choice:** Every terminal transition

### Legacy terminal rows with no outcome

| Option | Description | Selected |
|--------|-------------|----------|
| Read as-is, document it | No repair, no schema change; documented as unrecoverable | ✓ |
| Explicit "outcome unavailable" | Distinct marker for readers; touches the read path and wire shape | |
| You decide | Left to planning, provided nothing crashes | |

**User's choice:** Read as-is, document it

---

## Dropped submission behaviour

### A caller disconnects after admission, before persist and enqueue

| Option | Description | Selected |
|--------|-------------|----------|
| Run commits anyway | Uncancellable spawned task persists, enqueues and settles its own admission | ✓ |
| Roll the submission back | Finish the insert, then cancel the run and give the admission back | |
| You decide | Left to planning, given the drop-at-every-await test | |

**User's choice:** Run commits anyway

### If the Drop guard still fires with an unsettled admission

| Option | Description | Selected |
|--------|-------------|----------|
| Give it back, log it | Abandon and log at error level; a second notice over a lost one | ✓ |
| Log only, never refund | Drop never touches the Treasurer | |

**User's choice:** Give it back, log it

---

## Fence-marker TTL cap

| Option | Description | Selected |
|--------|-------------|----------|
| Accept, with an ADR-0058 note | No code change; note states the 30-minute bound and the non-deterministic-node consequence | ✓ |
| Change the cap | Tie the marker to the entry TTL; reopens the Phase 57 invariant, needs lock renewal or a counter-linked marker | |
| Accept only if research confirms harmless | Researcher classifies cached node kinds first | |

**User's choice:** Accept, with an ADR-0058 note
**Notes:** Presented with the caveat that the ADR's "deterministic result" premise is weak for LLM-backed nodes and that which node kinds reach the cache was not verified.

---

## Unquoted price loading

### What should the loader do with an unquoted price?

| Option | Description | Selected |
|--------|-------------|----------|
| Refuse only lossy values | Credible unquoted values keep loading; a value that would change fails with a "quote it" error | ✓ |
| Refuse every unquoted number | Quoted strings only; breaks configs with an unquoted `2.50` | |
| Keep the digits | Loader change to bypass `f64` | |

**User's choice:** Refuse only lossy values

### Which fields get the rule?

| Option | Description | Selected |
|--------|-------------|----------|
| Every decimal-string money field | Price axes plus allowance `amount` and `lifetime`, one shared deserializer | ✓ |
| Price axes only | What FIXES-12 literally names | |

**User's choice:** Every decimal-string money field

---

## Claude's Discretion

- Required versus default port method for the atomic operation
- The operation's name and signature
- Root cause and fix for the treasury test flake
- Where the 20-run evidence is recorded
- Refused-price error wording and the `config.example.yml` comment
- Plan and wave breakdown

## Deferred Ideas

- `#[non_exhaustive]` on `RunStatusValue` in the same break
- An explicit "outcome unavailable" reading for outcome-less terminal rows
- Exactly-one-webhook guarantees across a crash between ack and enqueue
- Lock renewal or a counter-linked fence marker
