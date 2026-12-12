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

Filled by plan 66-14 (2026-12-10) from the transcript below the `---` rule, plan 66-13's `## Live run record` and
`## Owner approvals`, and nothing else.

- Who ran it: the owner, on the owner's own machine, where `OPENAI_API_KEY` resolves. No assistant ran it and no key was
  used in the planning sandbox. The owner's approval is quoted under `## Owner approvals`
  (`approve plan (a), drop gpt-5-pro, ceiling 105, I'll run it`, 2026-12-10).
- Credential variable: `OPENAI_API_KEY` (the only one this probe uses). The transcript's own header lists the names it
  found in the environment, names only and never values: `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `DEEPSEEK_API_KEY`,
  `MOONSHOT_API_KEY`, `DASHSCOPE_API_KEY`, `XAI_API_KEY`, `GEMINI_API_KEY`.
- Runs: one run. The transcript's header prints `date (UTC): 2026-12-10 22:18:56Z` and `commit: 4b6daf44`. Read against
  the rule in `### Approved reduced plan (2026-12-10)`, which is a diff rule and not a string equality: the paths that
  differ between `a7376e5` (the finished tree of plans 66-01 to 66-12) and `4b6daf44` are `.planning/` paths only, so the
  probe ran the code of `a7376e5`. Candidates `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`; no control model; no optional
  item; per-call timeout 1800 s (the D-02 placeholder); `--long-call-cap 8192`; `--max-calls 105`; 105 of 105 planned
  calls completed an HTTP exchange; every `/responses` body carries `store: false`. The date `2026-12-10` is the run's UTC
  date and is the `verified_on` of every row seeded from this file.
- Exit status: as the owner reported it, not captured (the owner ran another command before reading `$?`). Nothing is
  inferred from its absence; the transcript's closing line reads `105 of 105 planned calls completed an HTTP exchange`.
- Retry notes: none. One run, no retry, no re-run of any item; no row is superseded by another run.
- The raw transcript: it stays on the owner's machine at `~/paladin-probe/66-openai-raw-transcript.md` (outside the
  repository working tree) and was never copied into the tree, staged or committed. The text below the `---` rule is a
  transcription of the owner's paste (the orchestrator saved it verbatim outside this repository), not a byte copy of the
  owner's file. The scrub of it changed nothing (see `## Scrub check`), so the committed text is that transcription
  verbatim, including its own spelling and spacing quirks (for example `Expected avalue >= 16` in the vendor message, and
  a few rows where the harness's `; ` separator has no following space).
- What the transcript does not contain, so it is not seeded: any run of `gpt-5-pro` (dropped by the owner, so it stays
  unprofiled); any control model (P-16); the optional items P-14, P-17 and P-19; any price, context window or maximum
  output (the probe measures none of them); the body of the one `response.failed` the run saw (the harness prints numbers
  and verdicts only, so the failure's code and message were not recorded); any reasoning text, message text or
  `encrypted_content` value (the harness never prints them); and any refusal of a valid summary level (no organisation
  refused one).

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

Filled by plan 66-14 (2026-12-10). A copy of the transcript was scanned in the session scratchpad (outside the repository)
by a scratch script that is not committed: a Python port of the Rust `redact_secret_patterns` in
`crates/paladin-llm/src/redaction.rs` used as a detector that counts hits and never prints a match. The scanner was first
shown to fire on a planted sample that carries one instance of every class below (all classes fired, the planted
credential-named variable included), and then run on the transcript copy.

| Class scanned | Hits in the transcript |
|---------------|------------------------|
| `redact_secret_patterns` marker `Bearer ` / `bearer ` (word-boundary, non-empty token) | 0 |
| marker `sk-` | 0 |
| marker `AKIA` | 0 |
| marker `key=` | 0 |
| marker `token=` | 0 |
| JWT-shaped triple (three dot-separated base64url runs of 10 or more characters) | 0 |
| `scripts/check-key-shapes.sh` shapes: AWS access key id, OpenAI project key, Anthropic key, generic `sk-` key, GitHub token, Slack token, Google API key, PEM private-key header, z.ai-style key, JWT | 0 each |
| any `sk-` followed by 10 or more key characters (wider than the OpenAI key shape) | 0 |
| authorization-style header lines that carry a value (`Authorization`, `X-Api-Key`, `Api-Key`, `Proxy-Authorization`) | 0 |
| the literal value of every credential-named environment variable (name contains KEY, TOKEN, SECRET, PASSWORD or CREDENTIAL, value of 8 or more characters; 11 variables compared programmatically, values never printed) | 0 |

- Result: zero hits in every class. Nothing was redacted and nothing was asked of the owner, because nothing matched. The
  header prints credential variable NAMES only.
- Verbatim check: the scrub changed no byte, so the text below the `---` rule is byte-identical to the scanned copy (which
  is itself the verbatim transcription of the owner's paste, not a byte copy of the owner's file; see `## Provenance`). The
  raw file was never added to git: `git log --all --name-only --format= | grep -c 'raw-transcript'` prints 0.
- `./scripts/check-key-shapes.sh`: exits 0 on the tracked tree with this file committed (run at the commit that adds the
  transcript below; result recorded in plan 66-14's SUMMARY).

## Intake notes

Filled by plan 66-14 (2026-12-10) from the transcript below the `---` rule. Everything seeded in the OpenAI registry rows
is read from here and nowhere else. Row numbers are the transcript tables' own columns (item, variant, delivery). Each
note gives the measured result, then the ruling it feeds and the reading rule's mechanical yield where the rule has one.
Where the probe could not provoke a case, the note says "owner-accepted unverified", which keeps the matching pre-probe
neutral reading. Nothing below is a ruling: the owner's rulings go under `## Owner rulings`.

All three ids (`gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`) answered P-01 over `/responses` with HTTP 200, so all three
are seeded; `gpt-5-pro` was not run and stays unseeded. Per id: 22 rows answered 200, 12 answered 400, 1 answered 404.

### Candidates and baseline (P-01, P-02)

- P-01 (baseline, no effort, buffered, cap 512): HTTP 200, `status=completed` on all three. Served models
  `gpt-5.5-pro-2026-04-23`, `gpt-5.4-pro-2026-03-05`, `gpt-5.2-pro-2025-12-11`. Output items `reasoning,message`. Usage
  `input=26` on all three; `output` 34, 25, 31 and `reasoning` 27, 18, 24 (in the order of the ids above). `summary_len=0`
  on all three, so the default call returned **no reasoning text**: by the table's existing rule `with_reasoning` is
  `false` for all three (a `reasoning` item with `encrypted_content`, length 2764, 2660 and 1892, is present but it is not
  text). `elapsed` 5921, 7293, 5080 ms.
- P-02 (cap 16 and 64, buffered): at cap 16 all three answered 200 `status=incomplete`,
  `incomplete_reason=max_output_tokens`, `output=16`, `reasoning=16`, no visible text, usage populated. At cap 64 all three
  answered 200 `status=completed` with 33, 24 and 24 output tokens.

### Streaming, usage and the line cap (P-03, P-04, P-06, P-13, P-18)

- P-13 wall-clock (feeds D-02): the long streamed call (effort `high`, cap 8192) completed in **7,478 ms**
  (`gpt-5.5-pro`, 32 output tokens), **6,411 ms** (`gpt-5.4-pro`, 44) and **5,012 ms** (`gpt-5.2-pro`, 24), all
  `exceeded_300s=no`, none held by the harness's 1800 s total timeout. The longest call anywhere in the run was 30,275 ms
  (`gpt-5.4-pro`, P-02, cap 16, buffered). Reading rule: the owner rules a value at or above the longest observed call with
  a stated margin. **The probe did not exercise a long call**: the longest P-13 output was 44 tokens, so it is no evidence
  about calls that reason for minutes, and the 1800 s placeholder has no long-call evidence either way. Owner-accepted
  unverified for any call longer than the 30.3 s observed.
- P-04 usage on `incomplete` (feeds RESP-04): buffered, all three ids: `status=incomplete`, `max_output_tokens`, usage
  populated (`input=26, output=16, total=42, reasoning=16`). Streamed: `gpt-5.5-pro` and `gpt-5.4-pro` ended with the
  terminal event `response.incomplete`, `terminal_usage=populated`, the same numbers, `incomplete_reason=max_output_tokens`.
  Reading rule: usage populated on `response.incomplete` reads as "the settlement can bill from it", on two of the three ids
  streamed and on all three buffered.
- P-04 `gpt-5.2-pro` streamed (differs from the other ids): the event types were `response.created`,
  `response.in_progress`, `error`, `response.failed`; `terminal=error`, `terminal_usage=n/a` (no usage on any frame),
  `frames_after_terminal=1`, `max_data_line_bytes=1530`, `terminal_line_bytes=362`, HTTP 200 on the stream. Its buffered
  P-04 ended `incomplete` with usage populated. The harness prints numbers only, so the failure's code and message were not
  recorded. This is the only `response.failed` the run saw; one example on one id is not a rule for the others.
- Cache-write placement (feeds FA-08): `cache_write=0` and `cached=0` on every 200 row that carried usage (65 of 66; the
  `gpt-5.2-pro` streamed P-04 row has none). `total_minus_input_output=0` on every such row. Reading rule: a zero
  `cache_write_tokens` leaves placement unmeasured, so the pre-probe assumption stands (neutral: the count is flagged, not
  placed). **Owner-accepted unverified.**
- P-06 stream line sizes (feeds the stream line cap, FA-03): the largest `data:` line was **4,806 bytes**
  (`gpt-5.5-pro`, P-03, which is also its terminal event's line); per id the largest observed lines are 4,806
  (`gpt-5.5-pro`, P-03), 4,652 (`gpt-5.4-pro`, P-13) and 3,649 (`gpt-5.2-pro`, P-13). In every successful stream the
  terminal event's own line equals the largest line (`response.completed` or `response.incomplete` carries the whole
  response); the `gpt-5.2-pro` failed stream's terminal line was 362 bytes. `done_line=no` on every stream (no `[DONE]`),
  `event_lines=yes`, `obfuscation=yes` on completed streams and `no` on incomplete streams. Largest inter-frame gap 10,628
  ms (`gpt-5.4-pro`, P-03). Reading rule: the owner rules a cap above the largest observed with a stated margin. The shipped
  32 MiB cap is an UNMEASURED placeholder, about 7,000 times the largest line seen; every output here was 16 to 58 tokens,
  so the sizes of lines carrying long outputs are not measured. Owner-accepted unverified beyond 4,806 bytes.
- P-18 (read off P-04 and P-13): every forced-incomplete call spent its whole cap on reasoning (`output=16/16`,
  `reasoning_share_pct=100`, no visible text). The answers to trivial prompts used 23 to 58 output tokens in total, so the
  probe neither confirms nor refutes that a default cap of 1000 starves a harder call. Recorded as an observation for
  Phase 67; it rules nothing here.

### Effort, sampling and caps (P-05, P-07, P-08)

- P-05 effort sweep, identical on all three ids: `medium`, `high`, `xhigh` answered 200. `none`, `minimal`, `low`, `max`
  answered 400 `unsupported_value`, `param=reasoning.effort`, and the vendor message names the supported set on every refusal:
  "Supported values are: 'medium', 'high', and 'xhigh'". The bogus value `bogus-effort-66` answered 400 `invalid_value`.
  Reading rule: the accepted levels are seeded, a refused level is not. So each id is seeded with levels
  `medium, high, xhigh`, **off refused** (`none` drew 400). The default call (P-01, no effort sent) answered 200 and reported
  27, 18 and 24 reasoning tokens; other OpenAI rows in this table seed `auto` from exactly that observation, but this plan's
  rule names the P-05 levels and `none` as off only, so `auto` is **not** seeded here and is put to the owner (see
  `## Owner rulings`, item 14).
- P-07 floor (feeds D-20): `max_output_tokens=15` answered 400 `integer_below_min_value`, `param=max_output_tokens`
  ("Expected avalue >= 16, but got 15 instead"); `16` answered 200 (`status=incomplete`) on all three. The floor of 16 is
  confirmed on all three ids. The profile has no minimum-output field, so nothing is seeded from it.
- P-08 sampling, identical on all three ids: `temperature=1.00` answered 200; `0.00`, `0.50` and `1.01` answered 400
  `unsupported_parameter` ("'temperature' is not supported with this model"); `top_p=0.50` answered 400
  `unsupported_parameter` ("'top_p' is not supported with this model"). Reading rule: only the one value accepted reads as
  `Fixed(1.0)` for `temperature`, and a refused `top_p` reads as `NotSent`. (Feeds the seeded rows and the unprofiled-id
  mask, FA-02: a pro id with no seeded row would send the framework's default `temperature` 0.7 and `top_p` 1.0, and the
  probe shows the vendor refuses both; seeding the row is what removes that for these three ids.) Penalties were not
  probed: P-08 sends `temperature` and `top_p` only, and the adapter's Responses request body carries no penalty field,
  so they are seeded `NotSent`. `stop` is `NotSent` because the Responses wire has no `stop` field.

### Summary levels, JSON modes and vision (P-09, P-10, P-11, P-12)

- P-09 summary levels (feeds D-14): `auto`, `concise` and `detailed` answered 200 buffered and streamed on all three ids
  (6 of 6 per id); the invalid value `bogus-summary-66` answered 400 `invalid_value`, `param=reasoning.summary`, buffered
  and streamed, with the vendor message "Invalid value: 'bogus-summary-66'. Supported values are: 'concise', 'detailed',
  and 'auto'.". Reading rule: a level is accepted when it answered 200 on every candidate that answered P-01, so the
  accepted set is `auto`, `concise`, `detailed`, which is the whole closed enum (no level outside it needs a follow-up
  item). Summary text came back (`summary_len` > 0, and a `response.reasoning_summary_text.delta` event on the streamed row)
  for `concise` on all three ids (27/31, 37/35, 23/37 characters buffered/streamed), for `detailed` only on
  `gpt-5.2-pro` (433/244), and for `auto` on none (0).
- P-09 summary refusal body (feeds D-15): no valid level was refused on any id, because the run's organisation was not
  refused. The only refused P-09 row is the invalid value above (400, `invalid_value`, `param=reasoning.summary`), which is a
  different case from an organisation-verification refusal of a valid level. The real refusal's shape is **owner-accepted
  unverified**; the pre-probe generic mapping with the setting sentence stays unless the owner rules otherwise.
- P-10 JSON modes: `json_object` and the flat strict `json_schema` answered 200 on all three with output that parses as
  JSON (`output_parses_as_json=yes`). `gpt-5.2-pro` returned no reasoning item for either (`output_items=message`,
  `reasoning=0`); the other two did. Seeded `json_object` and `json_schema` both `true`.
- P-11 image input: `input_image` at `detail=auto` and `detail=low` answered 200 on all three (`input=28` tokens on both
  detail levels on all three ids). Feeds RESP-07; nothing is seeded from it.
- P-12 message phases (feeds FA-07, read off every buffered and streamed row): `final_answer` on `gpt-5.5-pro` and
  `gpt-5.4-pro` (every message item that carried a `phase`); no `phase` on any message item of `gpt-5.2-pro`. `commentary`
  was never seen. Reading rule: a `final_answer`-only filter applies only if the owner rules one from these values; with no
  ruling no filter applies. Note for the ruling: a filter on `final_answer` alone would return no text for `gpt-5.2-pro`,
  whose messages carry no phase.

### Chat endpoint, control model and optional items (P-14, P-15, P-16, P-17, P-19)

- P-15 (feeds D-10, D-11): each id on `/chat/completions` answered **404** (unbilled), `type=invalid_request_error`,
  `param=model`, `code=null`, with the message "This is not a chat model and thus not supported in the
  v1/chat/completions endpoint. Did you mean to use v1/completions?". No candidate answered 2xx, so no id of the list moves
  by the D-10 rule. Phrase check (D-11 reading rule): "not a chat model" **appears** on all three; "only supported in
  v1/responses" **does not appear** on any (the 2026-10-20 wording was a different one), so by the rule that phrase is not
  mapped on this evidence. The matcher currently carries both phrases.
- P-14 (client-abort billing observation): not run (not approved), so there is no dashboard observation. Owner-accepted
  unverified; the pre-probe "possibly billed" wording stays.
- P-16, P-17, P-19: not run (no control model, no optional item, as approved).

### Observations the transcript supports but no reading rule covers

Put to the owner under `## Owner rulings`.

- A pro id with no seeded row sends `temperature` 0.7 and `top_p` 1.0 (plan 66-11's golden), both of which P-08 shows the
  vendor refuses (only `temperature` 1.00 is accepted). This plan's seeding removes it for the three probed ids; ids not
  probed (`gpt-5-pro`, a future pro id run through the `wire: responses` override) still carry it.
- P-04 shows `gpt-5.2-pro` ending a streamed forced-incomplete call with an `error` event and `response.failed` and no
  usage, where the other two ids ended `incomplete` with usage. The probe supplies one example only (one id, one streamed
  call) and did not record the failure's code or message.
- Absent `usage` on a `completed` body is mapped unflagged (plans 66-05 and 66-07). Every 200 row that completed in this run
  carried usage, so the probe supplies no case of a `completed` body without usage.

## Prices (owner-attested, D-08)

Prices come only from the owner, with a source and a date, entered at the post-probe checkpoint. No agent fetches,
recalls or estimates a price, and the probe does not measure one. Each price is written as a dated copy-paste row
(D-07): the model id, the input, cached-input and output rates with their unit, the service tier the rate applies to
(the owner prices the default tier only), the source the owner read it from and the date it was read. A model with no
owner-attested row stays unpriced and the admission refusal for an unpriced model applies to it.

**None supplied on 2026-12-10.** At the post-probe checkpoint the owner approved the recommendation that no price is
supplied now ("approve recommendations", see `## Owner rulings`, item 3). `gpt-5.5-pro`, `gpt-5.4-pro` and
`gpt-5.2-pro` therefore have no price row: each is refused under a Treasurer ceiling (the unpriced-model admission
refusal) and carries `cost: None` when an adapter is called directly. No figure was supplied, fetched, recalled or
estimated by any agent.

| Model id | Input | Cached input | Output | Unit | Tier | Source (owner) | Date read |
|----------|-------|--------------|--------|------|------|----------------|-----------|
| gpt-5.5-pro | none supplied | none supplied | none supplied | n/a | n/a | none supplied on 2026-12-10 | n/a |
| gpt-5.4-pro | none supplied | none supplied | none supplied | n/a | n/a | none supplied on 2026-12-10 | n/a |
| gpt-5.2-pro | none supplied | none supplied | none supplied | n/a | n/a | none supplied on 2026-12-10 | n/a |

**2026-12-12:** the owner ruled that fail-closed until an operator adds a row satisfies RESP-09 (D-22, see
`### Gap-closure ruling (D-22, 2026-12-12)` under `## Owner rulings`); still none supplied. The three pro ids stay
unpriced, and an operator's own `treasurer.pricing` row keyed by the requested id settles buffered and streamed calls
(plan 66-18, proved on the configuration path by plan 66-21 Task 1).

## Owner rulings

Recorded by plan 66-14's owner checkpoint (Task 2) on 2026-12-10. Nothing below is applied in the plan that records it;
plan 66-15 applies the code-bearing rulings and plan 66-16 the docs ones.

### The owner's reply

On 2026-12-10 the orchestrator presented the 18 items of `## Intake notes` and the checkpoint's 13 rules, with a
recommended answer for each. The owner's reply, verbatim:

> approve recommendations

That reply adopts the orchestrator's recommended answers listed below. These are the recommendations the owner approved,
not answers the owner composed item by item: the owner named no value of their own on any item, and every value below
(1800 s, the three levels, the three ids, the phrases, 32 MiB) is the recommendation's. Where an item says
"owner-accepted unverified", the owner accepted that the probe could not provoke the case and keeps the matching
pre-probe neutral reading.

The owner also accepted the change made in commit `086774b` to
`crates/paladin-llm/tests/golden/reasoning_unset/openai-responses.json` (the Responses request golden no longer carries
the refused `temperature` 0.7 and `top_p` 1.0 for the seeded pro ids).

### The 18 rulings, and which plan applies each

| # | Item | Ruling (the recommendation the owner approved, 2026-12-10) | Applied by | Code? |
|---|------|------------------------------------------------------------|------------|-------|
| 1 | D-02 default timeout | Keep 1800 s. The probe has no long-call evidence (longest call 30.3 s; the long streamed call produced 24 to 44 output tokens), so the value stays documented as not measured by a long call. | 66-15 Task 1 (comment only: "owner kept the placeholder", test name unchanged) | no change to the value |
| 2 | D-14 accepted summary levels | All three: `auto`, `concise`, `detailed` (P-09: each answered 200 buffered and streamed on all three ids). | 66-15 Task 1: `OPENAI_PROBED_SUMMARY_LEVELS` (now empty) becomes `[Auto, Concise, Detailed]`, the YAML-to-wire test for each level, the commented `reasoning_summary` example in `config.example.yml` and the full fixture | **yes** |
| 3 | D-08 prices | None supplied on 2026-12-10. The three seeded pro ids stay unpriced (refused under a Treasurer ceiling; `cost: None` adapter-direct). See `## Prices (owner-attested, D-08)`. | 66-16 (price rows: none; docs say so) | no |
| 4 | Context window and maximum output | Leave unset for all three ids. | 66-15 Task 2 item 4: no change | no |
| 5 | D-10 Responses-only list | Keep all four ids (`gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`, `gpt-5-pro`). | 66-15 Task 2 item 5: no change | no |
| 6 | D-11 chat 404 phrases | Keep both phrases in the matcher. | 66-15 Task 2 item 6: no change | no |
| 7 | D-15 summary refusal | Owner-accepted unverified (no organisation refusal was provoked): keep the generic mapping with the setting sentence. | 66-15 Task 3 item 7: add the ruling and date to the doc comment only | comment only |
| 8 | FA-02 sampling on unprofiled ids | Add a `NotSent` mask for `temperature` and `top_p` on unprofiled Responses-wire ids (P-08: the vendor refused both on all three ids). | 66-15 Task 3 item 8 | **yes** |
| 9 | FA-03 stream line cap | Keep 32 MiB (largest observed `data:` line 4,806 bytes; long-output line sizes unmeasured). | 66-15 Task 3 item 9: keep label, add the ruling to the comment | comment only |
| 10 | FA-07 message phases | Keep returning every message's text; no `final_answer` filter (P-12: `gpt-5.2-pro` messages carry no `phase`, so a filter would return no text for it). | 66-15 Task 3 item 10: add the P-12 citation to the doc comment | comment only |
| 11 | RESP-04 usage on `incomplete` | Confirm the mapping (P-04: usage populated on `incomplete`, buffered on all three, streamed on two). | 66-15 Task 3 item 11: add the P-04 citation | comment only |
| 12 | P-14 billing wording | Owner-accepted unverified (P-14 not run): keep the "possibly billed" wording. | 66-16 docs task | docs wording unchanged |
| 13 | FA-08 cache-write placement | Owner-accepted unverified (`cache_write_tokens` was 0 on every row): keep the unplaced count and its `cache_write` finding. | 66-15 Task 3 item 13: add the P-04 citation to the FA-08 doc comment | comment only |
| 14 | Seed `auto` effort on the three pro rows | **Seed it.** Evidence: P-01 (no effort sent) answered 200 on all three ids, with 27, 18 and 24 reasoning tokens, the same observation the other OpenAI rows seed `auto` from. | **66-15 must apply this; it is not in 66-15-PLAN.md.** See below | **yes** |
| 15 | Absent `usage` on a `completed` body | Keep unflagged (no completed body without usage was seen). | none | no |
| 16 | Default `max_tokens` 1000 against reasoning calls (P-18) | No code change in Phase 66. Open a Phase 67 follow-up. | Recorded: `.planning/todos/pending/2026-12-10-default-max-tokens-1000-vs-pro-tier-reasoning.md` (`resolves_phase: 67`) | no |
| 17 | `gpt-5.2-pro` failed stream (`response.failed`, no usage) | Keep the current mapping: a non-retried `PostSendFailure`, with the possibly-billed detail when usage is absent. | none | no |
| 18 | `sse.rs` bounded-reader items dead in a `deepseek`-only build | **Fix in plan 66-15.** From `deferred-items.md` (found by plan 66-11). | **66-15 must apply this; it is not in 66-15-PLAN.md.** See below | **yes** |

### What plan 66-15 must apply in code

The code-bearing rulings are items 2, 8, 14 and 18. Items 1, 7, 9, 10, 11 and 13 add a ruling or citation to an existing
doc comment and change no behaviour. Items 3, 4, 5, 6, 12, 15, 16 and 17 change nothing in 66-15.

Plan 66-15's own text covers items 1, 2 (Task 1) and 4 to 11 and 13 (Tasks 2 and 3). It does **not** list items 14 or 18,
nor 15 or 17 (those two need no change). Items 14 and 18 are owner rulings and the executor of 66-15 applies them as part
of Task 2 or Task 3, or as an added task, without waiting for another decision:

- **Item 14 (seed `auto` effort).** In `crates/paladin-llm/src/registry/seeded.rs`, add `.with_auto(true)` to the
  `EffortLevels` of `gpt_5_5_pro`, `gpt_5_4_pro` and `gpt_5_2_pro` (the levels stay `medium, high, xhigh`, off stays
  refused), and replace each row's "Auto: not seeded" comment with the P-01 evidence (default call answered 200 with
  27, 18 and 24 reasoning tokens). Extend `openai_pro_seed_matches_the_transcript` in `registry/mod.rs` to pin `auto`.
  The docs tables derive from the seeded rows (`switching_page_tests`, `reasoning_page_tests`), so
  `docs/src/user-guides/switching-providers.md` and `docs/src/user-guides/reasoning-effort.md` (neither is in
  66-15's `files_modified`) must change in the same commit for the drift tests to stay green; the golden for
  `reasoning_unset` and the conformance fixtures need a re-check.
- **Item 18 (`sse.rs` dead code).** In `crates/paladin-llm/src/sse.rs` (not in 66-15's `files_modified`), gate
  `LineTooLong`, `SseLines.max_line_bytes`, `with_max_line_bytes` and `push_checked` with `#[cfg(feature = "openai")]`
  or `cfg_attr(not(feature = "openai"), allow(dead_code))`, the pattern already used on `send_buffered` and `finish`.
  Verify with `cargo clippy -p paladin-llm --all-targets --no-default-features --features deepseek -- -D warnings`
  plus the project gates (no features, `--features vision`, `--all-features`). It adds no public item.

Neither needs a new public item, a new `LlmError` variant or a new `ReasoningSummary` variant (item 2 uses the three
existing levels), so none of the 66-15 prohibitions is touched. Item 8's mask is set in `responses_profile`
(`openai/responses/request.rs`), as 66-15 Task 3 describes.

### Follow-up items

- Item 16: the Phase 67 todo above.
- No ruling needs a new public item, so there is no gap-plan item.

### Gap-closure ruling (D-22, 2026-12-12)

Recorded by gap-closure plan 66-21 (Task 2, `blocking-human` decision) after Task 1 had shown, on the operator's own
path, that a `treasurer.pricing` row keyed by the requested pro id settles a dated served call (commit `ac1b8af`). The
decision asked the owner either to supply dated, sourced prices for the pro ids or to rule that fail-closed until an
operator adds a row satisfies RESP-09 (VERIFICATION `gaps[2]`).

Before ruling, the owner asked whether prices had ever been supplied, for the pro ids or for any other provider. The
repository shows none: the 2026-12-10 record above says "None supplied" (the owner's whole reply then was "approve
recommendations"), and since PRICE-01 (v0.11.0, D-07) the price table ships empty ("No price ships with Paladin"), with
only commented format examples in `config.example.yml` and fixture rows used by the configuration round-trip test.

The owner's reply on 2026-12-12, verbatim:

> fail-closed

The owner named no figure. No agent supplied, fetched, recalled or estimated a price.

---

# Live vendor Responses-wire probe

- date (UTC): 2026-12-10 22:18:56Z
- commit: 4b6daf44
- credential variables found (names only, never values): OPENAI_API_KEY, ANTHROPIC_API_KEY, DEEPSEEK_API_KEY, MOONSHOT_API_KEY, DASHSCOPE_API_KEY, XAI_API_KEY, GEMINI_API_KEY
- planned calls: 105 (ceiling `--max-calls 105`); per-call timeout 1800 s; every `/responses` body carries `store: false`
- response content is never printed: numbers and verdicts only

## gpt-5.5-pro

| item | variant | delivery | HTTP | numbers and verdicts |
|---|---|---|---|---|
| P-01 | baseline, no effort | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=34, total=60, cached=0, cache_write=0, reasoning=27}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=34/512 (within); reasoning_share_pct=79; reasoning_item=yes; encrypted_content_len=2764; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5194; ms=5921 |
| P-02 | output cap 16 | buffered | 200 | status=incomplete; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=2340; summary_len=0; visible_text=no; refusal=no; body_bytes=4445; ms=6821 |
| P-02 | output cap 64 | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=33, total=59, cached=0, cache_write=0, reasoning=26}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=33/64 (within); reasoning_share_pct=78; reasoning_item=yes; encrypted_content_len=2744; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5173; ms=18161 |
| P-03 | reasoning.effort=medium | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=1125; first_delta_ms=3793; max_gap_ms=2667; max_data_line_bytes=4806; terminal_line_bytes=4806; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=58, total=84, cached=0, cache_write=0, reasoning=51}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=58/1024 (within); reasoning_share_pct=87; reasoning_item=yes; encrypted_content_len=2980; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=3873 |
| P-04 | reasoning.effort=medium, forcing incomplete | buffered | 200 | status=incomplete; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=2360; summary_len=0; visible_text=no; refusal=no; body_bytes=4467; ms=3682 |
| P-04 | reasoning.effort=medium, forcing incomplete | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x1, response.output_item.done x1, response.incomplete x1; terminal=response.incomplete; terminal_usage=populated; first_frame_ms=508; first_delta_ms=none; max_gap_ms=2880; max_data_line_bytes=3962; terminal_line_bytes=3962; done_line=no; event_lines=yes; obfuscation=no; summary_text_delta=no; status=incomplete; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=2340; summary_len=0; visible_text=no; refusal=no; ms=3514 |
| P-05 | reasoning.effort=none | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'none' is not supported with the 'gpt-5.5-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code":"unsupported_value"   } }; ms=295 |
| P-05 | reasoning.effort=minimal | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'minimal' is not supported with the 'gpt-5.5-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "unsupported_value"   } }; ms=157 |
| P-05 | reasoning.effort=low | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'low' is not supported with the 'gpt-5.5-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "unsupported_value"   } }; ms=249 |
| P-05 | reasoning.effort=medium | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=32, total=58, cached=0, cache_write=0, reasoning=25}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=32/512 (within); reasoning_share_pct=78; reasoning_item=yes; encrypted_content_len=2724; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5156; ms=4294 |
| P-05 | reasoning.effort=high | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=35, total=61, cached=0, cache_write=0, reasoning=28}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=35/512 (within); reasoning_share_pct=80; reasoning_item=yes; encrypted_content_len=2764; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5194; ms=5432 |
| P-05 | reasoning.effort=xhigh | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=52, total=78, cached=0, cache_write=0, reasoning=45}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=52/512 (within); reasoning_share_pct=86; reasoning_item=yes; encrypted_content_len=2916; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5347; ms=10019 |
| P-05 | reasoning.effort=max | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'max' is not supported with the 'gpt-5.5-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "unsupported_value"   } }; ms=159 |
| P-05 | reasoning.effort=bogus-effort-66 | buffered | 400 | error: {   "error": {     "message": "Invalid value: 'bogus-effort-66'. Supported values are: 'none', 'minimal', 'low', 'medium', 'high', 'xhigh', and 'max'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "invalid_value"   } }; ms=118 |
| P-07 | output cap 15 | buffered | 400 | error: {   "error": {     "message": "Invalid 'max_output_tokens': integer below minimum value. Expected avalue >= 16, but got 15 instead.",     "type": "invalid_request_error",     "param": "max_output_tokens",     "code": "integer_below_min_value"   } }; ms=117 |
| P-07 | output cap 16 | buffered | 200 | status=incomplete; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=2340; summary_len=0; visible_text=no; refusal=no; body_bytes=4445; ms=3928 |
| P-08 | reasoning.effort=medium, temperature=0.00 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'temperature' is not supported with this model.",     "type": "invalid_request_error",     "param": "temperature",     "code": "unsupported_parameter"   } }; ms=174 |
| P-08 | reasoning.effort=medium, temperature=0.50 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'temperature' is not supported with this model.",     "type": "invalid_request_error",     "param": "temperature",     "code": "unsupported_parameter"   } }; ms=152 |
| P-08 | reasoning.effort=medium, temperature=1.00 | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=35, total=61, cached=0, cache_write=0, reasoning=28}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=35/512 (within); reasoning_share_pct=80; reasoning_item=yes; encrypted_content_len=2764; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5196; ms=13557 |
| P-08 | reasoning.effort=medium, temperature=1.01 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'temperature' is not supported with this model.",     "type": "invalid_request_error",     "param": "temperature",     "code": "unsupported_parameter"   } }; ms=233 |
| P-08 | reasoning.effort=medium, top_p=0.50 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'top_p' is not supported with this model.",     "type": "invalid_request_error",     "param": "top_p",     "code": "unsupported_parameter"   } }; ms=198 |
| P-09 | reasoning.effort=medium, reasoning.summary=auto | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=30, total=56, cached=0, cache_write=0, reasoning=23}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=30/1024 (within); reasoning_share_pct=76; reasoning_item=yes; encrypted_content_len=2724; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5163; ms=3939 |
| P-09 | reasoning.effort=medium, reasoning.summary=auto | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=896; first_delta_ms=4180; max_gap_ms=3278; max_data_line_bytes=4556; terminal_line_bytes=4556; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed;served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=31, total=57, cached=0, cache_write=0, reasoning=24}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=31/1024 (within); reasoning_share_pct=77; reasoning_item=yes; encrypted_content_len=2724; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=4340 |
| P-09 | reasoning.effort=medium, reasoning.summary=concise | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=38, total=64, cached=0, cache_write=0, reasoning=31}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=38/1024 (within); reasoning_share_pct=81; reasoning_item=yes; encrypted_content_len=2808; summary_len=27; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5355; ms=4457 |
| P-09 | reasoning.effort=medium, reasoning.summary=concise | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.reasoning_summary_part.added x1, response.reasoning_summary_text.delta x1, response.reasoning_summary_text.done x1, response.reasoning_summary_part.done x1, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=585; first_delta_ms=3371; max_gap_ms=2776; max_data_line_bytes=4787; terminal_line_bytes=4787; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=yes; status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=44, total=70, cached=0, cache_write=0, reasoning=37}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=44/1024 (within); reasoning_share_pct=84;reasoning_item=yes; encrypted_content_len=2892; summary_len=31; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=3520|
| P-09 | reasoning.effort=medium, reasoning.summary=detailed | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=30, total=56, cached=0, cache_write=0, reasoning=23}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=30/1024 (within); reasoning_share_pct=76; reasoning_item=yes; encrypted_content_len=2724; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5163; ms=9691 |
| P-09 | reasoning.effort=medium, reasoning.summary=detailed | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=531; first_delta_ms=3561; max_gap_ms=3030; max_data_line_bytes=4556; terminal_line_bytes=4556; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=31, total=57, cached=0, cache_write=0, reasoning=24}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=31/1024 (within); reasoning_share_pct=77; reasoning_item=yes; encrypted_content_len=2724; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=3670 |
| P-09 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 | buffered | 400 | error: {   "error": {     "message": "Invalid value: 'bogus-summary-66'. Supported values are: 'concise', 'detailed', and 'auto'.",     "type": "invalid_request_error",     "param": "reasoning.summary",     "code": "invalid_value"   } }; ms=124 |
| P-09 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 | streamed | 400 | error: {   "error": {     "message": "Invalid value: 'bogus-summary-66'. Supported values are: 'concise', 'detailed', and 'auto'.",     "type": "invalid_request_error",     "param": "reasoning.summary",     "code": "invalid_value"   } }; ms=94 |
| P-10 | text.format=json_object | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=21, output=45, total=66, cached=0, cache_write=0, reasoning=31}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=45/512 (within); reasoning_share_pct=68; reasoning_item=yes; encrypted_content_len=2872; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5327; ms=9080 |
| P-10 | text.format=json_schema (flat, strict) | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=43, output=57, total=100, cached=0, cache_write=0, reasoning=42}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=57/512 (within); reasoning_share_pct=73; reasoning_item=yes; encrypted_content_len=3000; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5776; ms=9786 |
| P-11 | input_image detail=auto | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=28, output=32, total=60, cached=0, cache_write=0, reasoning=25}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=32/512 (within); reasoning_share_pct=78; reasoning_item=yes; encrypted_content_len=2744; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5174; ms=3947 |
| P-11 | input_image detail=low | buffered | 200 | status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=28, output=31, total=59, cached=0, cache_write=0, reasoning=24}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=31/512 (within); reasoning_share_pct=77; reasoning_item=yes; encrypted_content_len=2724; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5154; ms=4749 |
| P-13 | reasoning.effort=high, long call | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=584; first_delta_ms=7403; max_gap_ms=6814; max_data_line_bytes=4548; terminal_line_bytes=4548; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed; served_model=gpt-5.5-pro-2026-04-23; output_items=reasoning,message; usage{input=26, output=32, total=58, cached=0, cache_write=0, reasoning=25}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=32/8192 (within); reasoning_share_pct=78; reasoning_item=yes; encrypted_content_len=2724; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=7478; exceeded_300s=no |
| P-15 | the same id on /chat/completions | chat endpoint | 404 | error: {   "error": {     "message": "This is not a chat model and thus not supported in the v1/chat/completions endpoint. Did you mean to use v1/completions?",     "type": "invalid_request_error",     "param": "model",     "code":null   } }; ms=242 |

P-12 (derived from `gpt-5.5-pro`'s rows): message phase values seen: final_answer

## gpt-5.4-pro

| item | variant | delivery | HTTP | numbers and verdicts |
|---|---|---|---|---|
| P-01 | baseline, no effort | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=25, total=51, cached=0, cache_write=0, reasoning=18}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=25/512 (within); reasoning_share_pct=72; reasoning_item=yes; encrypted_content_len=2660; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5092; ms=7293 |
| P-02 | output cap 16 | buffered | 200 | status=incomplete; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=2340; summary_len=0; visible_text=no; refusal=no; body_bytes=4447; ms=30275 |
| P-02 | output cap 64 | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=24, total=50, cached=0, cache_write=0, reasoning=17}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=24/64 (within); reasoning_share_pct=70; reasoning_item=yes; encrypted_content_len=2636; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5067; ms=5551 |
| P-03 | reasoning.effort=medium | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=508; first_delta_ms=11136; max_gap_ms=10628; max_data_line_bytes=4486; terminal_line_bytes=4486; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=26, total=52, cached=0, cache_write=0, reasoning=19}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=26/1024 (within); reasoning_share_pct=73; reasoning_item=yes; encrypted_content_len=2660; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=11294 |
| P-04 | reasoning.effort=medium, forcing incomplete | buffered | 200 | status=incomplete; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=2340; summary_len=0; visible_text=no; refusal=no; body_bytes=4447; ms=8965 |
| P-04 | reasoning.effort=medium, forcing incomplete | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x1, response.output_item.done x1, response.incomplete x1; terminal=response.incomplete; terminal_usage=populated; first_frame_ms=1008; first_delta_ms=none; max_gap_ms=9654; max_data_line_bytes=3962; terminal_line_bytes=3962; done_line=no; event_lines=yes; obfuscation=no; summary_text_delta=no; status=incomplete; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16,total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=2340; summary_len=0; visible_text=no; refusal=no; ms=10751 |
| P-05 | reasoning.effort=none | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'none' is not supported with the 'gpt-5.4-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code":"unsupported_value"   } }; ms=191 |
| P-05 | reasoning.effort=minimal | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'minimal' is not supported with the 'gpt-5.4-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "unsupported_value"   } }; ms=201 |
| P-05 | reasoning.effort=low | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'low' is not supported with the 'gpt-5.4-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "unsupported_value"   } }; ms=145 |
| P-05 | reasoning.effort=medium | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=37, total=63, cached=0, cache_write=0, reasoning=30}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=37/512 (within); reasoning_share_pct=81; reasoning_item=yes; encrypted_content_len=2724; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5156; ms=10093 |
| P-05 | reasoning.effort=high | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=25, total=51, cached=0, cache_write=0, reasoning=18}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=25/512 (within); reasoning_share_pct=72; reasoning_item=yes; encrypted_content_len=2660; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5090; ms=14435 |
| P-05 | reasoning.effort=xhigh | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=43, total=69, cached=0, cache_write=0, reasoning=36}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=43/512 (within); reasoning_share_pct=83; reasoning_item=yes; encrypted_content_len=2808; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5239; ms=21083 |
| P-05 | reasoning.effort=max | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'max' is not supported with the 'gpt-5.4-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "unsupported_value"   } }; ms=160 |
| P-05 | reasoning.effort=bogus-effort-66 | buffered | 400 | error: {   "error": {     "message": "Invalid value: 'bogus-effort-66'. Supported values are: 'none', 'minimal', 'low', 'medium', 'high', 'xhigh', and 'max'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "invalid_value"   } }; ms=86 |
| P-07 | output cap 15 | buffered | 400 | error: {   "error": {     "message": "Invalid 'max_output_tokens': integer below minimum value. Expected avalue >= 16, but got 15 instead.",     "type": "invalid_request_error",     "param": "max_output_tokens",     "code": "integer_below_min_value"   } }; ms=98 |
| P-07 | output cap 16 | buffered | 200 | status=incomplete; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=2360; summary_len=0; visible_text=no; refusal=no; body_bytes=4467; ms=11989 |
| P-08 | reasoning.effort=medium, temperature=0.00 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'temperature' is not supported with this model.",     "type": "invalid_request_error",     "param": "temperature",     "code": "unsupported_parameter"   } }; ms=163 |
| P-08 | reasoning.effort=medium, temperature=0.50 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'temperature' is not supported with this model.",     "type": "invalid_request_error",     "param": "temperature",     "code": "unsupported_parameter"   } }; ms=209 |
| P-08 | reasoning.effort=medium, temperature=1.00 | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=40, total=66, cached=0, cache_write=0, reasoning=33}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=40/512 (within); reasoning_share_pct=82; reasoning_item=yes; encrypted_content_len=2788; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5220; ms=7767 |
| P-08 | reasoning.effort=medium, temperature=1.01 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'temperature' is not supported with this model.",     "type": "invalid_request_error",     "param": "temperature",     "code": "unsupported_parameter"   } }; ms=322 |
| P-08 | reasoning.effort=medium, top_p=0.50 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'top_p' is not supported with this model.",     "type": "invalid_request_error",     "param": "top_p",     "code": "unsupported_parameter"   } }; ms=186 |
| P-09 | reasoning.effort=medium, reasoning.summary=auto | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=24, total=50, cached=0, cache_write=0, reasoning=17}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=24/1024 (within); reasoning_share_pct=70; reasoning_item=yes; encrypted_content_len=2636; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5075; ms=5988 |
| P-09 | reasoning.effort=medium, reasoning.summary=auto | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=558; first_delta_ms=8160; max_gap_ms=7600; max_data_line_bytes=4492; terminal_line_bytes=4492; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed;served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=25, total=51, cached=0, cache_write=0, reasoning=18}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=25/1024 (within); reasoning_share_pct=72; reasoning_item=yes; encrypted_content_len=2660; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=8291 |
| P-09 | reasoning.effort=medium, reasoning.summary=concise | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=26, total=52, cached=0, cache_write=0, reasoning=19}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=26/1024 (within); reasoning_share_pct=73; reasoning_item=yes; encrypted_content_len=2660; summary_len=37; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5217; ms=13790 |
| P-09 | reasoning.effort=medium, reasoning.summary=concise | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.reasoning_summary_part.added x1, response.reasoning_summary_text.delta x1, response.reasoning_summary_text.done x1, response.reasoning_summary_part.done x1, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=518; first_delta_ms=7538; max_gap_ms=7009; max_data_line_bytes=4535; terminal_line_bytes=4535; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=yes; status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=24, total=50, cached=0, cache_write=0, reasoning=17}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=24/1024 (within); reasoning_share_pct=70;reasoning_item=yes; encrypted_content_len=2636; summary_len=35; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=7665|
| P-09 | reasoning.effort=medium, reasoning.summary=detailed | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=26, total=52, cached=0, cache_write=0, reasoning=19}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=26/1024 (within); reasoning_share_pct=73; reasoning_item=yes; encrypted_content_len=2660; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5099; ms=6330 |
| P-09 | reasoning.effort=medium, reasoning.summary=detailed | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=544; first_delta_ms=7319; max_gap_ms=6772; max_data_line_bytes=4492; terminal_line_bytes=4492; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=25, total=51, cached=0, cache_write=0, reasoning=18}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=25/1024 (within); reasoning_share_pct=72; reasoning_item=yes; encrypted_content_len=2660; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=7508 |
| P-09 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 | buffered | 400 | error: {   "error": {     "message": "Invalid value: 'bogus-summary-66'. Supported values are: 'concise', 'detailed', and 'auto'.",     "type": "invalid_request_error",     "param": "reasoning.summary",     "code": "invalid_value"   } }; ms=109 |
| P-09 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 | streamed | 400 | error: {   "error": {     "message": "Invalid value: 'bogus-summary-66'. Supported values are: 'concise', 'detailed', and 'auto'.",     "type": "invalid_request_error",     "param": "reasoning.summary",     "code": "invalid_value"   } }; ms=109 |
| P-10 | text.format=json_object | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=21, output=32, total=53, cached=0, cache_write=0, reasoning=18}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=32/512 (within); reasoning_share_pct=56; reasoning_item=yes; encrypted_content_len=2700; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5157; ms=20876 |
| P-10 | text.format=json_schema (flat, strict) | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=43, output=36, total=79, cached=0, cache_write=0, reasoning=21}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=36/512 (within); reasoning_share_pct=58; reasoning_item=yes; encrypted_content_len=2744; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5521; ms=23378 |
| P-11 | input_image detail=auto | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=28, output=26, total=54, cached=0, cache_write=0, reasoning=19}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=26/512 (within); reasoning_share_pct=73; reasoning_item=yes; encrypted_content_len=2660; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5092; ms=11095 |
| P-11 | input_image detail=low | buffered | 200 | status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=28, output=26, total=54, cached=0, cache_write=0, reasoning=19}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=26/512 (within); reasoning_share_pct=73; reasoning_item=yes; encrypted_content_len=2660; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; body_bytes=5092; ms=7685 |
| P-13 | reasoning.effort=high, long call | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=663; first_delta_ms=6274; max_gap_ms=5605; max_data_line_bytes=4652; terminal_line_bytes=4652; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed; served_model=gpt-5.4-pro-2026-03-05; output_items=reasoning,message; usage{input=26, output=44, total=70, cached=0, cache_write=0, reasoning=37}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=44/8192 (within); reasoning_share_pct=84; reasoning_item=yes; encrypted_content_len=2828; summary_len=0; visible_text=yes; refusal=no; phase=final_answer; output_parses_as_json=yes; ms=6411; exceeded_300s=no |
| P-15 | the same id on /chat/completions | chat endpoint | 404 | error: {   "error": {     "message": "This is not a chat model and thus not supported in the v1/chat/completions endpoint. Did you mean to use v1/completions?",     "type": "invalid_request_error",     "param": "model",     "code":null   } }; ms=256 |

P-12 (derived from `gpt-5.4-pro`'s rows): message phase values seen: final_answer

## gpt-5.2-pro

| item | variant | delivery | HTTP | numbers and verdicts |
|---|---|---|---|---|
| P-01 | baseline, no effort | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=31, total=57, cached=0, cache_write=0, reasoning=24}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=31/512 (within); reasoning_share_pct=77; reasoning_item=yes; encrypted_content_len=1892; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4293; ms=5080 |
| P-02 | output cap 16 | buffered | 200 | status=incomplete; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=1508; summary_len=0; visible_text=no; refusal=no; body_bytes=3615; ms=9126 |
| P-02 | output cap 64 | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=24, total=50, cached=0, cache_write=0, reasoning=17}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=24/64 (within); reasoning_share_pct=70; reasoning_item=yes; encrypted_content_len=1848; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4248; ms=4616 |
| P-03 | reasoning.effort=medium | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=602; first_delta_ms=5165; max_gap_ms=4562; max_data_line_bytes=3651; terminal_line_bytes=3651; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=23, total=49, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=23/1024 (within); reasoning_share_pct=69; reasoning_item=yes; encrypted_content_len=1848; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; ms=5288 |
| P-04 | reasoning.effort=medium, forcing incomplete | buffered | 200 | status=incomplete; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=1848; summary_len=0; visible_text=no; refusal=no; body_bytes=3955; ms=8698 |
| P-04 | reasoning.effort=medium, forcing incomplete | streamed | 200 | event_types=response.created x1, response.in_progress x1, error x1, response.failed x1; terminal=error; terminal_usage=n/a; first_frame_ms=577; first_delta_ms=none; max_gap_ms=5733; max_data_line_bytes=1530; terminal_line_bytes=362; done_line=no; event_lines=yes; obfuscation=no; summary_text_delta=no; frames_after_terminal=1; ms=6310 |
| P-05 | reasoning.effort=none | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'none' is not supported with the 'gpt-5.2-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code":"unsupported_value"   } }; ms=205 |
| P-05 | reasoning.effort=minimal | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'minimal' is not supported with the 'gpt-5.2-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "unsupported_value"   } }; ms=217 |
| P-05 | reasoning.effort=low | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'low' is not supported with the 'gpt-5.2-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "unsupported_value"   } }; ms=167 |
| P-05 | reasoning.effort=medium | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=24, total=50, cached=0, cache_write=0, reasoning=17}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=24/512 (within); reasoning_share_pct=70; reasoning_item=yes; encrypted_content_len=1848; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4249; ms=5143 |
| P-05 | reasoning.effort=high | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=35, total=61, cached=0, cache_write=0, reasoning=28}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=35/512 (within); reasoning_share_pct=80; reasoning_item=yes; encrypted_content_len=1912; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4311; ms=5221 |
| P-05 | reasoning.effort=xhigh | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=26, total=52, cached=0, cache_write=0, reasoning=19}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=26/512 (within); reasoning_share_pct=73; reasoning_item=yes; encrypted_content_len=1868; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4268; ms=7499 |
| P-05 | reasoning.effort=max | buffered | 400 | error: {   "error": {     "message": "Unsupported value: 'max' is not supported with the 'gpt-5.2-pro' model. Supported values are: 'medium', 'high', and 'xhigh'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "unsupported_value"   } }; ms=178 |
| P-05 | reasoning.effort=bogus-effort-66 | buffered | 400 | error: {   "error": {     "message": "Invalid value: 'bogus-effort-66'. Supported values are: 'none', 'minimal', 'low', 'medium', 'high', 'xhigh', and 'max'.",     "type": "invalid_request_error",     "param": "reasoning.effort",     "code": "invalid_value"   } }; ms=97 |
| P-07 | output cap 15 | buffered | 400 | error: {   "error": {     "message": "Invalid 'max_output_tokens': integer below minimum value. Expected avalue >= 16, but got 15 instead.",     "type": "invalid_request_error",     "param": "max_output_tokens",     "code": "integer_below_min_value"   } }; ms=102 |
| P-07 | output cap 16 | buffered | 200 | status=incomplete; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning; incomplete_reason=max_output_tokens; usage{input=26, output=16, total=42, cached=0, cache_write=0, reasoning=16}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=16/16 (within); reasoning_share_pct=100; reasoning_item=yes; encrypted_content_len=1528; summary_len=0; visible_text=no; refusal=no; body_bytes=3635; ms=7374 |
| P-08 | reasoning.effort=medium, temperature=0.00 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'temperature' is not supported with this model.",     "type": "invalid_request_error",     "param": "temperature",     "code": "unsupported_parameter"   } }; ms=204 |
| P-08 | reasoning.effort=medium, temperature=0.50 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'temperature' is not supported with this model.",     "type": "invalid_request_error",     "param": "temperature",     "code": "unsupported_parameter"   } }; ms=158 |
| P-08 | reasoning.effort=medium, temperature=1.00 | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=24, total=50, cached=0, cache_write=0, reasoning=17}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=24/512 (within); reasoning_share_pct=70; reasoning_item=yes; encrypted_content_len=1848; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4249; ms=4817 |
| P-08 | reasoning.effort=medium, temperature=1.01 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'temperature' is not supported with this model.",     "type": "invalid_request_error",     "param": "temperature",     "code": "unsupported_parameter"   } }; ms=161 |
| P-08 | reasoning.effort=medium, top_p=0.50 | buffered | 400 | error: {   "error": {     "message": "Unsupported parameter: 'top_p' is not supported with this model.",     "type": "invalid_request_error",     "param": "top_p",     "code": "unsupported_parameter"   } }; ms=165 |
| P-09 | reasoning.effort=medium, reasoning.summary=auto | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=35, total=61, cached=0, cache_write=0, reasoning=28}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=35/1024 (within); reasoning_share_pct=80; reasoning_item=yes; encrypted_content_len=1932; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4340; ms=6033 |
| P-09 | reasoning.effort=medium, reasoning.summary=auto | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=538; first_delta_ms=4834; max_gap_ms=4292; max_data_line_bytes=3721; terminal_line_bytes=3721; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed;served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=35, total=61, cached=0, cache_write=0, reasoning=28}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=35/1024 (within); reasoning_share_pct=80; reasoning_item=yes; encrypted_content_len=1912; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; ms=4942 |
| P-09 | reasoning.effort=medium, reasoning.summary=concise | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=33, total=59, cached=0, cache_write=0, reasoning=26}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=33/1024 (within); reasoning_share_pct=78; reasoning_item=yes; encrypted_content_len=1912; summary_len=23; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4424; ms=5124 |
| P-09 | reasoning.effort=medium, reasoning.summary=concise | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.reasoning_summary_part.added x1, response.reasoning_summary_text.delta x1, response.reasoning_summary_text.done x1, response.reasoning_summary_part.done x1, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=1035; first_delta_ms=5219; max_gap_ms=4183; max_data_line_bytes=3834; terminal_line_bytes=3834; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=yes; status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=38, total=64, cached=0, cache_write=0, reasoning=31}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=38/1024 (within); reasoning_share_pct=81; reasoning_item=yes; encrypted_content_len=1956; summary_len=37; visible_text=yes; refusal=no; output_parses_as_json=yes; ms=5271 |
| P-09 | reasoning.effort=medium, reasoning.summary=detailed | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=32, total=58, cached=0, cache_write=0, reasoning=25}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=32/1024 (within); reasoning_share_pct=78; reasoning_item=yes; encrypted_content_len=1892; summary_len=433; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4827; ms=7293 |
| P-09 | reasoning.effort=medium, reasoning.summary=detailed | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.reasoning_summary_part.added x1, response.reasoning_summary_text.delta x55, response.reasoning_summary_text.done x1, response.reasoning_summary_part.done x1, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=600; first_delta_ms=5261; max_gap_ms=4657; max_data_line_bytes=3980; terminal_line_bytes=3980; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=yes; status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=31, total=57, cached=0, cache_write=0, reasoning=24}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=31/1024 (within); reasoning_share_pct=77; reasoning_item=yes; encrypted_content_len=1892; summary_len=244; visible_text=yes; refusal=no; output_parses_as_json=yes; ms=6597 |
| P-09 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 | buffered | 400 | error: {   "error": {     "message": "Invalid value: 'bogus-summary-66'. Supported values are: 'concise', 'detailed', and 'auto'.",     "type": "invalid_request_error",     "param": "reasoning.summary",     "code": "invalid_value"   } }; ms=109 |
| P-09 | reasoning.effort=medium, reasoning.summary=bogus-summary-66 | streamed | 400 | error: {   "error": {     "message": "Invalid value: 'bogus-summary-66'. Supported values are: 'concise', 'detailed', and 'auto'.",     "type": "invalid_request_error",     "param": "reasoning.summary",     "code": "invalid_value"   } }; ms=110 |
| P-10 | text.format=json_object | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=message; usage{input=21, output=12, total=33, cached=0, cache_write=0, reasoning=0}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=12/512 (within); reasoning_share_pct=0; reasoning_item=no; encrypted_content_len=0; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=2244; ms=5705 |
| P-10 | text.format=json_schema (flat, strict) | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=message; usage{input=43, output=13, total=56, cached=0, cache_write=0, reasoning=0}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=13/512 (within); reasoning_share_pct=0; reasoning_item=no; encrypted_content_len=0; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=2564; ms=5069 |
| P-11 | input_image detail=auto | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=28, output=36, total=64, cached=0, cache_write=0, reasoning=29}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=36/512 (within); reasoning_share_pct=80; reasoning_item=yes; encrypted_content_len=1932; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4333; ms=5773 |
| P-11 | input_image detail=low | buffered | 200 | status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=28, output=25, total=53, cached=0, cache_write=0, reasoning=18}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=25/512 (within); reasoning_share_pct=72; reasoning_item=yes; encrypted_content_len=1868; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; body_bytes=4269; ms=5016 |
| P-13 | reasoning.effort=high, long call | streamed | 200 | event_types=response.created x1, response.in_progress x1, response.output_item.added x2, response.output_item.done x2, response.content_part.added x1, response.output_text.delta x1, response.output_text.done x1, response.content_part.done x1, response.completed x1; terminal=response.completed; terminal_usage=populated; first_frame_ms=511; first_delta_ms=4879; max_gap_ms=4366; max_data_line_bytes=3649; terminal_line_bytes=3649; done_line=no; event_lines=yes; obfuscation=yes; summary_text_delta=no; status=completed; served_model=gpt-5.2-pro-2025-12-11; output_items=reasoning,message; usage{input=26, output=24, total=50, cached=0, cache_write=0, reasoning=17}; total_minus_input_output=0; total_minus_input_cache_write_output=0; output_tokens_vs_cap=24/8192 (within); reasoning_share_pct=70; reasoning_item=yes; encrypted_content_len=1848; summary_len=0; visible_text=yes; refusal=no; output_parses_as_json=yes; ms=5012; exceeded_300s=no |
| P-15 | the same id on /chat/completions | chat endpoint | 404 | error: {   "error": {     "message": "This is not a chat model and thus not supported in the v1/chat/completions endpoint. Did you mean to use v1/completions?",     "type": "invalid_request_error",     "param": "model",     "code":null   } }; ms=214 |

P-12 (derived from `gpt-5.2-pro`'s rows): message phase values seen: none

---

105 of 105 planned calls completed an HTTP exchange
