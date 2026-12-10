# 66-SEED-PROBE: operator live probe of the OpenAI Responses wire (Phase 66, RESP-09, ADR-0061)

Plan 66-01 created this file as a template, before any key was used. Plan 66-13 (the operator gate) fills
`## Planned runs`, `## Owner approvals` and `## Live run record` from the harness's `--responses --dry-run` output and the
owner's own words, and plan 66-14 (the tail) fills `## Provenance`, `## Scrub check`, `## Intake notes`,
`## Prices (owner-attested, D-08)` and `## Owner rulings`. Nothing in the filled sections may come from any source other
than the transcript, the harness's own dry-run output and the owner.

The raw transcript never enters the tree. It stays on the owner's machine (untracked, outside the repository working
tree), and only the scrubbed, curated copy that plan 66-14 produces is committed, below a `---` rule at the end of this
file, byte-identical to the raw file after the scrub. A value the probe did not observe is left unseeded or recorded as
"owner-accepted unverified", never filled from documentation or memory.

The harness is `crates/paladin-llm/examples/live_vendor_smoke.rs` in `--responses` mode. It speaks the raw wire (not the
adapter), sends `store: false` on every `/responses` request and never `previous_response_id`, `conversation`, `tools` or
`tool_choice` (`background` appears only on the optional P-19 call), prints numbers and verdicts only (never output text,
reasoning summary text or an `encrypted_content` value), and passes every non-2xx body through the redact-then-bound
excerpt. A live run refuses to send anything when its planned call count exceeds `--max-calls`.

## Provenance

Filled by plan 66-14. To record: who ran the probe and where (the owner, on the owner's own machine, where
`OPENAI_API_KEY` resolves; no assistant ran it and no key was used in the planning sandbox); the credential variable
names the transcript printed (names only, never values); each run's `date (UTC):` and `commit:` lines, read against the
rule in `## Planned runs`; exit statuses as the owner reported them; any retry and why; the location of the raw
transcript on the owner's machine; and what the transcript does not contain, so it is not seeded.

- Who ran it: _to be filled_
- Credential variable: _to be filled_
- Runs: _to be filled_
- Retry notes: _to be filled_
- The raw transcript: _to be filled_

## Planned runs

Filled by plan 66-13 from the harness's `--dry-run` output, before any key is read, with `env -u OPENAI_API_KEY` so that
no key is present and no network call is made. Nothing in this section is a measurement: every number is a planned call
count or a cap read from the harness.

To record: the HEAD hash (short and full) at the time of the dry-run and the rule that the transcript's `commit:` line is
read against ("`git diff --stat <planned hash> HEAD` lists `.planning/` paths only", not a string equal to the hash); the
key-free commands, each starting from the repository root with the example's full feature list
`openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible`:

```text
env -u OPENAI_API_KEY cargo run -p paladin-llm --example live_vendor_smoke \
  --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- \
  --responses --dry-run --models openai=<ids> [--control-model <id>] [--long-call-cap <n>] \
  [--optional P-14,P-17,P-19] [--max-calls <n>] [--timeout-seconds <s>]
```

and the candidates, the control model or `none`, the planned call count per item and in total, the per-call output caps
and the per-call client timeout.

- Date: _to be filled_
- Commit: _to be filled_
- Candidates: _to be filled_
- Control model: _to be filled_
- Planned calls per item and in total: _to be filled_
- Per-call output caps and timeout: _to be filled_

### Dry-run output

_To be pasted verbatim by plan 66-13._

## Owner approvals

Filled by plan 66-13 at its `checkpoint:decision`. No live run starts before every line below is filled by the owner's
own words. Record the owner's reply verbatim with its date, then the terms as adopted.

- Candidate list (the four pro ids of D-10; `gpt-5-pro` carries an announced vendor shutdown of 2026-12-11 in the vendor
  spec, so the owner decides whether it is still probed): _to be filled_
- Whether to add a cheap already-seeded control model for the endpoint-level items (P-16, and P-17 and P-19 when opted
  in): _to be filled_
- Call ceiling (`--max-calls`) and output-token ceiling: _to be filled_
- Currency ceiling, if any: _to be filled_
- The optional items P-14, P-17 and P-19, each in or out: _to be filled_
- The long call (P-13): its `--long-call-cap`, or out: _to be filled_
- Who runs it: _to be filled_

## Live run record

Filled by plan 66-13 after the owner ran the approved probe. This section records only that the run happened, where the
raw file is and whether it stayed inside the approved bounds. It holds no measured value and no curated evidence:
reading, scrubbing and seeding the transcript belong to plan 66-14. The raw transcript never enters the tree.

- Owner's report, verbatim, with its date: _to be filled_
- Raw transcript location (on the owner's machine, outside the repository): _to be filled_
- Exit statuses as reported: _to be filled_
- Runs, as printed on each run's `date (UTC):` and `commit:` lines: _to be filled_
- Spend against the approved ceiling: _to be filled_
- Checks after the run (`git status --short` shows no transcript file; a key-shape grep over the session copy;
  `./scripts/check-key-shapes.sh` exits 0): _to be filled_

## Probe items

The items P-01 to P-19 the harness implements, copied from the research table, with the decision or claim each row
informs. A row is a number or a verdict: never content. P-06, P-12 and P-18 send no call of their own and are read off
other rows.

| # | What is sent | What is recorded (numbers and verdicts only) | Informs |
|---|--------------|-----------------------------------------------|---------|
| P-01 | Buffered, `store: false`, no effort, output cap 512 | HTTP status, `status`, served `model`, output item types in order, elapsed ms, `usage` fields present or absent, `reasoning` item present, `encrypted_content` length, body bytes | R-07, R-14, baseline |
| P-02 | Buffered, tiny output cap (16 and 64) | `status`, `incomplete_details.reason`, visible text present, usage null or not | R-08, R-10 |
| P-03 | Streamed, effort `medium`, cap 1024 | event `type` sequence with counts, terminal type, `usage` non-null on the terminal, first-frame and first-delta latency, final bytes (any `[DONE]`), whether `event:` lines are present | R-09, R-10 |
| P-04 | Streamed and buffered at a cap small enough to force `response.incomplete` | usage on `response.incomplete` (null or populated), `output_tokens` against the cap, `total_tokens` equal to input plus output, `cache_write_tokens`, `reasoning_tokens` | RESP-04, R-12, S-04, S-09, cache-write placement |
| P-05 | Effort sweep `none`, `minimal`, `low`, `medium`, `high`, `xhigh`, `max` and one invalid value, cap 512 | accepted or 400 per value, vendor error `code` and `param` (redacted excerpt), reasoning tokens, elapsed ms | per-model effort rows (ADR-0062), S-01 |
| P-06 | Read off P-03, P-04 and P-13 (no call of its own) | distinct frame types (including any keepalive-like type), largest inter-frame gap in ms, largest `data:` line in bytes, the terminal event's own `data:` line in bytes, whether `obfuscation` appears, any `response.failed` or `error` seen | stream line cap (plan 66-10 FA-03), Pitfall 7, S-03 |
| P-07 | Cap boundaries 15 and 16, buffered | 400 against accepted, and the message | R-03 (16-token floor) |
| P-08 | `temperature` 0.00, 0.50, 1.00 and 1.01, and `top_p` 0.5, each alone at effort `medium` | accepted or 400, the message, `param` | S-07, Pitfall 9, sampling rows (`Range`, `Fixed`, `NotSent`) |
| P-09 | `reasoning.summary` `auto`, `concise`, `detailed` and one invalid value at effort `medium`, buffered and streamed | accepted or 400 per level per model, summary present (length only), `response.reasoning_summary_text.delta` seen, the error body shape when refused, time added | D-14 accepted set, D-15 mapping, S-02 |
| P-10 | `text.format` `json_object` and flat `json_schema` with `strict: true` | accepted or 400, whether the output parses as JSON (a boolean), the message | R-05 |
| P-11 | `input_image` data URL (a tiny PNG constant), `detail` `auto` and `low` | accepted or 400, input-token delta, the message | RESP-07, R-06 |
| P-12 | Read off every buffered and streamed row (no call of its own) | `phase` values present on message items | R-15, Pitfall 6 |
| P-13 | One long streamed call per model at `high`, output cap set by the owner (`--long-call-cap`) | total wall-clock ms, time to first byte and first delta, whether it passed 300 s, whether the harness's own total timeout held it | D-02 re-ruling, S-01, S-06, RESP-11 trigger |
| P-14 | (optional) One streamed call aborted client-side after `--abort-after-seconds` | client error kind (`is_timeout`); afterwards the owner reads the usage dashboard and attests whether the call was billed | D-04 "possibly billed" wording, S-05 |
| P-15 | Each candidate id on `/chat/completions` (expected 404, unbilled) | HTTP status and the vendor message (redacted, bounded) | D-11 mapping strings, R-16 |
| P-16 | A chat-capable control model on `/responses` | accepted | D-09 ("any model can move by override") |
| P-17 | (optional, control model, 2 calls) the same `Idempotency-Key` header twice | same or distinct response ids | R-01 (D-03 does not depend on it) |
| P-18 | Read off P-04 and P-13 (no call of its own) | `output_tokens` against `max_output_tokens`, reasoning share | S-09, Phase 67 hint |
| P-19 | (optional, control model, 1 call) `background: true` with `store: false` | accepted or 400 | informs deferred RESP-11 only |

Anything the probe cannot provoke (a real `response.failed`, an organisation-verification refusal on a verified
organisation) is recorded as "owner-accepted unverified" and is never filled from documentation.

## Reading rules

Stated before any data exists, so a ruling is read from rows and not from the reader's expectation. Each rule names the
rows it reads and what it yields; a row that does not settle a rule leaves that rule unruled.

- **D-02, the per-request timeout.** Read P-13's total wall-clock ms for each candidate. The owner rules a value at or
  above the longest observed call with a stated margin; the 900 s and 1800 s placeholders are unmeasured and are replaced
  by the ruled value. A P-13 row held by the harness's own total timeout is not a measurement of the call's length and
  proves only that the call outlived that timeout.
- **D-14, the accepted summary levels.** Read P-09. A level is accepted when it answered HTTP 200 on every candidate that
  also answered P-01; any level that was refused on a candidate that answered P-01 is refused at config load. A candidate
  that did not answer P-01 contributes nothing.
- **D-11, the typed "needs the Responses wire" error.** Re-read the two body phrases from P-15: "not a chat model" and
  "only supported in v1/responses" (measured on 2026-10-20). A phrase that no longer appears is not mapped; a new phrase
  is proposed to the owner and not mapped unruled.
- **D-15, the refusal body shape.** Read a refused P-09 row's excerpt (HTTP status, error `code`, `param`). When nothing
  was refused, the mapping is "owner-accepted unverified" and is not filled from documentation.
- **RESP-04, usage on `incomplete`.** Read P-04 (and P-02): `usage` populated on `response.incomplete` means the
  settlement can bill from it; `null` means the settlement bills from the cap or marks the call unbilled, as the owner
  rules.
- **Cache-write placement.** Read P-04: a non-zero `cache_write_tokens` with `total_tokens` equal to input plus output
  reads as inside `input_tokens`; a total equal to input plus cache write plus output reads as beside it; zero or absent
  `cache_write_tokens` leaves it unmeasured, so the pre-probe assumption (inside `input_tokens`, flagged by the usage
  reconciliation) stands.
- **The stream line cap.** Read P-06's largest `data:` line and the terminal event's own `data:` line (both in bytes,
  across P-03, P-04 and P-13). The owner rules a cap above the largest observed with a stated margin; the larger of the
  two is the line the Responses stream reader must hold.
- **Sampling support for seeded rows.** Read P-08 per candidate: every value accepted reads as `Range`, only the
  documented-fixed value accepted reads as `Fixed`, every value refused reads as `NotSent`. Whether an unprofiled
  Responses-wire id gets a `NotSent` mask for `temperature` and `top_p` follows P-08's refusals across the candidates (the
  owner rules it).
- **The returned text filter.** Read P-12's `phase` values. Returning only `final_answer` text applies only if the owner
  rules a filter from the values seen; with no ruling, no filter applies.
- **The 16-token floor.** Read P-07: 15 refused and 16 accepted confirms the floor; any other result is reported and the
  floor is ruled by the owner.
- **Per-model effort levels.** Read P-05: the accepted levels per candidate are seeded as that model's effort rows; a
  refused level is not seeded.
- **The candidate list (D-10).** Stays the four measured ids unless P-15 shows a listed id answering on the chat endpoint
  (HTTP 2xx), in which case the owner rules whether it stays on the Responses-only list.
- **Output cap against reasoning (P-18).** Read from P-04 and P-13: `output_tokens` over `max_output_tokens` is recorded
  as an observation for Phase 67 and rules nothing here.

## Scrub check

Filled by plan 66-14. Before the transcript is committed, a session copy of it (outside the repository) is scanned for
everything the Rust `redact_secret_patterns` function recognises, plus the key shapes `scripts/check-key-shapes.sh`
knows, authorization-style header lines that carry a value, and the literal value of every credential-named variable in
the environment (compared programmatically, never printed). The scanner is first shown to fire on a planted sample. To
record: the result per class, the verbatim check (the committed transcript is byte-identical to the session copy after
the scrub) and `./scripts/check-key-shapes.sh` exiting 0 on the committed file.

- Result: _to be filled_
- Verbatim check: _to be filled_
- `./scripts/check-key-shapes.sh`: _to be filled_

## Intake notes

Filled by plan 66-14 from the transcript below the `---` rule. Everything seeded in the OpenAI registry rows is read from
here and nowhere else. Row numbers are the transcript tables' own columns.

### Candidates and baseline (P-01, P-02)

_To be filled._

### Streaming, usage and the line cap (P-03, P-04, P-06, P-13, P-18)

_To be filled._

### Effort, sampling and caps (P-05, P-07, P-08)

_To be filled._

### Summary levels, JSON modes and vision (P-09, P-10, P-11, P-12)

_To be filled._

### Chat endpoint, control model and optional items (P-14, P-15, P-16, P-17, P-19)

_To be filled._

### Observations the transcript supports but no reading rule covers

Put to the owner under `## Owner rulings`. _To be filled._

## Prices (owner-attested, D-08)

Prices come only from the owner, with a source and a date, entered at the post-probe checkpoint. No agent fetches,
recalls or estimates a price, and the probe does not measure one. Each price is written as a dated copy-paste row
(D-07): the model id, the input, cached-input and output rates with their unit, the service tier the rate applies to
(the owner prices the default tier only), the source the owner read it from and the date it was read. A model with no
owner-attested row stays unpriced and the admission refusal for an unpriced model applies to it.

| Model id | Input | Cached input | Output | Unit | Tier | Source (owner) | Date read |
|----------|-------|--------------|--------|------|------|----------------|-----------|
| _to be filled by the owner_ | | | | | | | |

## Owner rulings

Filled by plan 66-14's owner checkpoint, from the rules in `## Reading rules`. Record the owner's reply verbatim with its
date and the resolved terms, one numbered ruling per rule, then which later plan applies each. Nothing is applied in the
plan that records it.

_To be filled._
