# 65-SEED-PROBE: operator live seed probe for Z.ai (Phase 65, ZAI-05, ADR-0061)

HEADER TEMPLATE. Plan 65-03 created this file with procedure and placeholders only. Plan 65-09 (the operator gate)
fills the angle-bracket placeholders and appends the transcript; plan 65-10 reads the result. Until the gate has run
there is no model row, no measured value and no transcript in this file, and none may be written into it from any other
source.

This file is the sole seed source for plan 65-10, which seeds the Z.ai registry rows and the stop cap. Anything that is
not in the transcript below the `---` rule must be left out: `docs.z.ai`, research notes and memory are context only and
are never a seed source. A value the probe did not observe is left unseeded or recorded as "owner-accepted unverified",
never filled from documentation. The header below is the operator's and Claude's curation of the transcript; the
transcript follows the `---` rule verbatim, after the scrub.

## Provenance

- Who ran it: <who ran the harness, on which machine, and whether the operator or an assistant at the operator's direction>
- Credential variable: names only, never values: <variable names visible to the run, as printed on the transcript's
  credential-variables line; the Z.ai key variable is `ZAI_API_KEY`>
- Runs, in the order they are concatenated in the transcript (each has its own `# Live vendor probe` heading):
  - Run 1: `date (UTC): <UTC date and time>`, `commit: <short commit hash>`. Exit status and stderr as reported by the
    runner: <exit status, stderr empty or not>
  - Run <N>: `date (UTC): <UTC date and time>`, `commit: <short commit hash>`. <why this run exists>
- Retry notes: <any candidate that lost a probe row to a client-side transport failure, which run supersedes which, and
  who approved the retry; "none" if there was no retry>
- The raw transcript: <where it was kept before the scrub, and that it was deleted in the commit that added this file>
- The transcript part of this file is byte-identical to the local raw file after the scrub: <result of the `diff` run
  immediately before the raw file was deleted>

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

Before the transcript is committed it is scanned, with a scratch script that is not part of this file, for everything the
Rust `redact_secret_patterns` function recognises (the HTTP authorization-scheme token marker in both capitalisations,
the vendor-prefixed secret-key marker, the AWS access-key-id marker, the key and token query-value markers at a word
boundary, and three-segment base64url triples), plus the Google, xAI, GitHub and Slack key shapes, long mixed-case
tokens, authorization-style header lines that carry a value, the z.ai key shape that `scripts/check-key-shapes.sh`
knows, and the literal value of every credential variable present in the environment (values compared
programmatically, never printed). The scanner is first shown to fire on a planted sample.

- Result: <what matched, or "nothing matched, so nothing was redacted or edited">
- `./scripts/check-key-shapes.sh` on the committed file: <exit status>

## Intake notes

Filled by plan 65-10 when it reads the transcript below.

- <per candidate: which rows were seeded, and which were left out because the transcript did not observe them>
- <the stop cap read by the rule above, per candidate, or why none was seeded>
- <the quota-class codes observed, classified against the adapter's list, or "owner-accepted unverified">

---

<transcript goes here, verbatim, after the scrub>
