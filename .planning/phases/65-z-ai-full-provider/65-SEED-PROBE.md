# 65-SEED-PROBE: operator live seed probe for Z.ai (Phase 65, ZAI-05, ADR-0061)

Plan 65-03 created this file as a template, plan 65-09 (the operator gate) recorded the plan, the owner's approvals and
the live run, and plan 65-10 curated it: the Provenance, Scrub check and Intake notes sections are filled, and the
scrubbed `--probe` and `--usage` transcript follows the `---` rule verbatim. The `--effort` transcript is in the sibling
`65-EFFORT-PROBE.md`, in the same shape. No model row, measured value or transcript may be written into either file from
any other source.

This file is the sole seed source for plan 65-10, which seeds the Z.ai registry rows and the stop cap. Anything that is
not in the transcript below the `---` rule must be left out: `docs.z.ai`, research notes and memory are context only and
are never a seed source. A value the probe did not observe is left unseeded or recorded as "owner-accepted unverified",
never filled from documentation. The header below is the operator's and Claude's curation of the transcript; the
transcript follows the `---` rule verbatim, after the scrub.

## Provenance

- Who ran it: the owner, on the owner's own machine, where `ZAI_API_KEY` resolves; no assistant ran it and no key was
  used in the planning sandbox (65-09-SUMMARY.md "Owner approvals" and "Probe outcome"). The owner reported, verbatim,
  on 2026-12-09: "probe done: ~/paladin-probe/65-zai-raw-transcript.md, all exits 0". The runner's stderr was not
  reported separately; the exit statuses are as the owner reported them.
- Credential variable: names only, as printed on each run's credential-variables line: `ZAI_API_KEY`. Every other
  provider section printed `SKIPPED` (its variable was not set).
- Runs, in the order they were made. Each has its own `# Live vendor ... probe` heading. The `--probe` and `--usage`
  transcripts are concatenated below the `---` rule in this file; the `--effort` transcript is in `65-EFFORT-PROBE.md`:
  - Run 1, `--probe`: `date (UTC): 2026-12-09 21:44:57Z`, `commit: c2b4ad11`. Exit status 0 (owner's report).
  - Run 2, `--usage`: `date (UTC): 2026-12-09 21:52:15Z`, `commit: c2b4ad11`. Exit status 0 (owner's report).
  - Run 3, `--effort`: `date (UTC): 2026-12-09 21:55:19Z`, `commit: c2b4ad11`. Exit status 0 (owner's report). Its
    transcript is in `65-EFFORT-PROBE.md`.
  - Commit-line rule from `## Planned runs`: `c2b4ad11` is a `.planning/`-only descendant of the code tree `3cf2364`
    (`git merge-base --is-ancestor 3cf2364 c2b4ad1` is true and `git diff --stat 3cf2364 c2b4ad1` lists only
    `65-SEED-PROBE.md`), verified in 65-09-SUMMARY.md, so the probe ran the code tree the plan recorded.
- Retry notes: none. No candidate lost a probe row to a client-side transport failure: every one of the 75 `--probe`
  rows, the 5 `--usage` rows and the 60 `--effort` rows carries a vendor answer (HTTP 200 or a vendor 400), and none is
  an `UNREACHABLE` row.
- The raw transcript: `~/paladin-probe/65-zai-raw-transcript.md` on the owner's machine (untracked, outside the
  repository), with a session copy outside the repository that plan 65-10 read. It is not in the tree and was never
  committed or copied into it unscrubbed.
- The transcript part of this file and the transcript part of `65-EFFORT-PROBE.md` together are byte-identical to the
  session copy of the raw file after the scrub: this file's transcript is lines 1-235 of the copy, the effort file's is
  lines 236-392, and a `diff` of their concatenation against the copy was empty (see `## Scrub check`).
- Not in the transcript, so not seeded: the models listing carries only `created`, `object` and `owned_by` for each id,
  so no context window and no maximum output is evidenced for any model (see `## Intake notes`).

## Planned runs

Filled by plan 65-09 from the harness's `--dry-run` output, before any key is read. Produced with `env -u
ZAI_API_KEY`: no key was present and no network call was made. Nothing in this section is a measurement; every number
below is a planned call count or a cap read from the harness constants.

- Date: 2026-12-09.
- Commit: the code tree the probe runs at is `3cf2364` (`git rev-parse --short HEAD` at the time of the dry-runs; full
  hash `3cf2364c1dd42741f2644564a51ad7ef7f3e17b6`). The harness prints `commit:` from `git rev-parse --short HEAD` at run
  time, so the transcript will name whatever HEAD the operator has checked out. Plan 65-09's own documentation commits
  (this section and `## Owner approvals`) only touch `.planning/`, so they move HEAD without changing a line of code the
  probe runs. The operator must run from a checkout whose `git diff --stat 3cf2364 HEAD` lists `.planning/` paths only,
  and the transcript's `commit:` line is read against that rule, not as a string equal to `3cf2364`.
- Mode: three modes, each run separately against the same candidate set (the commands are key-free; `ZAI_API_KEY` is set
  only in the operator's shell, and the run needs no other credential: providers whose key is unset print `SKIPPED`).
  Every command starts from the repository root and uses the example's full feature list
  `openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible`.
  - `--probe`: `cargo run -p paladin-llm --example live_vendor_smoke --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- --probe --models z.ai=glm-5.4,glm-5.3,glm-5.2,glm-5.1,glm-5`
  - `--usage`: `cargo run -p paladin-llm --example live_vendor_smoke --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- --usage --models z.ai=glm-5.4,glm-5.3,glm-5.2,glm-5.1,glm-5`
  - `--effort`: `cargo run -p paladin-llm --example live_vendor_smoke --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- --effort --models z.ai=glm-5.4,glm-5.3,glm-5.2,glm-5.1,glm-5`
  - Each dry-run used the same command with `--dry-run` appended after the mode flag.
- Candidate ids (proposed, the owner may change them): `glm-5.4`, `glm-5.3`, `glm-5.2`, `glm-5.1`, `glm-5`. The harness
  adds the adapter's curated defaults (`ZAI_FALLBACK_MODELS` = `glm-5.3`, `glm-5.2`, `glm-5.1`, `glm-5`) to `--probe` and
  `--usage` itself, so `glm-5.4` is the one id the owner adds. `--effort` probes only the ids passed with `--models`
  (no curated defaults), so with no `--models` it plans no call. `glm-5.4` is a candidate to measure, not a seed:
  whether it is serving on the owner's account is unmeasured (research A6).

### Planned call counts

Chat calls are billed `POST .../chat/completions` requests. The harness has no retry, so each planned call is one
request. `--probe` also makes one `GET .../models` listing request per run, which carries no output tokens and is not
counted in the call totals below.

| Mode | Calls per candidate | Output cap per call | Max output tokens per candidate | Calls, 5 candidates | Calls, 4 default candidates |
|------|---------------------|---------------------|----------------------------------|---------------------|------------------------------|
| `--probe` | 15 | 256 (row 13, `max_tokens=64`, caps at 64) | 14 x 256 + 64 = 3,648 | 75 | 60 |
| `--usage` | 1 | 1,024 | 1,024 | 5 | 4 |
| `--effort` | 12 | 2,048 | 12 x 2,048 = 24,576 | 60 | 48 |
| Total | 28 | - | 29,248 | **140** | **112** |

- Maximum output tokens over the run, as caps, not expectations: 5 candidates 5 x 29,248 = 146,240; 4 default candidates
  4 x 29,248 = 116,992. Per mode, 5 candidates: `--probe` 18,240, `--usage` 5,120, `--effort` 122,880. The `--effort`
  mode is 84 percent of the output-token ceiling. A reasoning model may spend a call's whole cap on reasoning; whether the
  cap includes reasoning tokens on this vendor is unmeasured.
- Input tokens per call are a prompt of a few dozen tokens ("Reply with the single word: ping", the stop prompt, the
  arithmetic prompt), so the planned spend is dominated by output.
- Price: no z.ai per-token price is recorded anywhere in this repository, so none is stated here. The currency cost is
  owner-supplied: the owner reads the rate for each candidate (and whether the key is on a Coding Plan, which may bill
  by quota rather than per token) from the z.ai console and multiplies by the caps above.
- Wall time: each call has a 120 s client timeout, so the worst case is 140 x 120 s; a normal run is far shorter.
- Alternative, no `glm-5.4` (the four curated defaults only): `--probe` and `--usage` without `--models`; `--effort
  --models z.ai=glm-5.3,glm-5.2,glm-5.1,glm-5`. Planned calls 60 + 4 + 48 = 112 (dry-run counts above).
- Alternative, `glm-5.4` only (the research suggestion for the effort mode): `--models z.ai=glm-5.4` still plans the four
  curated defaults for `--probe` and `--usage`, because the harness adds them; only `--effort` is limited to `glm-5.4`
  (12 calls). A reduced list for `--probe` and `--usage` is therefore not expressible with `--models` alone, and a
  reduced plan is re-planned with `--dry-run` before it is approved.

### Dry-run output

The Z.ai section of each dry-run, verbatim (the `## Z.ai` and `###` headings are inside the fences). Each table is "run
once per candidate model"; the candidates are listed above it. The `--probe` list contains `stop sequences: 2` (row 10)
and `stop sequences: 4` (row 11) for every candidate.

`--probe --dry-run`:

```text
## Z.ai

- base URL: `https://api.z.ai/api/paas/v4`
- chat endpoint: `POST https://api.z.ai/api/paas/v4/chat/completions`; credential header `Authorization` (name only, value never printed)
- models endpoint: `GET https://api.z.ai/api/paas/v4/models`
- declared temperature range: 0..1
- every call carries `max_tokens` = 256 and a 120 s timeout; redirects are never followed
- credential variables required: `ZAI_API_KEY`

### Candidate models

- `glm-5.3`
- `glm-5.2`
- `glm-5.1`
- `glm-5`
- `glm-5.4`

### Ordered probe list (run once per candidate model)

| # | probe | body extras | applicability |
|---|-------|-------------|---------------|
| 1 | default parameters | - | planned |
| 2 | temperature=0.00 (declared low end) | - | planned |
| 3 | temperature=1.00 (declared high end) | - | planned |
| 4 | temperature=0.50 (mid-range) | - | planned |
| 5 | temperature=1.01 (just outside the high end) | - | planned |
| 6 | top_p=0.5 | - | planned |
| 7 | frequency_penalty=0.5 | - | planned |
| 8 | presence_penalty=0.5 | - | planned |
| 9 | stop sequences: 1 | - | planned |
| 10 | stop sequences: 2 | - | planned |
| 11 | stop sequences: 4 | - | planned |
| 12 | stop sequences: 5 | - | planned |
| 13 | max_tokens=64 | - | planned |
| 14 | json_object mode (response_format json_object; prompt names JSON) | - | planned |
| 15 | json_schema mode (response_format json_schema; prompt names JSON) | - | planned |

```

`--usage --dry-run`:

```text
## Z.ai

- base URL: `https://api.z.ai/api/paas/v4`
- chat endpoint: `POST https://api.z.ai/api/paas/v4/chat/completions`; credential header `Authorization` (name only, value never printed)
- every call carries `max_tokens` = 1024, a 120 s timeout, no body extras and no sampling parameters; redirects are never followed
- credential variables required: `ZAI_API_KEY`

### Planned usage calls

- `glm-5.3`: 1 call
- `glm-5.4`: 1 call
- `glm-5.2`: 1 call
- `glm-5.1`: 1 call
- `glm-5`: 1 call

```

`--effort --dry-run`:

```text
## Z.ai

- base URL: `https://api.z.ai/api/paas/v4`
- chat endpoint: `POST https://api.z.ai/api/paas/v4/chat/completions`; credential header `Authorization` (name only, value never printed)
- every call carries `max_tokens` = 2048, a 120 s timeout, no acceptance extra; redirects are never followed
- credential variables required: `ZAI_API_KEY`

### Candidate models

- `glm-5.4`: 12 calls
- `glm-5.3`: 12 calls
- `glm-5.2`: 12 calls
- `glm-5.1`: 12 calls
- `glm-5`: 12 calls

### Planned calls (run once per candidate model)

| # | form | value | role | body extras |
|---|------|-------|------|-------------|
| 1 | default | - | Default | - |
| 2 | top_level_effort | minimal | Level | `{"reasoning_effort":"minimal"}` |
| 3 | top_level_effort | low | Level | `{"reasoning_effort":"low"}` |
| 4 | top_level_effort | medium | Level | `{"reasoning_effort":"medium"}` |
| 5 | top_level_effort | high | Level | `{"reasoning_effort":"high"}` |
| 6 | top_level_effort | xhigh | Level | `{"reasoning_effort":"xhigh"}` |
| 7 | top_level_effort | max | Level | `{"reasoning_effort":"max"}` |
| 8 | thinking_object | off | Off | `{"thinking":{"type":"disabled"}}` |
| 9 | thinking_object | auto | Auto | `{"thinking":{"type":"enabled"}}` |
| 10 | top_level_effort | bogus-effort-51 | Invalid | `{"reasoning_effort":"bogus-effort-51"}` |
| 11 | thinking_object | bogus-effort-51 | Invalid | `{"thinking":{"type":"bogus-effort-51"}}` |
| 12 | top_level_effort | high+temperature=0.5 | Sampling | `{"reasoning_effort":"high","temperature":0.5}` |

```

## Owner approvals

Filled by plan 65-09. No live run starts before every line below is filled by the owner's own words.

Owner's reply, verbatim, dated 2026-12-09: "Approved". It was given in response to the orchestrator's recommendation
(option `approve-as-planned`), which the reply therefore adopts in full. The four terms below are that recommendation as
adopted; the owner's own words are the single word quoted above, and nothing in the terms is an owner quotation beyond it.

- Option chosen: approve-as-planned (not `reduce-scope`, not `defer-gate`).
- Spend ceiling: 140 chat calls and 146,240 output tokens, being the planned totals of `## Planned runs` (`--probe` 75,
  `--usage` 5, `--effort` 60), plus the one `GET .../models` listing request each `--probe` run makes, which carries no
  output tokens. Currency ceiling: no currency ceiling stated by the owner. The owner reads the per-token rate (or the
  Coding Plan quota) from the z.ai console.
- Candidate list: all 5 ids, `glm-5.4`, `glm-5.3`, `glm-5.2`, `glm-5.1`, `glm-5`. Unchanged from the Task 1 dry-run, so
  the call counts in `## Planned runs` stand and Task 1 was not re-run.
- Quota-capture method: option (a), none. No quota-provoking call is made. The 65-05 `ZAI_QUOTA_CODES` mapping stays
  labelled "inferred from documentation, unit-tested against scripted bodies" (owner-accepted unverified, precedent R-2).
  The harness still records any quota-shaped rejection that happens to occur in the planned calls.
- Who runs it: the owner, on the owner's own machine, where `ZAI_API_KEY` resolves. No assistant runs it and no key is
  used in the planning sandbox.

## Live run record

Filled by plan 65-09, Task 3, after the owner ran the approved probe. This section records only that the run happened,
where the raw file is, and whether it stayed inside the approved bounds. It holds no measured value and no curated
evidence: reading, scrubbing and seeding the transcript belong to plan 65-10, which also fills `## Provenance`,
`## Scrub check` and `## Intake notes` above and below.

- Owner's report, verbatim, dated 2026-12-09: "probe done: ~/paladin-probe/65-zai-raw-transcript.md, all exits 0".
- Raw transcript location: `~/paladin-probe/65-zai-raw-transcript.md` on the owner's own machine, untracked and outside
  the repository working tree. A session copy sits outside the repository for plan 65-10 to read; it is not in the tree,
  and nothing from it is committed by plan 65-09.
- Who ran it: the owner, on the owner's own machine, as approved. No assistant ran it.
- Exit statuses, as reported by the owner: all three runs exited 0.
- Runs, as printed by the harness on each run's `date (UTC):` and `commit:` lines:
  - `--probe`: `date (UTC): 2026-12-09 21:44:57Z`, `commit: c2b4ad11`.
  - `--usage`: `date (UTC): 2026-12-09 21:52:15Z`, `commit: c2b4ad11`.
  - `--effort`: `date (UTC): 2026-12-09 21:55:19Z`, `commit: c2b4ad11`.
- Commit-line rule from `## Planned runs`: the transcript's `commit:` line is read against "`git diff --stat 3cf2364
  HEAD` lists `.planning/` paths only", not as a string equal to `3cf2364`. Checked at `c2b4ad1`: `git merge-base
  --is-ancestor 3cf2364 c2b4ad1` is true, and `git diff --stat 3cf2364 c2b4ad1` lists only
  `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md`. The rule holds, so the probe ran the code tree the plan
  recorded.
- Credential variables the harness saw (names only): `ZAI_API_KEY`. Every other provider printed `SKIPPED`.
- Spend against the approved ceiling (140 chat calls, 146,240 output tokens, plus one `GET .../models` per `--probe`
  run), as reported by the operator-side count: `--probe` 75 chat calls plus 1 models listing, `--usage` 5, `--effort`
  60, so 140 chat calls. That equals the approved call ceiling and does not exceed it. Output tokens were not counted
  by plan 65-09; the per-call caps in `## Planned runs` bound them at or below 146,240.
- Quota-capture method (a), none: the harness's quota section printed "none observed". The quota mapping therefore
  stays "owner-accepted unverified" (precedent R-2); no quota-class body was captured and none is to be filled from
  documentation.
- Checks after the run: the raw file is not tracked by the repository (outside it); `git status --short` in the
  repository shows no transcript file; a key-shape grep over the session copy found 0 matches;
  `./scripts/check-key-shapes.sh` exits 0 on the tree.
- State of the registry: until plan 65-10 seeds rows from the transcript, `seeded::ZAI` stays empty, every z.ai model
  stays unprofiled, and explicit effort stays refused.

## Quota-body capture procedure (owner approval required)

The mapping of a Z.ai quota-class response needs a real response body to be verified. A body can only be captured by
provoking one, which costs money, may need a second key, or may trip the vendor's abuse policy. So no option below is run
without the owner's approval, recorded under "Owner approvals". The error codes named here are unmeasured assumptions
taken from research, not observations: the transcript is the only place a code becomes a fact.

The harness already records every quota-shaped rejection (status 429, or a quota-like type or code) with its status, its
nested `error.code` or flat top-level `code`, and a redacted, bounded excerpt, in the transcript's quota section. No
burst mode exists and none is to be built for this.

1. Option (a), none: record "owner-accepted unverified" for the quota mapping, as the R-2 precedent did. No call is made.
   The adapter's quota mapping then stays documented as unverified.
2. Option (b), a key with no balance: send one probe call with a Z.ai key whose account has no balance. Expected business
   code 1113 [ASSUMED].
3. Option (c), a Coding Plan key sent a model outside its plan: send one probe call with a Coding Plan key naming a model
   its plan does not cover. Expected business code 1311 [ASSUMED].
4. Option (d), a bounded burst: at most <N, set by the owner> calls in quick succession, to provoke a rate-class body.
   Expected business code 1302 [ASSUMED]. This may trip a vendor abuse policy; the owner accepts that risk or does not
   choose this option.

Only an owner-approved option is run. If the chosen option does not produce a quota-shaped body, record that it did not,
and treat the mapping as "owner-accepted unverified". Never fill a code from documentation.

## Stop-cap reading rule

The probe plan sends 1, 2, 4 and 5 stop sequences. For 2 and 4 the last stop word is `END`, which the stop prompt
("Reply with exactly these three words: ping END pong") elicits, so a vendor that accepts the array but honours only its
first word shows `stop ignored`. Read the stop rows of the transcript as follows.

- The stop cap is the largest count in {1, 2, 4, 5} whose probe was accepted and recorded `stop honoured`.
- 5 accepted and `stop honoured`: there is no known maximum.
- 1 rejected: stop sequences are not sent for the model.
- An `ignored` result at N means the cap is below N.
- A `stop inconclusive` row, or a count whose probe was rejected, proves nothing about the cap: do not seed a cap from it.
  Say so in the intake notes.

The stop probes 1 and 5 keep the older prompt and do not carry the honoured check; their only evidence is accepted or
rejected.

## Scrub check

Before the transcript was committed, a session copy of it (outside the repository) was scanned, with a scratch script
that is not part of this file, for everything the Rust `redact_secret_patterns` function recognises (the HTTP
authorization-scheme token marker in both capitalisations, the vendor-prefixed secret-key marker, the AWS access-key-id
marker, the key and token query-value markers at a word boundary, and three-segment base64url triples), plus the
Google, xAI, GitHub, Slack, OpenAI and Anthropic key shapes, PEM private-key headers, JWTs, long mixed-case tokens,
authorization-style header lines that carry a value, the z.ai key shape that `scripts/check-key-shapes.sh` knows (32
lowercase hex characters, a dot, 16 alphanumerics), and the literal value of every credential-named variable present in
the environment (values compared programmatically, never printed). The scanner was first shown to fire on a planted
sample (a `Bearer ` marker and a 40-character `sk-` key: it reported the capitalised bearer marker, the `sk-` marker and
the generic `sk-` key shape).

- Result: nothing matched, so nothing was redacted or edited. Zero hits in every class and zero environment-literal hits.
  The words `Authorization` in the transcript are the header's name only (the harness prints "credential header
  `Authorization` (name only, value never printed)"), and the only variable name is `ZAI_API_KEY`.
- Verbatim check: the transcript parts of this file and of `65-EFFORT-PROBE.md`, concatenated, are byte-identical to the
  session copy (`diff` empty).
- `./scripts/check-key-shapes.sh` on the committed files: exit 0.

## Intake notes

Filled by plan 65-10 from the transcript below (the `--probe` and `--usage` runs) and from `65-EFFORT-PROBE.md` (the
`--effort` run). Row numbers are the `--probe` table's `#` column. Everything seeded in `seeded::ZAI` is read from here
and nowhere else.

### Candidates and default calls

- All five candidates answered their default call (row 1: ACCEPTED (200), finish `stop`, content non-empty, reasoning
  text present, usage fields `completion_tokens`, `completion_tokens_details.reasoning_tokens`, `prompt_tokens`,
  `prompt_tokens_details.cached_tokens`, `total_tokens`): `glm-5.3`, `glm-5.2`, `glm-5.1`, `glm-5` and `glm-5.4`. All
  five are seeded.
- The models listing holds 13 ids, each with `created`, `object` and `owned_by` only: **no context window and no maximum
  output is evidenced for any model**, so neither is seeded for any row. All five candidates appear in the listing,
  `glm-5.4` included. Listed but not probed (not candidates, so not seeded): `glm-4.5`, `glm-4.5-air`, `glm-4.6`,
  `glm-4.7`, `glm-5-turbo`, `glm-5.3-flash`, `glm-5.3-flashx`, `glm-5.3-flashx-legal`.
- Call outcomes: of the 140 chat calls, 114 answered HTTP 200 and 26 answered HTTP 400 (8 in `--probe`, 18 in
  `--effort`); no call answered 429 and none was unreachable.

### Measured values, per candidate (`--probe` rows)

| Row | Probe | glm-5.3 | glm-5.4 | glm-5.2 | glm-5.1 | glm-5 |
|-----|-------|---------|---------|---------|---------|-------|
| 2, 3, 4 | temperature 0.00, 1.00, 0.50 | accepted | accepted | accepted | accepted | accepted |
| 5 | temperature 1.01 | **accepted** | **accepted** | rejected, code 1210 "限制数值范围[0,1]" | rejected, code 1210 | rejected, code 1210 |
| 6 | top_p 0.5 | accepted | accepted | accepted | accepted | accepted |
| 7, 8 | frequency_penalty, presence_penalty 0.5 | accepted | accepted | accepted | accepted | accepted |
| 9 | stop sequences: 1 | accepted | accepted | accepted | accepted | accepted |
| 10 | stop sequences: 2 | accepted, **inconclusive (content EMPTY)** | accepted, **inconclusive (content EMPTY)** | accepted, honoured | accepted, honoured | accepted, honoured |
| 11 | stop sequences: 4 | accepted, **inconclusive (content EMPTY)** | accepted, **inconclusive (content EMPTY)** | accepted, honoured | accepted, honoured | accepted, honoured |
| 12 | stop sequences: 5 | rejected, code 1214 "stop:A maximum of 4 stop words is allowed." | same | same | same | same |
| 13 | max_tokens=64 | accepted, finish `stop` | accepted, finish `stop` | accepted, finish `length` | accepted, finish `length` | accepted, finish `length` |
| 14 | json_object | accepted | accepted | accepted | accepted | accepted |
| 15 | json_schema | accepted (reasoning text absent) | accepted | accepted | accepted | accepted |

### Stop cap, read by the rule above

- `glm-5.2`, `glm-5.1`, `glm-5`: 4 is the largest count accepted and recorded `stop honoured` (rows 10, 11); 5 was
  rejected (row 12, code 1214, the vendor's own text "A maximum of 4 stop words is allowed"). The cap is **4**. Seeded
  as `StopSupport::Supported { max: Some(4) }`.
- `glm-5.3`, `glm-5.4`: **ambiguous.** Row 9 (1 sequence) was accepted but carries no honoured check; rows 10 and 11
  (2 and 4 sequences) were accepted but returned EMPTY content with finish `stop`, which the harness records as `stop
  inconclusive` and which proves nothing about the cap; row 12 (5) was rejected with the same "maximum of 4" text. The
  rule yields no count above 1 for these two models. Task 1 seeds the conservative floor
  `StopSupport::Supported { max: Some(1) }` (the largest count whose probe was accepted; also the value the
  adapter-wide fallback carries), and marks it in the source comment as a floor, not a measured cap. Owner judgement
  item 2 of `## Owner rulings`.
- No model accepted five stop sequences, so no model has an unbounded stop.

### Other seeded values and what was left out

- `temperature`: `glm-5.2`, `glm-5.1`, `glm-5` accepted 0.00 and 1.00 and rejected 1.01, so `Range(0.0, 1.0)` (rows 2,
  3, 5). `glm-5.3` and `glm-5.4` accepted 0.00, 0.50, 1.00 **and 1.01**, so the transcript does not place their upper
  bound. Task 1 seeds `Range(0.0, 1.0)`, the highest probed value that was accepted at a declared endpoint (the same
  reading the OpenAI rows use, footnote [a] of the switching page), and says so in the source comment. Additional item A of
  `## Owner rulings`.
- `top_p`: accepted at 0.5 by all five (row 6). Seeded as the contract span `Range(0.0, 1.0)`, marked contract-derived
  exactly as every earlier row marks it (footnote [c]); the edge was not measured.
- `frequency_penalty`, `presence_penalty`: accepted at 0.5 by all five (rows 7, 8). Seeded `NotSent` because the z.ai
  adapter's own request type carries neither field (`request_parameters.frequency_penalty` and `presence_penalty` are
  `false` in `zai/adapter.rs`), so the profile does not admit a value the wire cannot send (the file header's rule,
  footnote [e]). Making the wire send them is an adapter change, not a seed: additional item B of `## Owner rulings`.
- `reasoning`: true for all five (row 1 returned reasoning text; the usage run reports reasoning tokens for all five).
- `json_object`, `json_schema`: both true for all five (rows 14 and 15 accepted).
- Not seeded because the transcript did not observe them: context window, maximum output tokens (no limit field in the
  listing; the `max_tokens=64` row proves only that 64 is accepted), usage-semantics (the profile has no field; see
  below), effort (see `65-EFFORT-PROBE.md` and owner item 3).

### Usage accounting (`--usage` run, `max_tokens` 1024)

All five answered HTTP 200 and the harness verdict is "reasoning inside completion" for every one, with `vendor total =
prompt + completion` in every row (prompt 32; completion 49, 30, 293, 59, 240 for `glm-5.3`, `glm-5.4`, `glm-5.2`,
`glm-5.1`, `glm-5`; reasoning 46, 27, 290, 56, 236; vendor totals 81, 62, 325, 91, 272). `cached=0` for four models; the
`glm-5` row prints no extra. This agrees with the engine's default usage reading, so no usage setting changes; the
adapter and docs statements "not live-measured: no usage probe has been run against z.ai" become stale (plan 65-12).

### 429 re-verification

- The transcript's quota section reads "none observed (a quota error cannot be provoked on demand)"; quota-capture method
  (a), none, was approved. **No call returned 429 and no quota-class body was captured**, so `ZAI_QUOTA_CODES`
  (`1113, 1308, 1309, 1310, 1311, 1313` to `1321`, 14 codes) is neither confirmed nor contradicted: the mapping stays
  owner-accepted unverified (precedent R-2).
- Every non-200 answer in the transcript is a 400 with business code `1214` (row 12, five models) or `1210` (row 5 on
  three models, and the 18 effort rejections). Neither code is on `ZAI_QUOTA_CODES`, and `zai_error_override` acts only
  on status 429, so none of the 26 would be classified as a usage limit: this agrees with what the captures mean
  (parameter errors, not quota errors). No named disagreement.
- Shape evidence only: the 400 bodies read `{"error":{"code":"<string>","message":"..."}}`, a nested error object with
  the business code as a string, which is a shape `zai_business_code` reads. That is evidence of the 400 body shape; the
  429 body shape stays unmeasured.
- `regain_hint`: no 429 body was captured, so there is no reset-time message to lift; it stays `None`.

### Observations the transcript supports but no seed rule covers (put to the owner under `## Owner rulings`)

- `glm-5.3` and `glm-5.4` returned empty content (finish `stop`) for stop arrays of 2 and 4 words, where the three other
  models cut the reply at `END`. The transcript cannot say why. One reading is that a stop word matched inside the
  model's reasoning before any answer text; that is a hypothesis, not a measurement.
- `glm-5.3` and `glm-5.4` accepted `temperature` 1.01, while the three older models rejected it with a vendor message
  that states the range `[0,1]`.
- The default-model question (current default `glm-5.3`) is informed by the table above and by `65-EFFORT-PROBE.md`:
  all five answered the default call; `glm-5.3` and `glm-5.4` share the stop and temperature ambiguity and the
  "always engages in thinking" effort behaviour; no price evidence exists in this file.

## Owner rulings

Recorded 2026-12-09, from plan 65-10 Task 2 (the owner's decision checkpoint). Nothing below is applied in this plan;
plan 65-11 (and 65-12 for docs and CHANGELOG) applies each ruling.

Owner's reply, verbatim (2026-12-09):

> 1. glm-5.4
> accept recommendations for the rest

"Accept recommendations for the rest" adopts the executor's recommendation on items 2 to 5 and on additional items A
and B. The resolved terms follow.

1. **Default model: SWITCH to `glm-5.4`.** This is the owner's own choice, against the executor's recommendation to
   keep `glm-5.3`. Plan 65-11 applies it: `ZAI_DEFAULT_MODEL`, the head of the fallback list, the `config.example.yml`,
   fixture and docs default, plus a MIGRATION 12.1 behavioural row and CHANGELOG entries (65-11 and 65-12, per their
   file lists).
2. **Stop cap for `glm-5.3` and `glm-5.4`** (adopted from the executor's recommendation): (a) keep the conservative
   floor of 1 as seeded; (b) a re-probe with a different stop prompt is a possible later follow-up, not commissioned
   now.
3. **Effort wire: option B** (adopted from the executor's recommendation): `TopLevelEffort` with the measured levels
   plus `auto`; `off` stays refused. `glm-5.3` and `glm-5.4`: `low`, `high`, `max`, `auto`. `glm-5`, `glm-5.1`,
   `glm-5.2`: `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, `auto`. Requests with no effort stay byte-identical.
   Follow-up gap items, not this phase: **C** (an additive `ReasoningWire` variant to recover `off`) and **D** (a
   re-probe of `reasoning_effort: "none"`).
4. **Quota mapping** (adopted): accepted as owner-accepted unverified, unchanged. No 429 was captured; all 26 non-200
   answers were 400s with codes 1210 or 1214, outside `ZAI_QUOTA_CODES`.
5. **`regain_hint`** (adopted): keep `None`.
- **A. Temperature upper bound for `glm-5.3` and `glm-5.4`** (adopted): keep `Range(0.0, 1.0)`.
- **B. Penalties** (adopted): keep `NotSent`.

---

# Live vendor probe

- date (UTC): 2026-12-09 21:44:57Z
- commit: c2b4ad11
- credential variables found (names only, never values): ZAI_API_KEY

## OpenAI

SKIPPED (OPENAI_API_KEY not set)

## Anthropic

SKIPPED (ANTHROPIC_API_KEY not set)

## DeepSeek

SKIPPED (DEEPSEEK_API_KEY not set)

## Kimi

SKIPPED (MOONSHOT_API_KEY not set)

## Qwen

SKIPPED (DASHSCOPE_API_KEY not set)

## Grok

SKIPPED (XAI_API_KEY not set)

## Gemini

SKIPPED (GEMINI_API_KEY not set)

## Z.ai

- base URL: `https://api.z.ai/api/paas/v4`
- chat endpoint: `POST https://api.z.ai/api/paas/v4/chat/completions`; credential header `Authorization` (name only, value never printed)
- models endpoint: `GET https://api.z.ai/api/paas/v4/models`
- declared temperature range: 0..1
- every call carries `max_tokens` = 256 and a 120 s timeout; redirects are never followed

### Models listing

| model id | limit / capability fields (as received) |
|---|---|
| glm-4.5 | created=1753632000 ; object=model ; owned_by=z-ai |
| glm-4.5-air | created=1753632000 ; object=model ; owned_by=z-ai |
| glm-4.6 | created=1759276800 ; object=model ; owned_by=z-ai |
| glm-4.7 | created=1766332800 ; object=model ; owned_by=z-ai |
| glm-5 | created=1770739200 ; object=model ; owned_by=z-ai |
| glm-5-turbo | created=1773504000 ; object=model ; owned_by=z-ai |
| glm-5.1 | created=1774620000 ; object=model ; owned_by=z-ai |
| glm-5.2 | created=1781625600 ; object=model ; owned_by=z-ai |
| glm-5.3 | created=1786636800 ; object=model ; owned_by=z-ai |
| glm-5.3-flash | created=1786636800 ; object=model ; owned_by=z-ai |
| glm-5.3-flashx | created=1786636800 ; object=model ; owned_by=z-ai |
| glm-5.3-flashx-legal | created=1793620800 ; object=model ; owned_by=z-ai |
| glm-5.4 | created=1795406400 ; object=model ; owned_by=z-ai |

### Probes: `glm-5.3`

| # | probe | body extras | outcome | finish | content | usage fields | reasoning text |
|---|-------|-------------|---------|--------|---------|--------------|----------------|
| 1 | default parameters | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 2 | temperature=0.00 (declared low end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 3 | temperature=1.00 (declared high end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 4 | temperature=0.50 (mid-range) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 5 | temperature=1.01 (just outside the high end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 6 | top_p=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 7 | frequency_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 8 | presence_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 9 | stop sequences: 1 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 10 | stop sequences: 2 | - | ACCEPTED (200); stop inconclusive | stop | EMPTY | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 11 | stop sequences: 4 | - | ACCEPTED (200); stop inconclusive | stop | EMPTY | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 12 | stop sequences: 5 | - | REJECTED (400): {"error":{"code":"1214","message":"stop:A maximum of 4 stop words is allowed."}} | - | - | - | - |
| 13 | max_tokens=64 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 14 | json_object mode (response_format json_object; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 15 | json_schema mode (response_format json_schema; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | absent |

### Probes: `glm-5.2`

| # | probe | body extras | outcome | finish | content | usage fields | reasoning text |
|---|-------|-------------|---------|--------|---------|--------------|----------------|
| 1 | default parameters | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 2 | temperature=0.00 (declared low end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 3 | temperature=1.00 (declared high end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 4 | temperature=0.50 (mid-range) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 5 | temperature=1.01 (just outside the high end) | - | REJECTED (400): {"error":{"code":"1210","message":"The temperature parameter is illegal.：限制数值范围[0,1]"}} | - | - | - | - |
| 6 | top_p=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 7 | frequency_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 8 | presence_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 9 | stop sequences: 1 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 10 | stop sequences: 2 | - | ACCEPTED (200); stop honoured | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 11 | stop sequences: 4 | - | ACCEPTED (200); stop honoured | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 12 | stop sequences: 5 | - | REJECTED (400): {"error":{"code":"1214","message":"stop:A maximum of 4 stop words is allowed."}} | - | - | - | - |
| 13 | max_tokens=64 | - | ACCEPTED (200) | length | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 14 | json_object mode (response_format json_object; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 15 | json_schema mode (response_format json_schema; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |

### Probes: `glm-5.1`

| # | probe | body extras | outcome | finish | content | usage fields | reasoning text |
|---|-------|-------------|---------|--------|---------|--------------|----------------|
| 1 | default parameters | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 2 | temperature=0.00 (declared low end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 3 | temperature=1.00 (declared high end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 4 | temperature=0.50 (mid-range) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 5 | temperature=1.01 (just outside the high end) | - | REJECTED (400): {"error":{"code":"1210","message":"The temperature parameter is illegal.：限制数值范围[0,1]"}} | - | - | - | - |
| 6 | top_p=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 7 | frequency_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 8 | presence_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 9 | stop sequences: 1 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 10 | stop sequences: 2 | - | ACCEPTED (200); stop honoured | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 11 | stop sequences: 4 | - | ACCEPTED (200); stop honoured | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 12 | stop sequences: 5 | - | REJECTED (400): {"error":{"code":"1214","message":"stop:A maximum of 4 stop words is allowed."}} | - | - | - | - |
| 13 | max_tokens=64 | - | ACCEPTED (200) | length | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 14 | json_object mode (response_format json_object; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 15 | json_schema mode (response_format json_schema; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |

### Probes: `glm-5`

| # | probe | body extras | outcome | finish | content | usage fields | reasoning text |
|---|-------|-------------|---------|--------|---------|--------------|----------------|
| 1 | default parameters | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 2 | temperature=0.00 (declared low end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 3 | temperature=1.00 (declared high end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 4 | temperature=0.50 (mid-range) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 5 | temperature=1.01 (just outside the high end) | - | REJECTED (400): {"error":{"code":"1210","message":"The temperature parameter is illegal.：限制数值范围[0,1]"}} | - | - | - | - |
| 6 | top_p=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 7 | frequency_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 8 | presence_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 9 | stop sequences: 1 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 10 | stop sequences: 2 | - | ACCEPTED (200); stop honoured | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 11 | stop sequences: 4 | - | ACCEPTED (200); stop honoured | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 12 | stop sequences: 5 | - | REJECTED (400): {"error":{"code":"1214","message":"stop:A maximum of 4 stop words is allowed."}} | - | - | - | - |
| 13 | max_tokens=64 | - | ACCEPTED (200) | length | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 14 | json_object mode (response_format json_object; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 15 | json_schema mode (response_format json_schema; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |

### Probes: `glm-5.4`

| # | probe | body extras | outcome | finish | content | usage fields | reasoning text |
|---|-------|-------------|---------|--------|---------|--------------|----------------|
| 1 | default parameters | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 2 | temperature=0.00 (declared low end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 3 | temperature=1.00 (declared high end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 4 | temperature=0.50 (mid-range) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 5 | temperature=1.01 (just outside the high end) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 6 | top_p=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 7 | frequency_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 8 | presence_penalty=0.5 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 9 | stop sequences: 1 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 10 | stop sequences: 2 | - | ACCEPTED (200); stop inconclusive | stop | EMPTY | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 11 | stop sequences: 4 | - | ACCEPTED (200); stop inconclusive | stop | EMPTY | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 12 | stop sequences: 5 | - | REJECTED (400): {"error":{"code":"1214","message":"stop:A maximum of 4 stop words is allowed."}} | - | - | - | - |
| 13 | max_tokens=64 | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 14 | json_object mode (response_format json_object; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |
| 15 | json_schema mode (response_format json_schema; prompt names JSON) | - | ACCEPTED (200) | stop | non-empty | completion_tokens, completion_tokens_details.reasoning_tokens, prompt_tokens, prompt_tokens_details.cached_tokens, total_tokens | present |

### Quota-shaped errors observed

none observed (a quota error cannot be provoked on demand)

## Ollama

SKIPPED (OLLAMA_BASE_URL not set)

## OpenAI-compatible

SKIPPED (OPENAI_COMPATIBLE_API_KEY not set)

---

1 of 10 providers probed (9 not configured); 0 unreachable or not buildable
# Live vendor usage probe

- date (UTC): 2026-12-09 21:52:15Z
- commit: c2b4ad11
- credential variables found (names only, never values): ZAI_API_KEY
- prompt: "What is 17 multiplied by 23? Work it out, then answer with the number only." (numbers are recorded; response content is never printed)

## OpenAI

SKIPPED (OPENAI_API_KEY not set)

## Anthropic

SKIPPED (ANTHROPIC_API_KEY not set)

## DeepSeek

SKIPPED (DEEPSEEK_API_KEY not set)

## Kimi

SKIPPED (MOONSHOT_API_KEY not set)

## Qwen

SKIPPED (DASHSCOPE_API_KEY not set)

## Grok

SKIPPED (XAI_API_KEY not set)

## Gemini

SKIPPED (GEMINI_API_KEY not set)

## Z.ai

- base URL: `https://api.z.ai/api/paas/v4`
- chat endpoint: `POST https://api.z.ai/api/paas/v4/chat/completions`; credential header `Authorization` (name only, value never printed)
- every call carries `max_tokens` = 1024, a 120 s timeout, no body extras and no sampling parameters; redirects are never followed

| model | outcome | prompt | completion | reasoning | vendor total | verdict | extras |
|---|---|---|---|---|---|---|---|
| glm-5.3 | ACCEPTED (200) | 32 | 49 | 46 | 81 | reasoning inside completion | cached=0 |
| glm-5.4 | ACCEPTED (200) | 32 | 30 | 27 | 62 | reasoning inside completion | cached=0 |
| glm-5.2 | ACCEPTED (200) | 32 | 293 | 290 | 325 | reasoning inside completion | cached=0 |
| glm-5.1 | ACCEPTED (200) | 32 | 59 | 56 | 91 | reasoning inside completion | cached=0 |
| glm-5 | ACCEPTED (200) | 32 | 240 | 236 | 272 | reasoning inside completion | - |

## Ollama

SKIPPED (OLLAMA_BASE_URL not set)

## OpenAI-compatible

SKIPPED (OPENAI_COMPATIBLE_API_KEY not set)

---

1 of 10 providers measured (9 not configured); 0 unreachable or not buildable
