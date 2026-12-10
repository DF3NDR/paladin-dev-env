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

These are the two plans plan 66-13 proposes to the owner. The owner may change the candidate list, the control model,
the optional items and the ceiling at the `## Owner approvals` checkpoint; if the plan changes, the dry run is re-run and
this section is updated with the new counts before any live run.

- Date: 2026-12-10 (the dry runs were made on this date; the vendor spec's announced `gpt-5-pro` shutdown date is
  2026-12-11, the day after)
- Commit: `a7376e5` (full hash `a7376e55911ef71a56e2e8fff4e5f68573b36521`), branch `claude/inspiring-rubin-pf3kvg`, the
  finished tree of plans 66-01 to 66-12. Rule the transcript's `commit:` line is read against: the line must name a commit
  for which `git diff --stat a7376e5 <that commit>` lists `.planning/` paths only (this plan's own documentation commits
  follow `a7376e5`), not a string equal to the hash.
- Candidates (proposed; owner decides): `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`, `gpt-5-pro`
- Control model: plan (a) none; plan (b) `gpt-5.4-nano` (a measurement aid for P-16, P-17 and P-19 only, never a seeding
  candidate)
- Per-call client timeout: 1800 s (the D-02 placeholder; `--timeout-seconds` overrides it)
- Planned calls per item and in total:

| item | plan (a): 4 candidates, `--long-call-cap 8192`, no control, no optional | plan (b): plan (a) plus control `gpt-5.4-nano` and `--optional P-14,P-17,P-19` |
|------|-----|-----|
| P-01 | 4 | 4 |
| P-02 | 8 | 8 |
| P-03 | 4 | 4 |
| P-04 | 8 | 8 |
| P-05 | 32 | 32 |
| P-07 | 8 | 8 |
| P-08 | 20 | 20 |
| P-09 | 32 | 32 |
| P-10 | 8 | 8 |
| P-11 | 8 | 8 |
| P-13 | 4 | 4 |
| P-14 | 0 (not selected) | 4 |
| P-15 | 4 | 4 |
| P-16 | 0 (no control model) | 1 |
| P-17 | 0 (not selected) | 2 |
| P-19 | 0 (not selected) | 1 |
| **total** | **140** | **148** |

  P-06, P-12 and P-18 send no call of their own (read off other rows). Other counts from the same harness at this commit:
  35 calls per candidate in plan (a) (105 for three candidates, so dropping one candidate saves 35); 136 for the four
  candidates without `--long-call-cap` (P-13 left out); plan (b) adds 36 per candidate (P-13 and P-14 included) plus the 4
  control-model calls.
- Call ceiling check by the harness (`--dry-run` with `--max-calls`, no key, nothing sent): plan (a) with
  `--max-calls 139` WOULD REFUSE (the plan has 140 calls but `--max-calls` is 139); plan (a) with `--max-calls 140` is
  within it and would run; plan (b) with `--max-calls 147` WOULD REFUSE (148 against 147); plan (b) with
  `--max-calls 148` is within it and would run. The ceiling must be at least the chosen plan's total.
- Per-call output caps, by item (the `max_output_tokens` each call sends, read from the dry-run table; a cap bounds output
  including reasoning tokens): P-01 512; P-02 16 and 64; P-03 1024; P-04 16 (buffered and streamed); P-05 512; P-07 15
  and 16; P-08 512; P-09 1024; P-10 512; P-11 512; P-13 the `--long-call-cap` (8192 proposed); P-14 2048; P-15 16 (chat
  endpoint, a 404 is expected and unbilled); P-16, P-17, P-19 256 (control model).
- Upper bound of output tokens implied by those caps (arithmetic over the caps above, not a measurement and not a price):
  26,783 per candidate in plan (a), so 107,132 for four candidates; plan (b) 28,831 per candidate (adds P-14's 2048), so
  115,324 for four candidates plus 1,024 for the four control-model calls, 116,348 in all. Input tokens are not bounded
  by a cap and are small (the prompt is one short sentence; P-11 adds a 1x1 image).
- Key-free live commands, each starting from the repository root. `<ceiling>` is the value the owner fills at the
  checkpoint (at least the plan's total above); the raw transcript is redirected to a file outside the repository working
  tree, and the key is set only in the shell that runs it:

```text
# plan (a)
cargo run -p paladin-llm --example live_vendor_smoke \
  --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- \
  --responses --models openai=gpt-5.5-pro,gpt-5.4-pro,gpt-5.2-pro,gpt-5-pro \
  --long-call-cap 8192 --max-calls <ceiling> > <raw-transcript-path-outside-the-repo>

# plan (b)
cargo run -p paladin-llm --example live_vendor_smoke \
  --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- \
  --responses --models openai=gpt-5.5-pro,gpt-5.4-pro,gpt-5.2-pro,gpt-5-pro \
  --long-call-cap 8192 --control-model gpt-5.4-nano --optional P-14,P-17,P-19 \
  --max-calls <ceiling> > <raw-transcript-path-outside-the-repo>
```

  The dry-run commands that produced the output below are the same two commands with `--dry-run` in place of
  `--max-calls <ceiling> > ...` and `env -u OPENAI_API_KEY` in front.

### Dry-run output

Plan (a), verbatim (`env -u OPENAI_API_KEY cargo run -q -p paladin-llm --example live_vendor_smoke --features
openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- --responses --dry-run --models
openai=gpt-5.5-pro,gpt-5.4-pro,gpt-5.2-pro,gpt-5-pro --long-call-cap 8192`, exit 0):

````text
# Live vendor Responses-wire probe plan (--responses --dry-run)

- no network access was made and no credential was read
- candidates (the ids named with `--models openai=`): `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`, `gpt-5-pro`
- control model: none
- per-call client timeout: 1800 s
- every `/responses` body carries `store: false` and never `previous_response_id`, `conversation`, `tools` or `tool_choice`

## Planned calls

| # | item | model | delivery | endpoint | output cap | body mutation |
|---|---|---|---|---|---|---|
| 1 | P-01 | `gpt-5.5-pro` | buffered | `/responses` | 512 | baseline, no effort |
| 2 | P-02 | `gpt-5.5-pro` | buffered | `/responses` | 16 | output cap 16 |
| 3 | P-02 | `gpt-5.5-pro` | buffered | `/responses` | 64 | output cap 64 |
| 4 | P-03 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium |
| 5 | P-04 | `gpt-5.5-pro` | buffered | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 6 | P-04 | `gpt-5.5-pro` | streamed | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 7 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=none |
| 8 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=minimal |
| 9 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=low |
| 10 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium |
| 11 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=high |
| 12 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=xhigh |
| 13 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=max |
| 14 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=bogus-effort-66 |
| 15 | P-07 | `gpt-5.5-pro` | buffered | `/responses` | 15 | output cap 15 |
| 16 | P-07 | `gpt-5.5-pro` | buffered | `/responses` | 16 | output cap 16 |
| 17 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.00 |
| 18 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.50 |
| 19 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.00 |
| 20 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.01 |
| 21 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, top_p=0.50 |
| 22 | P-09 | `gpt-5.5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 23 | P-09 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 24 | P-09 | `gpt-5.5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 25 | P-09 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 26 | P-09 | `gpt-5.5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 27 | P-09 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 28 | P-09 | `gpt-5.5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 29 | P-09 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 30 | P-10 | `gpt-5.5-pro` | buffered | `/responses` | 512 | text.format=json_object |
| 31 | P-10 | `gpt-5.5-pro` | buffered | `/responses` | 512 | text.format=json_schema (flat, strict) |
| 32 | P-11 | `gpt-5.5-pro` | buffered | `/responses` | 512 | input_image detail=auto |
| 33 | P-11 | `gpt-5.5-pro` | buffered | `/responses` | 512 | input_image detail=low |
| 34 | P-13 | `gpt-5.5-pro` | streamed | `/responses` | 8192 | reasoning.effort=high, long call |
| 35 | P-15 | `gpt-5.5-pro` | chat endpoint | `/chat/completions` | 16 | the same id on /chat/completions |
| 36 | P-01 | `gpt-5.4-pro` | buffered | `/responses` | 512 | baseline, no effort |
| 37 | P-02 | `gpt-5.4-pro` | buffered | `/responses` | 16 | output cap 16 |
| 38 | P-02 | `gpt-5.4-pro` | buffered | `/responses` | 64 | output cap 64 |
| 39 | P-03 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium |
| 40 | P-04 | `gpt-5.4-pro` | buffered | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 41 | P-04 | `gpt-5.4-pro` | streamed | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 42 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=none |
| 43 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=minimal |
| 44 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=low |
| 45 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium |
| 46 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=high |
| 47 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=xhigh |
| 48 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=max |
| 49 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=bogus-effort-66 |
| 50 | P-07 | `gpt-5.4-pro` | buffered | `/responses` | 15 | output cap 15 |
| 51 | P-07 | `gpt-5.4-pro` | buffered | `/responses` | 16 | output cap 16 |
| 52 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.00 |
| 53 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.50 |
| 54 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.00 |
| 55 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.01 |
| 56 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, top_p=0.50 |
| 57 | P-09 | `gpt-5.4-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 58 | P-09 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 59 | P-09 | `gpt-5.4-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 60 | P-09 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 61 | P-09 | `gpt-5.4-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 62 | P-09 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 63 | P-09 | `gpt-5.4-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 64 | P-09 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 65 | P-10 | `gpt-5.4-pro` | buffered | `/responses` | 512 | text.format=json_object |
| 66 | P-10 | `gpt-5.4-pro` | buffered | `/responses` | 512 | text.format=json_schema (flat, strict) |
| 67 | P-11 | `gpt-5.4-pro` | buffered | `/responses` | 512 | input_image detail=auto |
| 68 | P-11 | `gpt-5.4-pro` | buffered | `/responses` | 512 | input_image detail=low |
| 69 | P-13 | `gpt-5.4-pro` | streamed | `/responses` | 8192 | reasoning.effort=high, long call |
| 70 | P-15 | `gpt-5.4-pro` | chat endpoint | `/chat/completions` | 16 | the same id on /chat/completions |
| 71 | P-01 | `gpt-5.2-pro` | buffered | `/responses` | 512 | baseline, no effort |
| 72 | P-02 | `gpt-5.2-pro` | buffered | `/responses` | 16 | output cap 16 |
| 73 | P-02 | `gpt-5.2-pro` | buffered | `/responses` | 64 | output cap 64 |
| 74 | P-03 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium |
| 75 | P-04 | `gpt-5.2-pro` | buffered | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 76 | P-04 | `gpt-5.2-pro` | streamed | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 77 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=none |
| 78 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=minimal |
| 79 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=low |
| 80 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium |
| 81 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=high |
| 82 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=xhigh |
| 83 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=max |
| 84 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=bogus-effort-66 |
| 85 | P-07 | `gpt-5.2-pro` | buffered | `/responses` | 15 | output cap 15 |
| 86 | P-07 | `gpt-5.2-pro` | buffered | `/responses` | 16 | output cap 16 |
| 87 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.00 |
| 88 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.50 |
| 89 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.00 |
| 90 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.01 |
| 91 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, top_p=0.50 |
| 92 | P-09 | `gpt-5.2-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 93 | P-09 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 94 | P-09 | `gpt-5.2-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 95 | P-09 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 96 | P-09 | `gpt-5.2-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 97 | P-09 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 98 | P-09 | `gpt-5.2-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 99 | P-09 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 100 | P-10 | `gpt-5.2-pro` | buffered | `/responses` | 512 | text.format=json_object |
| 101 | P-10 | `gpt-5.2-pro` | buffered | `/responses` | 512 | text.format=json_schema (flat, strict) |
| 102 | P-11 | `gpt-5.2-pro` | buffered | `/responses` | 512 | input_image detail=auto |
| 103 | P-11 | `gpt-5.2-pro` | buffered | `/responses` | 512 | input_image detail=low |
| 104 | P-13 | `gpt-5.2-pro` | streamed | `/responses` | 8192 | reasoning.effort=high, long call |
| 105 | P-15 | `gpt-5.2-pro` | chat endpoint | `/chat/completions` | 16 | the same id on /chat/completions |
| 106 | P-01 | `gpt-5-pro` | buffered | `/responses` | 512 | baseline, no effort |
| 107 | P-02 | `gpt-5-pro` | buffered | `/responses` | 16 | output cap 16 |
| 108 | P-02 | `gpt-5-pro` | buffered | `/responses` | 64 | output cap 64 |
| 109 | P-03 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium |
| 110 | P-04 | `gpt-5-pro` | buffered | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 111 | P-04 | `gpt-5-pro` | streamed | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 112 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=none |
| 113 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=minimal |
| 114 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=low |
| 115 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium |
| 116 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=high |
| 117 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=xhigh |
| 118 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=max |
| 119 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=bogus-effort-66 |
| 120 | P-07 | `gpt-5-pro` | buffered | `/responses` | 15 | output cap 15 |
| 121 | P-07 | `gpt-5-pro` | buffered | `/responses` | 16 | output cap 16 |
| 122 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.00 |
| 123 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.50 |
| 124 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.00 |
| 125 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.01 |
| 126 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, top_p=0.50 |
| 127 | P-09 | `gpt-5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 128 | P-09 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 129 | P-09 | `gpt-5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 130 | P-09 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 131 | P-09 | `gpt-5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 132 | P-09 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 133 | P-09 | `gpt-5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 134 | P-09 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 135 | P-10 | `gpt-5-pro` | buffered | `/responses` | 512 | text.format=json_object |
| 136 | P-10 | `gpt-5-pro` | buffered | `/responses` | 512 | text.format=json_schema (flat, strict) |
| 137 | P-11 | `gpt-5-pro` | buffered | `/responses` | 512 | input_image detail=auto |
| 138 | P-11 | `gpt-5-pro` | buffered | `/responses` | 512 | input_image detail=low |
| 139 | P-13 | `gpt-5-pro` | streamed | `/responses` | 8192 | reasoning.effort=high, long call |
| 140 | P-15 | `gpt-5-pro` | chat endpoint | `/chat/completions` | 16 | the same id on /chat/completions |

## Calls per item

| item | calls | measures |
|---|---|---|
| P-01 | 4 | buffered baseline |
| P-02 | 8 | tiny output caps (16, 64) |
| P-03 | 4 | streamed, effort medium |
| P-04 | 8 | forced incomplete, buffered and streamed (usage on incomplete) |
| P-05 | 32 | effort sweep and one invalid value |
| P-07 | 8 | output-cap floor (15, 16) |
| P-08 | 20 | temperature and top_p acceptance |
| P-09 | 32 | reasoning.summary levels, buffered and streamed |
| P-10 | 8 | text.format json_object and json_schema |
| P-11 | 8 | input_image data URL (auto, low) |
| P-13 | 4 | one long streamed high-effort call |
| P-15 | 4 | the same id on the chat endpoint |

## Items with no call in this plan

- P-06 (stream recorder fields of every streamed row): derived from other rows, no call of its own
- P-12 (message `phase` values seen): derived from other rows, no call of its own
- P-14 (streamed call aborted client-side (owner attests billing)): left out: optional, not in `--optional`
- P-16 (control model on /responses): left out: no `--control-model` was given
- P-17 (same Idempotency-Key twice (control model)): left out: optional, not in `--optional`
- P-18 (output_tokens against the cap (from the incomplete and long-call rows)): derived from other rows, no call of its own
- P-19 (background: true with store: false (control model)): left out: optional, not in `--optional`

- total planned calls: 140
- call ceiling: not set (a live run requires `--max-calls <n>`)
````

Plan (b), verbatim (the same command plus `--control-model gpt-5.4-nano --optional P-14,P-17,P-19`, exit 0):

````text
# Live vendor Responses-wire probe plan (--responses --dry-run)

- no network access was made and no credential was read
- candidates (the ids named with `--models openai=`): `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`, `gpt-5-pro`
- control model: `gpt-5.4-nano`
- per-call client timeout: 1800 s
- every `/responses` body carries `store: false` and never `previous_response_id`, `conversation`, `tools` or `tool_choice`

## Planned calls

| # | item | model | delivery | endpoint | output cap | body mutation |
|---|---|---|---|---|---|---|
| 1 | P-01 | `gpt-5.5-pro` | buffered | `/responses` | 512 | baseline, no effort |
| 2 | P-02 | `gpt-5.5-pro` | buffered | `/responses` | 16 | output cap 16 |
| 3 | P-02 | `gpt-5.5-pro` | buffered | `/responses` | 64 | output cap 64 |
| 4 | P-03 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium |
| 5 | P-04 | `gpt-5.5-pro` | buffered | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 6 | P-04 | `gpt-5.5-pro` | streamed | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 7 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=none |
| 8 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=minimal |
| 9 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=low |
| 10 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium |
| 11 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=high |
| 12 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=xhigh |
| 13 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=max |
| 14 | P-05 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=bogus-effort-66 |
| 15 | P-07 | `gpt-5.5-pro` | buffered | `/responses` | 15 | output cap 15 |
| 16 | P-07 | `gpt-5.5-pro` | buffered | `/responses` | 16 | output cap 16 |
| 17 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.00 |
| 18 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.50 |
| 19 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.00 |
| 20 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.01 |
| 21 | P-08 | `gpt-5.5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, top_p=0.50 |
| 22 | P-09 | `gpt-5.5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 23 | P-09 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 24 | P-09 | `gpt-5.5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 25 | P-09 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 26 | P-09 | `gpt-5.5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 27 | P-09 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 28 | P-09 | `gpt-5.5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 29 | P-09 | `gpt-5.5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 30 | P-10 | `gpt-5.5-pro` | buffered | `/responses` | 512 | text.format=json_object |
| 31 | P-10 | `gpt-5.5-pro` | buffered | `/responses` | 512 | text.format=json_schema (flat, strict) |
| 32 | P-11 | `gpt-5.5-pro` | buffered | `/responses` | 512 | input_image detail=auto |
| 33 | P-11 | `gpt-5.5-pro` | buffered | `/responses` | 512 | input_image detail=low |
| 34 | P-13 | `gpt-5.5-pro` | streamed | `/responses` | 8192 | reasoning.effort=high, long call |
| 35 | P-14 | `gpt-5.5-pro` | streamed | `/responses` | 2048 | reasoning.effort=high, aborted client-side |
| 36 | P-15 | `gpt-5.5-pro` | chat endpoint | `/chat/completions` | 16 | the same id on /chat/completions |
| 37 | P-01 | `gpt-5.4-pro` | buffered | `/responses` | 512 | baseline, no effort |
| 38 | P-02 | `gpt-5.4-pro` | buffered | `/responses` | 16 | output cap 16 |
| 39 | P-02 | `gpt-5.4-pro` | buffered | `/responses` | 64 | output cap 64 |
| 40 | P-03 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium |
| 41 | P-04 | `gpt-5.4-pro` | buffered | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 42 | P-04 | `gpt-5.4-pro` | streamed | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 43 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=none |
| 44 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=minimal |
| 45 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=low |
| 46 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium |
| 47 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=high |
| 48 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=xhigh |
| 49 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=max |
| 50 | P-05 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=bogus-effort-66 |
| 51 | P-07 | `gpt-5.4-pro` | buffered | `/responses` | 15 | output cap 15 |
| 52 | P-07 | `gpt-5.4-pro` | buffered | `/responses` | 16 | output cap 16 |
| 53 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.00 |
| 54 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.50 |
| 55 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.00 |
| 56 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.01 |
| 57 | P-08 | `gpt-5.4-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, top_p=0.50 |
| 58 | P-09 | `gpt-5.4-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 59 | P-09 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 60 | P-09 | `gpt-5.4-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 61 | P-09 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 62 | P-09 | `gpt-5.4-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 63 | P-09 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 64 | P-09 | `gpt-5.4-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 65 | P-09 | `gpt-5.4-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 66 | P-10 | `gpt-5.4-pro` | buffered | `/responses` | 512 | text.format=json_object |
| 67 | P-10 | `gpt-5.4-pro` | buffered | `/responses` | 512 | text.format=json_schema (flat, strict) |
| 68 | P-11 | `gpt-5.4-pro` | buffered | `/responses` | 512 | input_image detail=auto |
| 69 | P-11 | `gpt-5.4-pro` | buffered | `/responses` | 512 | input_image detail=low |
| 70 | P-13 | `gpt-5.4-pro` | streamed | `/responses` | 8192 | reasoning.effort=high, long call |
| 71 | P-14 | `gpt-5.4-pro` | streamed | `/responses` | 2048 | reasoning.effort=high, aborted client-side |
| 72 | P-15 | `gpt-5.4-pro` | chat endpoint | `/chat/completions` | 16 | the same id on /chat/completions |
| 73 | P-01 | `gpt-5.2-pro` | buffered | `/responses` | 512 | baseline, no effort |
| 74 | P-02 | `gpt-5.2-pro` | buffered | `/responses` | 16 | output cap 16 |
| 75 | P-02 | `gpt-5.2-pro` | buffered | `/responses` | 64 | output cap 64 |
| 76 | P-03 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium |
| 77 | P-04 | `gpt-5.2-pro` | buffered | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 78 | P-04 | `gpt-5.2-pro` | streamed | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 79 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=none |
| 80 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=minimal |
| 81 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=low |
| 82 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium |
| 83 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=high |
| 84 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=xhigh |
| 85 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=max |
| 86 | P-05 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=bogus-effort-66 |
| 87 | P-07 | `gpt-5.2-pro` | buffered | `/responses` | 15 | output cap 15 |
| 88 | P-07 | `gpt-5.2-pro` | buffered | `/responses` | 16 | output cap 16 |
| 89 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.00 |
| 90 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.50 |
| 91 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.00 |
| 92 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.01 |
| 93 | P-08 | `gpt-5.2-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, top_p=0.50 |
| 94 | P-09 | `gpt-5.2-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 95 | P-09 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 96 | P-09 | `gpt-5.2-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 97 | P-09 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 98 | P-09 | `gpt-5.2-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 99 | P-09 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 100 | P-09 | `gpt-5.2-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 101 | P-09 | `gpt-5.2-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 102 | P-10 | `gpt-5.2-pro` | buffered | `/responses` | 512 | text.format=json_object |
| 103 | P-10 | `gpt-5.2-pro` | buffered | `/responses` | 512 | text.format=json_schema (flat, strict) |
| 104 | P-11 | `gpt-5.2-pro` | buffered | `/responses` | 512 | input_image detail=auto |
| 105 | P-11 | `gpt-5.2-pro` | buffered | `/responses` | 512 | input_image detail=low |
| 106 | P-13 | `gpt-5.2-pro` | streamed | `/responses` | 8192 | reasoning.effort=high, long call |
| 107 | P-14 | `gpt-5.2-pro` | streamed | `/responses` | 2048 | reasoning.effort=high, aborted client-side |
| 108 | P-15 | `gpt-5.2-pro` | chat endpoint | `/chat/completions` | 16 | the same id on /chat/completions |
| 109 | P-01 | `gpt-5-pro` | buffered | `/responses` | 512 | baseline, no effort |
| 110 | P-02 | `gpt-5-pro` | buffered | `/responses` | 16 | output cap 16 |
| 111 | P-02 | `gpt-5-pro` | buffered | `/responses` | 64 | output cap 64 |
| 112 | P-03 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium |
| 113 | P-04 | `gpt-5-pro` | buffered | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 114 | P-04 | `gpt-5-pro` | streamed | `/responses` | 16 | reasoning.effort=medium, forcing incomplete |
| 115 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=none |
| 116 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=minimal |
| 117 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=low |
| 118 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium |
| 119 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=high |
| 120 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=xhigh |
| 121 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=max |
| 122 | P-05 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=bogus-effort-66 |
| 123 | P-07 | `gpt-5-pro` | buffered | `/responses` | 15 | output cap 15 |
| 124 | P-07 | `gpt-5-pro` | buffered | `/responses` | 16 | output cap 16 |
| 125 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.00 |
| 126 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=0.50 |
| 127 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.00 |
| 128 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, temperature=1.01 |
| 129 | P-08 | `gpt-5-pro` | buffered | `/responses` | 512 | reasoning.effort=medium, top_p=0.50 |
| 130 | P-09 | `gpt-5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 131 | P-09 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=auto |
| 132 | P-09 | `gpt-5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 133 | P-09 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=concise |
| 134 | P-09 | `gpt-5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 135 | P-09 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=detailed |
| 136 | P-09 | `gpt-5-pro` | buffered | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 137 | P-09 | `gpt-5-pro` | streamed | `/responses` | 1024 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 |
| 138 | P-10 | `gpt-5-pro` | buffered | `/responses` | 512 | text.format=json_object |
| 139 | P-10 | `gpt-5-pro` | buffered | `/responses` | 512 | text.format=json_schema (flat, strict) |
| 140 | P-11 | `gpt-5-pro` | buffered | `/responses` | 512 | input_image detail=auto |
| 141 | P-11 | `gpt-5-pro` | buffered | `/responses` | 512 | input_image detail=low |
| 142 | P-13 | `gpt-5-pro` | streamed | `/responses` | 8192 | reasoning.effort=high, long call |
| 143 | P-14 | `gpt-5-pro` | streamed | `/responses` | 2048 | reasoning.effort=high, aborted client-side |
| 144 | P-15 | `gpt-5-pro` | chat endpoint | `/chat/completions` | 16 | the same id on /chat/completions |
| 145 | P-16 | `gpt-5.4-nano` | buffered | `/responses` | 256 | control model on /responses |
| 146 | P-17 | `gpt-5.4-nano` | buffered | `/responses` | 256 | same Idempotency-Key header |
| 147 | P-17 | `gpt-5.4-nano` | buffered | `/responses` | 256 | same Idempotency-Key header |
| 148 | P-19 | `gpt-5.4-nano` | buffered | `/responses` | 256 | background=true with store=false |

## Calls per item

| item | calls | measures |
|---|---|---|
| P-01 | 4 | buffered baseline |
| P-02 | 8 | tiny output caps (16, 64) |
| P-03 | 4 | streamed, effort medium |
| P-04 | 8 | forced incomplete, buffered and streamed (usage on incomplete) |
| P-05 | 32 | effort sweep and one invalid value |
| P-07 | 8 | output-cap floor (15, 16) |
| P-08 | 20 | temperature and top_p acceptance |
| P-09 | 32 | reasoning.summary levels, buffered and streamed |
| P-10 | 8 | text.format json_object and json_schema |
| P-11 | 8 | input_image data URL (auto, low) |
| P-13 | 4 | one long streamed high-effort call |
| P-14 | 4 | streamed call aborted client-side (owner attests billing) |
| P-15 | 4 | the same id on the chat endpoint |
| P-16 | 1 | control model on /responses |
| P-17 | 2 | same Idempotency-Key twice (control model) |
| P-19 | 1 | background: true with store: false (control model) |

## Items with no call in this plan

- P-06 (stream recorder fields of every streamed row): derived from other rows, no call of its own
- P-12 (message `phase` values seen): derived from other rows, no call of its own
- P-18 (output_tokens against the cap (from the incomplete and long-call rows)): derived from other rows, no call of its own

- total planned calls: 148
- call ceiling: not set (a live run requires `--max-calls <n>`)
````

### Approved reduced plan (2026-12-10)

Written after the owner approved plan (a) with `gpt-5-pro` removed (see `## Owner approvals`). The dry run was re-run for
the reduced plan, as plan 66-13 requires for a changed plan, with `env -u OPENAI_API_KEY` (no key, no network). The
plan (a) and plan (b) records above stay as the proposals the owner saw.

- Measured at commit: `9aa38b0` (full hash `9aa38b0b6a7549d72ed4cd23c5cbdb735c1518e3`), the HEAD at the time of the
  re-run. `git diff --stat a7376e5 9aa38b0` lists only `66-SEED-PROBE.md` under `.planning/`, so the code the probe runs is
  the code of `a7376e5` above. Rule for the transcript's `commit:` line (replaces the plan (a)/(b) wording above for this
  run): it must name a commit for which `git diff --stat <commit recording this approval> <that commit>` lists
  `.planning/` paths only, and the same holds against `a7376e5`; a string equal to a particular hash is not required.
- Candidates: `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`. Control model: none. Optional items: none (P-14, P-17, P-19
  out). `--long-call-cap 8192` (P-13 stays in). Per-call client timeout 1800 s. Per-call output caps as recorded above.
- Planned calls per item (from the harness's `## Calls per item` table), three candidates:

| item | calls |
|------|-------|
| P-01 | 3 |
| P-02 | 6 |
| P-03 | 3 |
| P-04 | 6 |
| P-05 | 24 |
| P-07 | 6 |
| P-08 | 15 |
| P-09 | 24 |
| P-10 | 6 |
| P-11 | 6 |
| P-13 | 3 |
| P-15 | 3 |
| P-14, P-16, P-17, P-19 | 0 (not selected, no control model) |
| **total** | **105** |

  That is 35 calls per candidate times three. Upper bound of output tokens implied by the caps (arithmetic over the caps,
  not a measurement and not a price): 26,783 per candidate, 80,349 for three candidates.
- Ceiling check by the harness (`--dry-run` with `--max-calls`, no key, nothing sent), the last two lines of each output,
  verbatim:

```text
# --max-calls 105
- total planned calls: 105
- call ceiling `--max-calls 105`: the plan is within it and would run

# --max-calls 104
- total planned calls: 105
- call ceiling `--max-calls 104`: WOULD REFUSE (the plan has 105 calls but --max-calls is 104; nothing was sent)
```

- The dry-run commands: `env -u OPENAI_API_KEY cargo run -q -p paladin-llm --example live_vendor_smoke --features
  openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- --responses --models
  openai=gpt-5.5-pro,gpt-5.4-pro,gpt-5.2-pro --long-call-cap 8192 --dry-run --max-calls 105` (and the same with
  `--max-calls 104`); both exit 0. The planned-calls table is the three-candidate subset of the plan (a) table above
  (rows 1 to 105, with the `gpt-5-pro` rows 106 to 140 removed).

## Owner approvals

Filled by plan 66-13 at its `checkpoint:decision`. No live run starts before every line below is filled by the owner's
own words. Record the owner's reply verbatim with its date, then the terms as adopted.

The owner's reply, verbatim, given 2026-12-10:

> approve plan (a), drop gpt-5-pro, ceiling 105, I'll run it

Interpretation (the assistant's reading of the reply, not the owner's words; the quote above governs if they differ):

- Candidate list: option `approve-reduced`, which is plan (a) with `gpt-5-pro` removed: `gpt-5.5-pro`, `gpt-5.4-pro`,
  `gpt-5.2-pro` (three of the four pro ids of D-10; `gpt-5-pro`, with its announced vendor shutdown of 2026-12-11, is not
  probed and stays unprofiled).
- Control model: none. P-16 is out.
- Call ceiling (`--max-calls`): 105, equal to the reduced plan's total (see `### Approved reduced plan (2026-12-10)`
  above). The per-call output caps recorded in this section stand; the owner set no separate output-token ceiling.
- Currency ceiling: none stated by the owner.
- The optional items P-14, P-17 and P-19: all out (plan (a) selects none of them).
- The long call (P-13): in, with `--long-call-cap 8192`, as recorded in plan (a).
- Who runs it: the owner, on their own machine with their own `OPENAI_API_KEY`; no assistant runs it and no key is used in
  the planning sandbox.

## Live run record

Filled by plan 66-13 after the owner ran the approved probe. This section records only that the run happened, where the
raw file is and whether it stayed inside the approved bounds, with a short neutral list of what the run produced (counts
and verdicts, no rulings). It holds no curated evidence: reading, scrubbing, ruling on and seeding the transcript belong
to plan 66-14. The raw transcript never enters the tree.

- Owner's report, 2026-12-10 (the owner's words as relayed to this plan; the owner pasted the whole transcript into the
  session): the owner ran, on their own machine, from a checkout at `4b6daf4`, the approved command
  `cargo run -p paladin-llm --example live_vendor_smoke --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- --responses --models openai=gpt-5.5-pro,gpt-5.4-pro,gpt-5.2-pro --long-call-cap 8192 --max-calls 105 > ~/paladin-probe/66-openai-raw-transcript.md`.
  This is the three-candidate plan approved under `## Owner approvals`: no control model, no optional item, `--max-calls`
  equal to the approved ceiling of 105. No ceiling refusal was reported and the owner reported nothing else unusual.
- Raw transcript location (on the owner's machine, outside the repository): `~/paladin-probe/66-openai-raw-transcript.md`
  (outside the owner's repository working tree). The session copy used for the checks below is a transcription of the
  owner's paste, not a byte copy of the owner's file; it was saved verbatim by the orchestrator outside this repository
  (in the session scratchpad, 137 lines) and was never copied into the tree, never staged and never committed by this plan.
  Plan 66-14 reads, scrubs and curates it.
- Exit statuses as reported: not captured (the owner ran another command before reading `$?`). Nothing is inferred from
  its absence; the transcript's own closing line reads "105 of 105 planned calls completed an HTTP exchange".
- Runs, as printed on each run's `date (UTC):` and `commit:` lines: one run. `date (UTC): 2026-12-10 22:18:56Z`;
  `commit: 4b6daf44`. Read against the rule in `### Approved reduced plan (2026-12-10)`: `git diff --stat a7376e5 4b6daf44`
  lists only `.planning/phases/66-openai-responses-wire/66-SEED-PROBE.md`, and `4b6daf4` (the commit recording the
  approval) equals the printed commit, so `git diff --stat 4b6daf4 4b6daf44` is empty and the same holds from `4b6daf4` to
  this plan's current HEAD before this section was written. The probe therefore ran the code of `a7376e5`.
- Checkout observation (owner's report): the owner's checkout showed one uncommitted local modification, to
  `.devcontainer/Dockerfile.dev`. That file is not part of the cargo build of this example; recorded as an observation
  only, with no bearing on the commit rule above.
- Spend against the approved ceiling: 105 of 105 planned calls completed an HTTP exchange (the transcript's closing line),
  at the approved `--max-calls 105`. Counting the rows of the session copy gives 105 (`^| P-` lines), 35 under each of
  `gpt-5.5-pro`, `gpt-5.4-pro` and `gpt-5.2-pro`, and no other id; per id, 22 rows answered HTTP 200, 12 answered 400 and 1
  answered 404, so 66, 36 and 3 in all. No P-14, P-16, P-17 or P-19 row exists, as approved. No currency figure is
  recorded here: the owner stated no currency ceiling and none is read from the transcript.
- Checks after the run (made by this plan against the session copy):
  - the session copy is outside the working tree: `git ls-files --error-unmatch <path>` fails (exit 128, "outside
    repository"); `git status --short` is empty before and after this edit apart from this file, and no tracked path
    contains "transcript";
  - header: it prints credential variable NAMES only (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `DEEPSEEK_API_KEY`,
    `MOONSHOT_API_KEY`, `DASHSCOPE_API_KEY`, `XAI_API_KEY`, `GEMINI_API_KEY`); a grep of the session copy for the shapes
    `check-key-shapes.sh` knows (AWS, `sk-`, GitHub, Slack, Google, PEM, JWT, bearer) finds no hit;
  - `./scripts/check-key-shapes.sh` over the tracked tree exits 0 (`STATUS: OK`, 5320 files scanned, 0 key shapes);
  - the per-id sections are exactly `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`.

### What the run produced (orientation for plan 66-14; counts and verdicts read off the session copy, no rulings)

These are neutral readings of the session copy, listed so plan 66-14 starts from them. They are not curated evidence,
not scrubbed and not seeded, and each is re-read by plan 66-14 from the curated copy before any ruling.

- Served models: `gpt-5.5-pro-2026-04-23`, `gpt-5.4-pro-2026-03-05`, `gpt-5.2-pro-2025-12-11`.
- P-13 (the long call, cap 8192): completed in 5.0 to 7.5 s with 24 to 44 output tokens on all three ids
  (`exceeded_300s=no` on all three). It did not exercise a long call, so it carries no evidence about the 1800 s
  placeholder.
- P-04 (forcing incomplete): the buffered rows and the streamed rows of `gpt-5.5-pro` and `gpt-5.4-pro` ended
  `incomplete` (`max_output_tokens`, streamed terminal `response.incomplete`). The `gpt-5.2-pro` streamed row ended with
  an `error` event then `response.failed` (`terminal=error`, `terminal_usage=n/a`, `frames_after_terminal=1`), while its
  buffered P-04 ended `incomplete`.
- P-05 (effort): `medium`, `high` and `xhigh` answered 200 on all three ids; `none`, `minimal`, `low` and `max` were
  refused 400 `unsupported_value` on all three; the bogus value was refused 400 `invalid_value`.
- P-07 (output floor): 15 refused (400, minimum 16); 16 accepted (200, `incomplete`) on all three.
- P-08 (sampling): only `temperature=1.00` was accepted; `temperature` 0.00, 0.50 and 1.01 and `top_p=0.50` were refused
  400 `unsupported_parameter`, on all three ids.
- P-09 (summary levels): `auto`, `concise` and `detailed` were accepted (200) buffered and streamed on all three ids; the
  bogus level was refused 400 `invalid_value` buffered and streamed. A reasoning summary came back for `concise` on all
  three ids, for `detailed` only on `gpt-5.2-pro`, and for `auto` on none.
- P-10 (JSON modes): `json_object` and the flat strict `json_schema` both answered 200 with output that parses as JSON on
  all three ids; `gpt-5.2-pro` returned no reasoning item for them.
- P-11 (image input): accepted (200) at detail `auto` and `low` on all three ids.
- P-12 (message `phase`): `final_answer` on `gpt-5.5-pro` and `gpt-5.4-pro`; none on `gpt-5.2-pro`.
- P-15 (chat endpoint): 404 on all three ids, with the vendor message "This is not a chat model and thus not supported in
  the v1/chat/completions endpoint".
- Usage: on every 200 row that carried usage (65 of 66; the `gpt-5.2-pro` streamed P-04 row has none), the total minus
  input minus output is 0; cached and cache-write counts are 0 on every such row.
- Not in this run, by the approved bounds: P-14, P-16, P-17, P-19, and `gpt-5-pro`.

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
