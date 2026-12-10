---
phase: 66-openai-responses-wire
plan: 02
subsystem: llm-adapter
tags: [openai, chat-completions, golden-test, refactor, resp-01, http-plumbing]

requires:
  - phase: 50-llm-provider-parity
    provides: the seeded OpenAI profile table (`seeded::OPENAI`), the sampling policy and the raw-body capture and bless-switch pattern the golden test follows
provides:
  - "`crates/paladin-llm/tests/golden/openai_chat_requests/`: 42 raw chat request bodies captured from the unmodified adapter, one per id and delivery"
  - "Test `openai::adapter::tests::golden::chat_request_bytes_match_the_pre_phase_66_golden_files`, bless switch `UPDATE_OPENAI_CHAT_GOLDEN=1`"
  - "`openai/http.rs` (crate-private): `INSUFFICIENT_QUOTA`, `signals_insufficient_quota`, `snapshot_rate_limit_hints`, `map_status_error`, `authed_post`, `run_with_retries`"
affects: [66-05 responses wire, 66-08, 66-16]

tech-stack:
  added: []
  patterns:
    - "Capture the byte-level pin in a commit that changes no production line, then refactor under it"
    - "Shared wire plumbing takes the credential and the retry predicate as parameters instead of reading adapter state"

key-files:
  created:
    - crates/paladin-llm/src/openai/http.rs
    - crates/paladin-llm/tests/golden/openai_chat_requests/ (42 files)
  modified:
    - crates/paladin-llm/src/openai/adapter.rs
    - crates/paladin-llm/src/openai/mod.rs

key-decisions:
  - "Golden files are compared as raw text (one trailing newline ignored), so key order and spacing are part of the pin"
  - "`OPENAI_PROVIDER` became `pub(super)` so `http.rs` can name the provider without taking it as a parameter; no public surface changed"
  - "`run_with_retries` takes `FnMut() -> Future` and a `Fn(&LlmError) -> bool` predicate; the chat predicate is exactly the old inline refusal of auth, rate-limit and usage-limit errors"
  - "`vision.rs`, `embedding.rs` and the `GET /models` call stay on their own request building"

patterns-established:
  - "Golden commit hash is recorded in the summary so later plans cite the pre-Phase-66 capture"

requirements-completed: []  # RESP-01 advanced (the byte pin and shared plumbing) but not complete: the wire selection and the Responses wire are later plans

coverage:
  - id: D1
    description: "A golden table pins the exact chat request bytes for every id in seeded::OPENAI plus one unprofiled id, on generate and generate_stream, plus a structured-output request for two ids, captured with no production line changed"
    requirement: RESP-01
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --lib openai::adapter::tests::golden (1 passed); ls golden dir | wc -l = 42; awk check on `git diff -U0 HEAD~1` for the capture commit exits 0"
        status: pass
    human_judgment: false
  - id: D2
    description: "The comparison is a byte comparison of the raw body text, so a reordered or reformatted serialization fails it"
    requirement: RESP-01
    verification:
      - kind: unit
        ref: "chat_request_bytes_match_the_pre_phase_66_golden_files compares `actual != golden` on the raw UTF-8 text the mock received"
        status: pass
    human_judgment: false
  - id: D3
    description: "After the extraction commit the golden table and every pre-existing adapter test pass with the test module unchanged"
    requirement: RESP-01
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --all-features --lib openai:: (129 passed, 0 failed); diff of the `#[cfg(test)]` tail of adapter.rs against HEAD~1 prints nothing"
        status: pass
    human_judgment: false
  - id: D4
    description: "openai/http.rs holds the quota detector, 429 header snapshot, status mapper taking the key, authenticated POST builder and retry runner taking a predicate; the chat path uses today's predicate and schedule"
    requirement: RESP-01
    verification:
      - kind: unit
        ref: "grep -c of the three pub(crate) signatures in http.rs prints 3; http::tests (3 tests) cover the refusing and admitting predicates under start_paused"
        status: pass
    human_judgment: false
  - id: D5
    description: "The chat vision path is not touched"
    requirement: RESP-01
    verification:
      - kind: other
        ref: "git diff HEAD~1 --stat -- crates/paladin-llm/src/openai/vision.rs crates/paladin-llm/tests/golden/ prints nothing"
        status: pass
    human_judgment: false

duration: 20min
completed: 2026-12-10
status: complete
---

# Phase 66 Plan 02: Pin the chat request bytes, then extract the shared OpenAI plumbing Summary

**42 golden chat request bodies (every seeded OpenAI id plus an unprofiled id, buffered and streamed, plus structured output for two ids) captured from the unmodified adapter, followed by a behaviour-neutral move of the HTTP and error plumbing into `openai/http.rs`.**

## Performance

- **Duration:** about 20 min (the start time was not captured at the top of the run; first read to final task commit)
- **Completed:** 2026-12-10T15:04Z
- **Tasks:** 2 of 2
- **Files modified:** 4 (1 source file created, 42 golden files created, 2 modified)

## Golden commit (cited by plans 66-05, 66-08 and 66-16)

**`db54525`** `test(66-02): pin every OpenAI chat request body before the Responses wire`. It changes test code only (the nested `mod golden` appended inside `mod tests`, at line 4246 onward of `adapter.rs`) and adds the 42 files. No production line moved.

## Accomplishments

- `golden` pins: `<id>.buffered.json` and `<id>.stream.json` for the 19 ids of `seeded::OPENAI` and `golden-unprofiled-model` (40 files), plus `<id>.format.buffered.json` for `gpt-5.4-nano` and `golden-unprofiled-model` (2 files). The files differ by model as the profiles dictate (for example `gpt-5.4-nano` carries no `stop`, `gpt-4o-mini` does; `o3` carries neither `temperature` nor `top_p`), so the table also records the per-model admission outcome.
- `openai/http.rs` holds the moved items and nothing else; `adapter.rs` lost 143 lines of plumbing and gained a one-line delegate (`map_error_with_hints`), a call to `run_with_retries` carrying the same predicate, and two calls to `authed_post`.
- Three unit tests on `run_with_retries` (refused failure returns after one attempt with no sleep; admitted failure runs `max_retries + 1` attempts and sleeps 1 s then 2 s plus jitter; success after a failure stops the loop), using `start_paused`.

## Task Commits

1. **Task 1 (tracer): capture the chat request bytes through the unmodified adapter** - `db54525` (test)
2. **Task 2: extract the shared HTTP and error plumbing into `openai/http.rs`** - `4399053` (refactor)

**Plan metadata:** committed separately with this summary (docs: complete plan).

## Moved items

| Item | From | To (all `pub(crate)`) |
|------|------|------|
| `INSUFFICIENT_QUOTA`, `signals_insufficient_quota` | `adapter.rs` | `http.rs` |
| `snapshot_rate_limit_hints` | `adapter.rs` | `http.rs` |
| body of `map_error_with_hints` | `adapter.rs` | `http::map_status_error(api_key, status, body, hints)` |
| three-header POST block (two copies) | `adapter.rs` | `http::authed_post(client, url, api_key, organization)` |
| inline retry loop of `make_request_with_retries` | `adapter.rs` | `http::run_with_retries(max_retries, attempt, may_retry)` |

## Deviations from Plan

### Interpretation notes (no code defect fixed under Rules 1-3)

**1. "A system prompt plus a user prompt" in shape A.** A request carries one `PromptItem`, and `convert_to_messages` turns one prompt type into one message (plus attachment messages), so a single request cannot hold both roles. Shape A is a user turn (query plus context). Shape B (the two `.format.buffered.json` files) is a system turn with instructions and a constraint list, so the system-role message bytes are on record too. File count and names are as the plan states (42).

**2. The `GET /models` header block was not routed through `authed_post`.** The plan says the header block "repeated at :1051-1059, :1094-1102 and :1343" calls `authed_post`. The third site is a `GET` with no `Content-Type`; a POST builder there would change that request. Only the two POST sites use `authed_post`; `get_available_models` is unchanged (it still calls `snapshot_rate_limit_hints` and `map_error_with_hints`).

**3. Tracer feedback gate run as the autonomous branch.** The orchestrator's instruction is to stop only at checkpoint tasks the plan itself declares, so the tracer's `<verify>` (golden test, 42-file count, `cargo fmt --all --check`) was re-run after the commit and passed before Task 2 began.

**4. First placement slip, corrected before the commit.** The golden module was first appended at the end of the file, which is `knob_tests`, not `mod tests`; the filtered run found 0 tests, the module was moved into `mod tests` and nothing was blessed from the wrong place. The committed state matches the plan (`openai::adapter::tests::golden`).

**5. RESP-01 left Pending.** This plan delivers the byte pin and the shared plumbing; the wire selection, the Responses-only id list and the Responses wire itself are later plans, so `requirements mark-complete RESP-01` was not run.

**Total deviations:** 0 auto-fixed (Rules 1-3), 5 interpretation notes above. **Impact on plan:** none.

## Issues Encountered

None beyond note 4.

## Authentication Gates

None. No live call was made; the golden test talks only to a local `mockito` server.

## Verification Run

- `UPDATE_OPENAI_CHAT_GOLDEN=1 cargo test -p paladin-llm --lib openai::adapter::tests::golden` on the unmodified tree (bless): 1 passed, 42 files written
- `cargo test -p paladin-llm --lib openai::adapter::tests::golden` (switch unset): `1 passed`
- `ls crates/paladin-llm/tests/golden/openai_chat_requests/ | wc -l`: 42
- Capture commit touches no production line: `git diff -U0 HEAD~1 -- crates/paladin-llm/src/openai/adapter.rs | awk ...` exits 0 at `db54525`; `git show --stat` lists only `adapter.rs` and golden files
- `cargo test -p paladin-llm --lib openai::`: `122 passed; 0 failed`
- `cargo test -p paladin-llm --all-features --lib openai::`: `129 passed; 0 failed` (golden test listed `ok`)
- `diff <(git show HEAD~1:...adapter.rs | sed -n '/^#\[cfg(test)\]$/,$p') <(sed -n ... adapter.rs)`: prints nothing (test module unchanged by the extraction)
- `git diff HEAD~1 --stat -- crates/paladin-llm/src/openai/vision.rs crates/paladin-llm/tests/golden/`: prints nothing
- `grep -c 'pub(crate) fn authed_post\|pub(crate) fn map_status_error\|pub(crate) async fn run_with_retries' .../http.rs`: 3
- `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings`: clean
- `cargo fmt --all --check`: clean
- `make api-surface`: API surface unchanged (4331 items)

## Known Stubs

None.

## Threat Flags

None. T-66-05 (byte pin before any edit) is mitigated by `db54525`; T-66-06 keeps `diagnostic_excerpt(body, api_key)` (redact, then bound) on the redirect arm, with the existing redaction tests untouched and green; T-66-07: the client construction and its `redirect::Policy::none()` were not touched, and `authed_post` only builds headers on the caller's client.

## Next Phase Readiness

Plan 66-05 can call `http::authed_post`, `http::map_status_error` and `http::run_with_retries` with its own predicate (D-03) and be checked against `db54525`'s files for any chat regression.

## Self-Check: PASSED

- FOUND: crates/paladin-llm/src/openai/http.rs
- FOUND: crates/paladin-llm/tests/golden/openai_chat_requests/ (42 files)
- FOUND commits: db54525, 4399053
