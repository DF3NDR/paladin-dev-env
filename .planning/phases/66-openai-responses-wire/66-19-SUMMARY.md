---
phase: 66-openai-responses-wire
plan: 19
subsystem: openai-responses-wire
tags: [openai, responses-wire, no-re-send, aegis, spend-scope, d-21, resp-05, gap-closure]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-17: CountingServer arrival-counting pattern; plan 66-03: LlmError::PostSendFailure and the spend scope settlement"
provides:
  - "paladin_ports::output::spend_scope send-in-flight carrier: SendInFlight guard, mark_send_in_flight, SpendScope::sends_cut_in_flight, SpendScope::child_with_own_sends, cut_in_flight_failure"
  - "The Responses wire arms the guard immediately before send() (one site, open_once) and settles it once the outcome is known"
  - "aegis_attempt reads its own child scope after its timeout fires: a cut send is Permanent and not retried (Formation, Phalanx, Campaign, Conclave)"
  - "The owner's test through PaladinExecutionService: a pro call slower than the Aegis bound reaches the server once"
affects: [66-20 (applies the same reader to the superstep engine and the execution service's wall clock, writes MIGRATION 12.2 and the docs)]

tech-stack:
  added: []
  patterns:
    - "A per-attempt fact crosses crates through the ATTEMPT_SPEND task-local, never through an adapter import"
    - "One child scope per bounded attempt: shared spend accumulator, own send counters linked upward; each reader reads its own scope, so a peer never decides its class"

key-files:
  created:
    - src/application/services/paladin/no_resend_tests.rs
  modified:
    - crates/paladin-ports/src/output/spend_scope.rs
    - crates/paladin-ports/CHANGELOG.md
    - crates/paladin-llm/src/openai/responses/mod.rs
    - crates/paladin-llm/src/openai/responses/stream.rs
    - crates/paladin-llm/src/openai/vision.rs
    - crates/paladin-battalion/src/aegis_attempt.rs
    - crates/paladin-battalion/src/conclave_execution_service.rs
    - src/application/services/paladin/mod.rs

key-decisions:
  - "The mechanism lives in paladin-ports' existing ATTEMPT_SPEND scope (already propagated across every spawn that makes model calls), so no new propagation work and no production dependency edge from paladin-ports or paladin-battalion to paladin-llm"
  - "A count (cut plus still in flight), not a flag: the reader does not depend on whether the timeout combinator has dropped the future yet"
  - "One child scope per bounded attempt instead of a before/after comparison on a shared scope: under Phalanx FirstSuccess a peer's settled send would offset this attempt's cut and re-send it, and a peer's cut would wrongly make a send-less attempt Permanent"
  - "The cut attempt's error is the existing PaladinError::LlmFailure with Transience::Permanent, so the Conclave (is_retryable_error), the engine and the middleware refuse it with no predicate change"
  - "api-surface baseline not refreshed: the root facade baseline (.project/current-exports.txt) lists no paladin-ports spend_scope item, so make api-surface reports unchanged; the surface is recorded in the paladin-ports CHANGELOG and checked by check-semver"

requirements-completed: [RESP-05]

duration: two runs (Task 1 in the prior run; Tasks 2 and 3 in this one)
completed: 2026-12-11
---

# Phase 66 Plan 19: Never re-send a Responses call an Aegis timeout cut in flight Summary

**A Responses-wire call that an Aegis bound on a legacy Battalion pattern cuts in flight reaches OpenAI once and fails `Permanent`; a chat call and an attempt with no send in flight are retried exactly as before (D-21).**

## Performance

- **Tasks:** 3 of 3 (Task 1 tracer c511e83, Task 2 7aca828, Task 3 bb32af9)
- **Files created:** 1; **modified:** 8

## Accomplishments

### Exact signatures (plan 66-20 reads these)

In `paladin_ports::output::spend_scope`, all additive:

```rust
#[must_use = "a guard dropped at once counts the send as cut; settle it when the outcome is known"]
#[derive(Debug)]
pub struct SendInFlight { /* private */ }
impl SendInFlight { pub fn settle(mut self); }          // takes self by value
pub fn mark_send_in_flight() -> SendInFlight;
impl SpendScope {
    pub fn sends_cut_in_flight(&self) -> u32;           // cut + still in flight, this scope and every child made from it
    #[must_use]
    pub fn child_with_own_sends(&self) -> SpendScope;   // shares the spend accumulator, owns fresh send counters linked upward
}
pub fn cut_in_flight_failure(bound: std::time::Duration) -> PaladinError; // LlmFailure { transience: Permanent, status: None, provider: None, message: fixed text }
```

Crate-private, in `paladin-llm`: `responses::open(adapter, model, body, summary) -> Result<(reqwest::Response, SendInFlight), LlmError>`. In `paladin-battalion`: `AttemptFailure::timed_out_after_send(name, attempt, bound)`.

### Behaviour

- **Arming site (one):** `open_once` in `crates/paladin-llm/src/openai/responses/mod.rs`, immediately before `.send()`. It settles on a send error and on a non-408 4xx, and stays armed through the body read on 408/5xx. The buffered path settles after the body read; the stream moves the guard into `drive`'s state and settles at the first machine finish. `vision.rs` has no arming code: `analyze_image` reaches the sender through `send_buffered` and so `open_once`.
- **Reader:** `aegis_attempt::attempt_once` installs `ATTEMPT_SPEND.try_with(child_with_own_sends)` (fresh scope when none is visible) outside the timed future and reads `sends_cut_in_flight() > 0` in the elapsed arm. No before/after comparison.
- **Owner's test request counts** (`no_resend_tests`, root crate, `PaladinExecutionService` over a real `OpenAIAdapter`, `gpt-5.5-pro`, 1 s bound, `max_attempts: 3`, server answers after 3 s):
  - before this plan: 3 requests (each cut attempt retried);
  - after: **1 request**, `BattalionError::Node` with `Timeout(Run)` and `Permanent`;
  - chat control (`gpt-4o`, `/chat/completions`): 3 requests before and after, `Transient`, attempt 3.

### Tests added in Task 2 (all listed `ok`)

- paladin-ports (12 new, `spend_scope` lib now 28): guard outside a scope; arm/settle returns to 0; dropped armed leaves 1; clones share counts; two concurrent guards count 2; child shares the spend accumulator; a cut under the child counts on child and parent; sibling children never see each other; a parent-armed send is not on either child; settle after the scope ended; poisoned counter lock recovered; `cut_in_flight_failure` is Permanent with no URL.
- Responses wire: completed buffered, 503, refused-and-retried under `max_retries: 2`, unbuildable request each leave 0; buffered call dropped by a 1 s timeout leaves 1 with one arrival; stream read to terminal leaves 0, stream ending in a failure item leaves 0, stream dropped after its first delta leaves 1.
- Vision (feature `vision`): `analyze_image_dropped_by_a_timeout_on_a_responses_model_leaves_one_cut_send`.
- `aegis_attempt`: marked send is Permanent and called once; the same without a mark is called three times and stays Transient; **the two concurrent-peer tests** are `a_peer_that_settles_during_a_cut_attempt_does_not_hide_the_cut` (peer listed first, settles at 500 ms, this attempt Permanent and called once, `outer.sends_cut_in_flight() == 1`) and `a_peer_that_is_cut_does_not_make_an_attempt_with_no_send_permanent` (peer cut, this attempt called three times and Transient, outer reads 1); plus `spend_recorded_under_a_bounded_attempt_lands_in_the_enclosing_scope` (the child hides nothing).
- Conclave: `conclave_expert_cut_with_a_send_in_flight_is_not_retried` (marked expert attempted once, unmarked expert three times, `retry_attempts: 2`).

### Gate results

- `cargo test`: paladin-ports lib `spend_scope` 28 and doc 13; paladin-llm `openai::responses` 127; paladin-llm `--all-features` `openai::vision` 18; paladin-battalion `aegis_attempt` 16 and `conclave` 18; root `no_resend_tests` 2.
- `make api-surface`: **unchanged** (4331 items). The root facade baseline does not list `paladin-ports` `spend_scope` items (grep count 0), so `.project/current-exports.txt` was not refreshed.
- `./scripts/check-semver.sh --package paladin-ports`: 220 checks pass, 0 failures. `make check-changelogs`: all 11 crates covered.
- `cargo clippy --workspace --all-targets -- -D warnings`, `-p paladin-llm --all-features`, and `-p paladin-llm --no-default-features --features deepseek`: clean. `cargo fmt --all --check`: clean.
- No production dependency edge from `paladin-ports` or `paladin-battalion` to `paladin-llm`.

## Deviations from Plan

None - plan executed exactly as written. `.project/current-exports.txt` was left untouched because `make api-surface` reported no change (the plan allows this and asks it be recorded here).

## Auth gates

None.

## Known Stubs

None.

## Threat Flags

None. The new surface is counters on an existing task-local scope and a fixed-text error; no endpoint, auth path or file access was added (T-66-66, T-66-67, T-66-68 and T-66-69 mitigated as planned).

## Notes for plan 66-20

- Flagged assumptions FA-D21-1 (a stream dropped on purpose before its terminal counts as cut) and FA-D21-2 (a spawned task that does not re-install `ATTEMPT_SPEND` leaves its guard inert; Phalanx all-mode and the Conclave spawn each Paladin, so their sends count on the attempt's own child, not on an engine scope above) still stand for 66-20's audit and docs.
- The MIGRATION 12.2 row for the new surface is 66-20's.

## Commits

- c511e83: fix(66-19): never re-send a Responses call an Aegis timeout cut in flight
- 7aca828: test(66-19): pin every arm and settle path of the send guard
- bb32af9: chore(66-19): record the send-in-flight surface in paladin-ports

## Self-Check: PASSED
