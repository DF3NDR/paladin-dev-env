---
phase: 66-openai-responses-wire
plan: 13
subsystem: operator-gate
tags: [openai, responses-wire, live-probe, operator-gate, resp-09, adr-0061]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-01's `live_vendor_smoke --responses` harness and the 66-SEED-PROBE.md template; plans 66-02 to 66-12, the finished wire the probe ran against"
provides:
  - "`## Planned runs` (with `### Dry-run output` and `### Approved reduced plan (2026-12-10)`) in 66-SEED-PROBE.md, produced with no key and no network"
  - "`## Owner approvals` quoting the owner's reply verbatim, dated 2026-12-10"
  - "`## Live run record` in 66-SEED-PROBE.md: the owner's report, the raw transcript's location, exit status (not captured), the run's date and commit lines read against the commit rule, 105 of 105 planned calls, and a neutral per-item list of counts and verdicts"
  - "An untracked raw transcript on the owner's machine (`~/paladin-probe/66-openai-raw-transcript.md`) that plan 66-14 reads, scrubs and curates"
affects: [66-14 (reads the transcript and rules), 66-15 (seeded rows and code), 66-16 (close-out)]

tech-stack:
  added: []
  patterns:
    - "Operator gate as in Phase 65's 65-09: plan the run offline, get the owner's bounds, owner runs it, the raw file stays outside the tree"
    - "The commit rule for the transcript's `commit:` line is a diff rule (only `.planning/` paths between the planned commit and the printed one), never a string equality"

key-files:
  created: []
  modified:
    - .planning/phases/66-openai-responses-wire/66-SEED-PROBE.md

key-decisions:
  - "The owner approved plan (a) with `gpt-5-pro` dropped: three candidates, no control model, no optional item, `--long-call-cap 8192`, `--max-calls 105`"
  - "The transcript's exit status was not captured by the owner and is recorded as exactly that, not inferred from the transcript's closing line"
  - "The run record lists neutral counts and verdicts only; every ruling, seeded row and price is left to plans 66-14 and 66-15"

requirements-completed: []  # RESP-09 stays Pending: the live probe ran, but the rulings (66-14), the seeded rows and code (66-15) and the close-out (66-16) are not done

coverage:
  - id: D1
    description: "66-SEED-PROBE.md records the probe's planned runs, dry-run output and call counts offline before any key was used"
    requirement: RESP-09
    verification:
      - kind: other
        ref: "grep -c '^## Planned runs$' = 1; grep -c '^### Dry-run output$' = 1; ./scripts/check-key-shapes.sh exits 0"
        status: pass
    human_judgment: false
  - id: D2
    description: "The owner's approval of candidates, ceiling, optional items and runner is recorded verbatim and dated"
    requirement: RESP-09
    verification: []
    human_judgment: true
    rationale: "An owner's authorisation of spend on their own account is evidence only the owner can give; the plan records it, a reader checks it against the quote"
  - id: D3
    description: "The owner ran the approved probe at a commit the plan's rule accepts; the raw transcript is outside the tree and untracked; nothing from it is in the repository"
    requirement: RESP-09
    verification:
      - kind: other
        ref: "git ls-files --error-unmatch <session copy> fails (outside repository); git diff --stat a7376e5 4b6daf44 lists only 66-SEED-PROBE.md; git diff --stat 4b6daf4 HEAD empty; 105 `^| P-` rows; git status --short empty; check-key-shapes.sh exits 0"
        status: pass
    human_judgment: false

duration: owner-gated (Tasks 1 and 2 earlier in the session; this continuation about 20 min)
completed: 2026-12-10
---

# Phase 66 Plan 13: The operator gate for the Responses-wire probe Summary

**The owner ran the approved three-candidate `--responses` probe (105 of 105 planned calls, within the ceiling of 105) at a commit the plan's rule accepts, and the raw transcript stays outside the repository for plan 66-14 to scrub and read.**

## Accomplishments

- Task 1 (commit `9aa38b0`): recorded the probe plan offline, with no key and no network, at the finished tree: two proposed plans (140 and 148 calls), their key-free commands, the per-call output caps and the dry-run output.
- Task 2 (commit `4b6daf4`): recorded the owner's approval verbatim and re-ran the dry run for the reduced plan (105 calls; ceiling check at 105 within, at 104 would refuse).
- Task 3 (commit `1ff410c`): after the owner ran the probe, verified the transcript and filled `## Live run record`.

## Planned runs

The two proposals, from `env -u OPENAI_API_KEY` dry runs at `a7376e5` (the finished tree of plans 66-01 to 66-12), both recorded in full in 66-SEED-PROBE.md `## Planned runs`:

| plan | candidates | control | optional | total calls |
|------|------------|---------|----------|-------------|
| (a) | `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`, `gpt-5-pro` | none | none | 140 |
| (b) | the same four | `gpt-5.4-nano` | P-14, P-17, P-19 | 148 |

35 calls per candidate in plan (a). Per-call client timeout 1800 s (the D-02 placeholder). Per-call output caps by item are in `## Planned runs`. The approved reduced plan (`### Approved reduced plan (2026-12-10)`, dry run at `9aa38b0`) has three candidates and 105 calls.

## Owner approvals

The owner's reply, verbatim, given 2026-12-10:

> approve plan (a), drop gpt-5-pro, ceiling 105, I'll run it

Adopted as: candidates `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`; no control model; no optional item (P-14, P-17, P-19 out); P-13 in with `--long-call-cap 8192`; `--max-calls 105`; per-call output caps standing; no currency ceiling stated; the owner runs it on their own machine with their own key. The interpretation is the assistant's reading, and the quote governs if they differ.

## Probe outcome

- **Run:** the owner ran the approved command on their own machine from a checkout at `4b6daf4`, redirecting stdout to `~/paladin-probe/66-openai-raw-transcript.md` (outside their repository working tree).
- **Exit status:** not captured (the owner ran another command before reading `$?`). Recorded exactly that way, not inferred. The transcript's own closing line reads "105 of 105 planned calls completed an HTTP exchange".
- **Header:** `date (UTC): 2026-12-10 22:18:56Z`, `commit: 4b6daf44`. Commit rule: `git diff --stat a7376e5 4b6daf44` lists only `66-SEED-PROBE.md` under `.planning/`, and `git diff --stat 4b6daf4 HEAD` was empty at the time of checking, so the probe ran the code of `a7376e5`.
- **Rows:** 105 `^| P-` rows, 35 under each of the three ids and no other id; per id 22 answered 200, 12 answered 400, 1 answered 404.
- **Provenance of the session copy:** the orchestrator saved the owner's paste verbatim, outside this repository, in the session scratchpad. It is a transcription of the owner's paste, not a byte copy of the owner's file. It was never copied into the repository, staged or committed.
- **Checks:** `git ls-files --error-unmatch` on the session copy fails (outside the repository); `git status --short` shows no new file; a grep of the session copy for key shapes finds no hit; `./scripts/check-key-shapes.sh` exits 0. The header lists credential variable names only.
- **Observation (owner's report):** the owner's checkout showed one uncommitted modification, to `.devcontainer/Dockerfile.dev`, which is not part of the cargo build of this example.
- **P-14:** not run (not approved), so there is no dashboard observation.
- **Neutral readings for plan 66-14** (counts and verdicts, no rulings; the full list is in `## Live run record`): the long call (P-13) finished in 5.0 to 7.5 s with 24 to 44 output tokens, so it did not exercise a long call; `gpt-5.2-pro`'s streamed P-04 ended with an `error` event then `response.failed` while every other P-04 ended `incomplete`; effort `medium`, `high`, `xhigh` accepted and `none`, `minimal`, `low`, `max` refused; only `temperature=1.00` accepted; floor 16; `auto`, `concise`, `detailed` summary levels all accepted with summary text for `concise` everywhere, for `detailed` only on `gpt-5.2-pro`, never for `auto`; JSON modes and image input accepted; message phase `final_answer` on two ids and none on `gpt-5.2-pro`; chat endpoint 404 on all three; usage reconciles and cached and cache-write counts are 0 on every 200 row that carried usage.

## Deviations from Plan

None - the plan executed as written.

One note on scope, not a deviation: the run record includes a short neutral list of per-item counts and verdicts at the orchestrator's direction. The plan's text says the run record holds only that the run happened, so the file's section intro was edited to say it also holds that neutral list and no curated evidence. No ruling, seeded row, price or code change was made.

Every neutral reading in the orchestrator's list matched the session copy. Two details were added to it from the transcript: the bogus effort value was refused 400 `invalid_value` (a different code from the four `unsupported_value` refusals), and one 200 row, `gpt-5.2-pro`'s streamed P-04, carries no usage (so the usage reconciliation holds on 65 of 66 rows, with that row not applicable).

## Known Stubs

None. This plan adds no code and no placeholder data. The 1800 s timeout and the 32 MiB line cap stay the placeholders plan 66-12 documents, until plans 66-14 and 66-15 rule on them.

## Threat Flags

None.

## Open items handed on

- Plan 66-14: read, scrub and curate the transcript into 66-SEED-PROBE.md; fill `## Provenance`, `## Scrub check`, `## Intake notes`, `## Prices (owner-attested, D-08)` and `## Owner rulings`; the owner decides every ruling.
- RESP-09 stays Pending until plans 66-14 to 66-16 complete.

## Self-Check: PASSED

- 66-SEED-PROBE.md `## Live run record` has no `_to be filled_` marker and exists with commit `1ff410c`.
- Commits `9aa38b0`, `4b6daf4` and `1ff410c` exist on the branch.
- The raw transcript is not tracked and `git status --short` was empty before this file was written.
