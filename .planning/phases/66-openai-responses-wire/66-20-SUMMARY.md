---
phase: 66-openai-responses-wire
plan: 20
subsystem: openai-responses-wire
tags: [openai, responses-wire, no-re-send, aegis, engine, wall-clock, d-21, resp-05, resp-10, gap-closure, docs]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-19: SendInFlight, mark_send_in_flight, SpendScope::sends_cut_in_flight, SpendScope::child_with_own_sends, cut_in_flight_failure; the legacy Aegis reader"
  - phase: 66-openai-responses-wire
    provides: "plan 66-18: the wire and timeout rule the docs describe"
provides:
  - "Engine reader: NodeFailure::Timeout(TimeoutKind, Resend); a Run or Idle cut that leaves a marked send in flight is Permanent with the same Timeout(kind) source; an EngineRun cut is never read"
  - "Wall-clock reader: execute_bounded and execute_with_vision run under their own child_with_own_sends scope and return cut_in_flight_failure (LlmFailure, Permanent) when the max_loops * 60 s bound cuts a marked send"
  - "switching-providers.md lists every bound on a pro call, the sizing advice and the full not-re-sent guarantee; MIGRATION item 22, M-B-68, M-B-73 and a 12.2 spend_scope row say the same; four CHANGELOG entries"
affects: [66-verification gaps[1] / review CR-01]

tech-stack:
  added: []
  patterns:
    - "Every timer that can cancel a Responses call reads its own child_with_own_sends scope; no before/after comparison on a shared scope"
    - "Crate-private two-valued Resend carried on the failure so the compiler points at every Timeout site"

key-files:
  created:
    - crates/paladin-battalion/src/engine/no_resend_tests.rs
  modified:
    - crates/paladin-battalion/src/engine/superstep.rs
    - crates/paladin-battalion/src/engine/mod.rs
    - src/application/services/paladin/paladin_execution_service.rs
    - crates/paladin-core/src/platform/container/aegis.rs
    - crates/paladin-core/src/platform/container/paladin_error.rs
    - docs/src/user-guides/switching-providers.md
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-battalion/CHANGELOG.md
    - crates/paladin-core/CHANGELOG.md
    - crates/paladin-llm/CHANGELOG.md

key-decisions:
  - "The engine reads the per-attempt scope race_attempt already installs (counts include child scopes), so an aegis_attempt or wall-clock child inside the node never hides a cut send"
  - "An EngineRun budget cut stays Resend::Allowed: it ends the run and is never retried, so its path is unchanged"
  - "The wall clock reports a cut marked send as PaladinError::LlmFailure (Permanent) rather than Timeout, the one shape every retry layer already refuses; an unmarked cut keeps Timeout (Transient) / ExecutionError for vision"
  - "TimeoutPolicy and PaladinError::transience keep their Transient classification; the exception is added in words only"

patterns-established:
  - "A scope per bounded call: ATTEMPT_SPEND.try_with(child_with_own_sends).unwrap_or_default(), held outside the timeout, read in the elapsed arm"

requirements-completed: [RESP-05, RESP-10]

duration: two runs (Task 1 in the prior run; Tasks 2 and 3 in this one, about 35 minutes)
completed: 2026-12-11
---

# Phase 66 Plan 20: Engine and wall-clock no-re-send, and the docs that say what bounds a pro call Summary

**A pro call cut by a superstep-engine Aegis bound or by the `max_loops * 60 s` Paladin wall clock now reaches OpenAI once and fails `Permanent`; the docs and MIGRATION list every bound on a pro call and say a cut call may have been billed with no usage reported (D-21).**

## Performance

- **Tasks:** 3 of 3 (Task 1 tracer 869a587, Task 2 d115c8c, Task 3 2b0b142)
- **Files created:** 1; **modified:** 11

## Accomplishments

- Engine: `NodeFailure::Timeout(TimeoutKind, Resend)` with a crate-private `Resend { Allowed, Refused }`. `race_attempt` reads `sends_cut_in_flight()` on its fresh per-attempt scope in the `Run` and `Idle` expiry arms; `Refused` makes `node_error` return `Permanent` with the same `NodeErrorSource::Timeout(kind)`.
- Wall clock: `execute_bounded` and `execute_with_vision` build the call's own child scope (fresh when none is visible), run the call inside it and read it when the bound fires. A count above 0 returns `cut_in_flight_failure(timeout_duration)` after an `error!` log carrying execution id and elapsed only; otherwise `PaladinError::Timeout` (vision: today's `ExecutionError`).
- Core rustdoc: `TimeoutPolicy` and `PaladinError::transience` state the exception in words.
- Docs: `switching-providers.md` timeout rule lists the adapter timeout, the `max_loops * 60 s` wall clock, Aegis timeouts on a Battalion (Commander default 300 s per attempt) or graph node (`idle_timeout` is a wall clock on a buffered call) and the engine run budget, and says probe calls took up to 30.3 s while minutes-long pro calls were not measured. The interrupted-call bullet replaces "the Aegis retry policy leaves the call alone" with the full rule and "may have been billed with no usage reported".

## Tests

- `engine::no_resend_tests` (5, all `ok`): real `OpenAIAdapter` `gpt-5.5-pro` through a thin `PaladinPort` under a 1 s Run bound with `max_attempts: 3` and a 3 s server: 1 arrival, `Timeout(Run)`, `Permanent`; `gpt-4o` control: 3 arrivals, `Transient`; idle bound cutting a send marked on a child scope: `Permanent`, 1 call; idle unmarked control: 3 calls, `Transient`; `EngineRun` budget with a marked send: 1 call, unchanged. RED before the reader (3 arrivals vs 1). `engine::` 606 passed.
- `paladin_execution_service::no_resend_tests` (5 plus 2 under feature `vision`, all `ok`, paused clock): marked cut is `LlmFailure` `Permanent`; unmarked cut is `Timeout` `Transient`; the enclosing scope still receives the recorded spend and sees the cut (`calls() == 1`, `sends_cut_in_flight() == 1`); a joined peer whose send settles at 30 s does not hide the second call's cut at 60 s; a cut peer does not make an unsent call `Permanent`; vision marked cut is `Permanent` `LlmFailure`, vision unmarked keeps its `ExecutionError` text. The two marked tests and the peer test were RED first (`Timeout(0)`).
- `cargo test -p paladin-ai --lib application::services` 983 passed; `paladin_execution_service` 116 (128 with `vision`); `paladin-ai-core --doc aegis` 6 passed.

## Gate results

- `cargo clippy -p paladin-battalion --all-targets -- -D warnings`, `-p paladin-ai --all-targets` with and without `--features vision`: clean. `cargo fmt --all --check`: clean.
- `./scripts/check-migration-allowlist.sh`: set-equal. `make check-changelogs`: 11 crates covered. `make check-doc-config`: 162 blocks, 0 failed. `registry::switching_page_tests` 15 and `registry::reasoning_page_tests` 15 passed.
- `make api-surface`: unchanged (4331 items); only doc comments and crate-private items changed in code.
- MIGRATION rows: 12.1 **M-B-73** (new), **M-B-68** amended, item **22** rewritten, 12.2 row `` | `paladin-ports` | `spend_scope` `` (five items, additive, `N`, no allowlist entry; 66-19 semver: 220 checks, 0 failures).

## Timer-site audit

Sites in `crates/paladin-battalion/src` and `src` (non-test) that cancel on a timer and could wrap a `PaladinPort` or `LlmPort` call.

| Site | What it cancels | Leads to a re-send? | Handling |
|------|-----------------|---------------------|----------|
| `aegis_attempt::attempt_once` (`aegis_attempt.rs` :217) | Legacy Battalion pattern attempt (Formation, Phalanx, Campaign, Conclave experts and aggregator) | Yes, under `RetryPolicy` | Reader from plan 66-19 (`Permanent` when a send was cut); tests in 66-19 |
| `race_attempt` Run/Idle arms (`engine/superstep.rs` :680-720) | Superstep-engine node attempt | Yes, under the node's `RetryPolicy` | Reader added here (Task 1) |
| `race_attempt` `EngineRun` arm (same function) | Whole run budget | No: ends the run, never retried | Unchanged, pinned by test |
| `idle_or_pending` heartbeat watcher (`superstep.rs` :628) | Feeds the Idle arm above | Same as the Run/Idle row | Covered by the Idle arm reader and test |
| `execute_bounded` (`paladin_execution_service.rs` :1553) | `max_loops * 60 s` wall clock | Yes, by any caller whose retry predicate admits `Timeout` | Reader added here (Task 2) |
| `execute_with_vision` (`paladin_execution_service.rs` :1665) | Vision wall clock | Yes (`ExecutionError` is `Unknown`, retried by `TransientAndUnknown`) | Reader added here (Task 2) |
| `council_service.rs` :216 | Council speaker, 300 s | No: logs and `continue`s to the next speaker; no retry of the cut call | None needed (a re-selected speaker is a new turn with new context, not a retry) |
| `maneuver/service.rs` :57 | Whole Maneuver (optional `config.timeout`) | No: returns `ManeuverError::TimeoutError`; the service has no retry loop | None needed |
| `retrieve_context_with_timeout` (`paladin_execution_service.rs` :2559) | RAG retrieval, 5 s | No: not a model call | Out of scope |
| `engine/superstep.rs` :3637 and `engine/shutdown.rs` :195 `sleep_until(grace deadline)` | Shutdown grace abort of node tasks | Not a retry, but the aborted node is re-listed for resume and re-run on resume | Outside D-21's timeout scope; same class as FA-D21-3 below, recorded, not changed |
| `arsenal/resource_controls.rs` :110, `arsenal/mcp_protocol.rs` :311 | Tool call and MCP handshake | No: not model calls | Out of scope |
| `run/webhook/client.rs` :85 | Webhook HTTP client timeout | No: not a model call | Out of scope |

FA-D21-3 stands: a durable run re-dispatched after its worker dies (crash recovery) or resumed after a shutdown grace abort can re-send a pro call that was in flight. That is not a timeout retry; it is recorded here and not changed.

## D-21 closure: which test proves each bound

| Bound | Proving test |
|-------|--------------|
| Aegis on legacy Battalion patterns (Formation, Phalanx, Campaign) | plan 66-19: `src/application/services/paladin/no_resend_tests.rs` (real adapter, 1 request vs 3 for chat), `aegis_attempt` marked/unmarked and peer tests |
| Conclave | plan 66-19: `conclave_expert_cut_with_a_send_in_flight_is_not_retried` |
| Aegis `run_timeout` on a superstep-engine node | plan 66-20: `engine::no_resend_tests::an_engine_node_slower_than_its_aegis_bound_sends_a_responses_call_once` (and its `gpt-4o` control) |
| Aegis `idle_timeout` on an engine node, and a send counted on a child scope | plan 66-20: `an_idle_bound_that_cuts_a_marked_send_is_permanent` |
| Paladin wall clock `max_loops * 60 s` | plan 66-20: `paladin_execution_service::no_resend_tests::a_wall_clock_that_cuts_a_marked_send_is_a_permanent_llm_failure` and the peer-settles test |
| Vision wall clock | plan 66-20: `no_resend_tests::vision::a_vision_bound_that_cuts_a_marked_send_is_a_permanent_llm_failure` |
| Adapter's own per-request timeout | plan 66-17/66-18: `PostSendFailure` is never retried by the adapter loop |

## Deviations from Plan

None - plan executed exactly as written. One test detail: the control tests assert `PaladinError::Timeout(_)` rather than `Timeout(60)`, because the wall clock's payload is measured with `std::time::Instant` and reads 0 under a paused tokio clock; that is existing behaviour and unchanged.

## Auth gates

None.

## Known Stubs

None.

## Threat Flags

None. The change adds counters reads on an existing task-local scope, a fixed-text error and documentation; no endpoint, auth path or file access (T-66-70 to T-66-73 mitigated as planned).

## Commits

- 869a587: fix(66-20): the engine never retries an attempt that cut a Responses send in flight
- d115c8c: fix(66-20): the Paladin wall clock never invites a re-send of a cut Responses call
- 2b0b142: docs(66-20): say what bounds a pro call and that a cut call is never re-sent

## Self-Check: PASSED
