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

Filled by plan 65-09 from the harness's `--dry-run` output, before any key is read.

- Mode: <`--probe`, with the other flags>
- Candidate ids: <the ids passed with `--models z.ai=...`, and the curated defaults the harness adds>
- Planned call count: <the exact count printed by `--dry-run`, per candidate and in total; each candidate makes one call
  per row of the probe plan, including the stop sequences 1, 2, 4 and 5 rows>

## Owner approvals

Filled by plan 65-09. No live run starts before every line below is filled by the owner's own words.

- Spend ceiling: <the owner-approved maximum, in calls and in currency>
- Candidate list: <the owner-approved ids>
- Quota-capture method: <one of options (a) to (d) below, or "none">
- Who runs it: <the owner, or an assistant at the owner's explicit direction>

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
