---
phase: 66-openai-responses-wire
plan: 03
subsystem: llm-ports
tags: [llm-error, post-send-failure, retry, fallback, billing, resp-04, resp-05]

requires:
  - phase: 50-llm-provider-parity
    provides: "`LlmError::billed_usage` / `with_billed_usage` carriage and the `Transience` taxonomy the retry and hop layers decide on"
provides:
  - "`LlmError::PostSendFailure { provider, model, detail, billed }` (`#[non_exhaustive]`), built with `LlmError::post_send_failure(provider, model, detail)`, `Transience::Permanent`, carries an optional bill"
  - "Tests at each consumer: port, fallback chain, Aegis retry middleware, battalion labels, facade label"
  - "Fixed label `post-send failure` in `llm_error_class` and `llm_error_label`; `typed_origin` names the provider"
affects: [66-05 responses wire, 66-08, 66-12 MIGRATION 12.2 row]

tech-stack:
  added: []
  patterns:
    - "Exclude a failure from every re-send path by classifying it `Permanent`, not by editing the retry and hop layers"

key-files:
  created: []
  modified:
    - crates/paladin-ports/src/output/llm_port.rs
    - crates/paladin-ports/CHANGELOG.md
    - crates/paladin-llm/src/fallback.rs
    - src/application/services/paladin/middleware/resilience.rs
    - crates/paladin-battalion/src/llm_decision.rs
    - crates/paladin-battalion/src/llm_failure.rs
    - src/application/services/paladin/paladin_builder.rs

key-decisions:
  - "The variant is `Permanent`: `FallbackLlmAdapter::after_failure` and `RetryPredicate::admits` both key on `Transience`, so no change to `aegis.rs` or the production half of `fallback.rs` was needed"
  - "`billed: None` is documented as the unreconciled-usage flag; no zero bill is fabricated"
  - "The `UnsupportedParameter` rustdoc was widened so it no longer claims every instance is refused before any HTTP call (plan 66-08 maps a vendor 404 to it after HTTP)"

patterns-established:
  - "Retry-exclusion tests use the widest predicate (`TransientAndUnknown`) so a wrong classification cannot hide behind a narrow one"

requirements-completed: []  # RESP-04 and RESP-05 advanced (the error type that settles once and is never re-sent) but not complete: the Responses wire, the pro timeout and the settlement on completed/incomplete/failed are later plans

coverage:
  - id: D1
    description: "`PostSendFailure` exists, is built by `post_send_failure`, renders that the call failed after the request was sent, was not re-sent and may have been billed, and is `Permanent`"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ports --lib llm_port: post_send_failure_is_permanent_and_carries_its_bill ok; cargo test -p paladin-ports --doc: 233 passed (variant and constructor examples included)"
        status: pass
    human_judgment: false
  - id: D2
    description: "`billed_usage` returns the bill a `PostSendFailure` carries, `with_billed_usage` attaches one keeping the other fields, and one without a bill returns `None`"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "post_send_failure_is_permanent_and_carries_its_bill (None before, Some after, provider/model/detail kept, read through AllProvidersFailed)"
        status: pass
    human_judgment: false
  - id: D3
    description: "`FallbackLlmAdapter` returns a primary's `PostSendFailure` without calling the backup and the returned error keeps its bill"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --lib fallback::: a_post_send_failure_is_returned_without_a_hop_and_keeps_its_bill ok (backup call_count 0, no hop event); 64 passed"
        status: pass
    human_judgment: false
  - id: D4
    description: "Through `PaladinExecutionService` with the Aegis retry middleware a `PostSendFailure` reaches the LLM once, and `RetryPredicate::TransientAndUnknown` does not admit it"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --lib middleware::resilience: a_post_send_failure_reaches_the_llm_once_through_the_retry_middleware ok (call_count 1 under max_attempts 5, TransientAndUnknown); predicate asserted in the port test"
        status: pass
    human_judgment: false
  - id: D5
    description: "The battalion failure label for the variant is `post-send failure`, its typed origin carries the provider, and the facade builder label is the same"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "llm_error_class_labels_a_post_send_failure, post_send_failure_carries_its_provider, llm_error_label_names_a_post_send_failure_without_its_detail all ok"
        status: pass
    human_judgment: false
  - id: D6
    description: "`make api-surface` and `check-semver.sh --package paladin-ports` exit 0 and the CHANGELOG records the variant under `[Unreleased]`"
    requirement: RESP-05
    verification:
      - kind: other
        ref: "make api-surface: 'API surface unchanged' (4331 items), exit 0; ./scripts/check-semver.sh --package paladin-ports: 220 checks, 220 pass, 0 failure(s), exit 0; grep -c PostSendFailure crates/paladin-ports/CHANGELOG.md = 1 or more"
        status: pass
    human_judgment: false

duration: 30min
completed: 2026-12-10
status: complete
---

# Phase 66 Plan 03: PostSendFailure, a permanent possibly-billed failure Summary

**A new `#[non_exhaustive]` `LlmError::PostSendFailure` that is `Permanent` and can carry a bill, so neither the Aegis retry policy nor the fallback chain re-sends a call that may already have been invoiced, with no change to either consumer's production code.**

## Performance

- **Duration:** about 30 min (start time not captured at the top of the run; first read to final code commit, most of it cargo builds)
- **Completed:** 2026-12-10
- **Tasks:** 2 of 2 (the tracer and the label/CHANGELOG task, committed together as the plan directs)
- **Files modified:** 7

## Accomplishments

- `PostSendFailure { provider, model, detail, billed }` with a per-field rustdoc, a `**Recovery**` paragraph, a sentence that `billed: None` is the unreconciled-usage flag, the contract that `detail` is already redacted and bounded text, and a compiling `# Examples` block. `post_send_failure(..)` constructor with its own example; arms in `transience()` (`Permanent`), `with_billed_usage` (fields kept, bill boxed) and the `billed_usage` or-pattern.
- Three consumer tests prove the exclusion from every re-send path: the port test (transience, bill carriage, `TransientAndUnknown` and `TransientOnly` do not admit it, bill read through `AllProvidersFailed`), the fallback test (backup `call_count()` 0, no hop event, bill intact) and the middleware test (one call on the mock with `max_attempts: 5` and `TransientAndUnknown`).
- Label and origin arms in `paladin-battalion` (`llm_error_class`, `typed_origin`) and the facade builder (`llm_error_label`); the labels render the fixed string `post-send failure`, never `detail`.
- `crates/paladin-ports/CHANGELOG.md` `[Unreleased]` `### Added` entry.

## Task Commits

1. **Task 1 (tracer) and Task 2: variant, consumers' tests, label arms, CHANGELOG** - `667a2c6` (feat), one commit by the plan's own instruction ("commit Task 1 and Task 2 together")

**Plan metadata:** committed separately with this summary (docs: complete plan).

## Gate results

`make api-surface`, verbatim:

```
Checking public API surface (toolchain: nightly-2026-09-20)...
Checking API surface for changes...
Extracting public API surface using cargo-public-api (toolchain: nightly-2026-09-20)...
API surface extracted to /tmp/tmp.lhYFMCgXHN (4331 items)
API surface unchanged
```

Exit 0. No baseline refresh (`make api-surface-update`) was needed or run: the facade baseline lists `LlmError` as a single re-export line, as the plan predicted. Plan 66-12 writes the MIGRATION 12.2 row from this result.

`./scripts/check-semver.sh --package paladin-ports`: `220 checks: 220 pass, 34 skip`, `1 package(s) checked against 0.11.1 at --release-type patch; 0 failure(s)`, exit 0.

## Deviations from Plan

### Interpretation notes (no Rule 1-3 fix was needed)

**1. Tracer feedback gate run as the autonomous branch.** Per the orchestrator's instruction, the tracer's `<verify>` (port lib tests, `paladin-ports` doc tests, `paladin-llm` fallback tests, `paladin-ai` resilience tests) was re-run after the code was in place and passed before Task 2 began. No intermediate commit exists, because the plan says Task 2's label arms are needed for a warnings-clean workspace and instructs a single commit.

**2. Task 2 red phase not run separately.** The three label tests were written before the arms, but the arms were added in the same edit pass before the first run, so no failing run of those three tests was observed (without the arms they would have fallen to `unknown error` and `(None, None)`). The Task 1 tests, which carry the behavioural claims, were written first and compiled against the variant in the same pass; their meaning is protected by using the widest retry predicate.

**3. Fallback test imports.** The fallback test module did not import `TokenUsage`, so the test names it by full path (`paladin_ports::output::llm_port::TokenUsage`) rather than editing the module's imports.

**4. RESP-04 and RESP-05 left Pending.** This plan delivers the error type that is settled once and never re-sent; the Responses wire, the settlement on `completed`/`incomplete`/`failed`, the pro-tier timeout and the no-retry-after-timeout wiring are later plans, so `requirements mark-complete` was not run.

**Total deviations:** 0 auto-fixed (Rules 1-3), 4 interpretation notes above. **Impact on plan:** none.

## Issues Encountered

None. `cargo fmt --all` reflowed two of the new test bodies; the final tree passes `cargo fmt --all --check`.

## Authentication Gates

None. No live vendor call was made.

## Verification Run

- `cargo test -p paladin-ports --lib llm_port`: 57 passed, 0 failed (`post_send_failure_is_permanent_and_carries_its_bill` ok)
- `cargo test -p paladin-ports --doc`: 233 passed, 0 failed, 94 ignored
- `cargo test -p paladin-llm --lib fallback::`: 64 passed (`a_post_send_failure_is_returned_without_a_hop_and_keeps_its_bill` ok)
- `cargo test -p paladin-ai --lib middleware::resilience`: 16 passed (`a_post_send_failure_reaches_the_llm_once_through_the_retry_middleware` ok)
- `cargo test -p paladin-battalion --lib llm_`: 34 passed; `cargo test -p paladin-ai --lib paladin_builder`: 60 passed
- `cargo test -p paladin-ports -p paladin-llm -p paladin-battalion --lib` after fmt: 302, 565 and 898 passed, 0 failed
- Production half of `fallback.rs` unchanged: the plan's `diff <(git show HEAD:... | awk ...) <(awk ...)` printed nothing; `git diff --stat HEAD -- crates/paladin-core/` printed nothing; `aegis.rs` untouched
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0
- `cargo fmt --all --check`: exit 0
- `make api-surface`: exit 0, unchanged; `./scripts/check-semver.sh --package paladin-ports`: exit 0

## Known Stubs

None.

## Threat Flags

None new. T-66-08 (denial of wallet) is mitigated by the `Permanent` classification with tests at the fallback chain and the retry middleware; T-66-09 by the bill carriage and the `None` flag documentation; T-66-10 by the `detail` rustdoc contract and fixed-string labels that never render it.

## Next Phase Readiness

Plan 66-05 and later can build `LlmError::post_send_failure(..)` where a Responses call fails after the request left the process, attach any reported usage with `with_billed_usage`, and rely on every retry, hop and label layer already handling it.

## Self-Check: PASSED

- FOUND: crates/paladin-ports/src/output/llm_port.rs (contains `PostSendFailure`)
- FOUND: crates/paladin-ports/CHANGELOG.md entry
- FOUND commit: 667a2c6
