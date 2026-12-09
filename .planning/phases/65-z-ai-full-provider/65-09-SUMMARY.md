---
phase: 65-z-ai-full-provider
plan: 09
subsystem: llm
tags: [zai, live-probe, operator-gate, adr-0061, seed-probe]

requires:
  - phase: 65-z-ai-full-provider
    provides: "the finished z.ai adapter, 429 split and finish-reason arms (65-01 to 65-08) and the 65-SEED-PROBE.md template and harness stop probes (65-03)"
provides:
  - "65-SEED-PROBE.md `## Planned runs` with dry-run call counts for --probe, --usage and --effort"
  - "65-SEED-PROBE.md `## Owner approvals` (candidates, spend ceiling, quota method, runner)"
  - "65-SEED-PROBE.md `## Live run record` (run dates, commit-line rule, exit statuses, call count against the ceiling)"
  - "A dated raw live transcript, untracked on the owner's machine, for plan 65-10 to scrub and curate"
affects: [65-10, 65-11, 65-12]

tech-stack:
  added: []
  patterns:
    - "Operator gate: offline plan and call counts first, owner approval second, owner-run live probe third; raw transcript never enters the tree"

key-files:
  created: []
  modified:
    - .planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md

key-decisions:
  - "Owner approved the planned bounds as recommended (approve-as-planned): 5 candidates, 140 chat calls, 146,240 output tokens, quota method (a), owner runs it"
  - "Quota-class body not captured: the quota mapping stays owner-accepted unverified (precedent R-2)"

patterns-established:
  - "Commit-line rule: a transcript's commit: line is read against a .planning/-only git diff --stat from the recorded code commit, not as string equality"

requirements-completed: []

duration: 30min
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 09: z.ai live probe operator gate Summary

**The z.ai live probe ran on the owner's key inside the approved 140-call ceiling (--probe, --usage and --effort, all exit 0), leaving a dated raw transcript untracked outside the repository for plan 65-10 to scrub and seed from.**

## Performance

- **Duration:** about 30 min of agent time across the planning, approval and recording steps. The owner's live run is not counted.
- **Started:** 2026-12-09T21:32:00Z (Task 1 commit at 21:32:29Z)
- **Completed:** 2026-12-09T22:03:00Z
- **Tasks:** 3 (one tracer, one owner decision, one owner-run human action)
- **Files modified:** 1 (`65-SEED-PROBE.md`)

## Accomplishments

- Recorded the probe plan offline at the tree the probe would run at, with per-mode call counts and output caps, before any key was used.
- Recorded the owner's approval of candidates, spend ceiling, quota method and runner.
- The owner ran the approved probe. Task 3's acceptance is met and recorded in 65-SEED-PROBE.md `## Live run record`, with no curated evidence in it.
- `seeded::ZAI` stays empty, every z.ai model stays unprofiled and explicit effort stays refused until plan 65-10 seeds rows.

## Planned runs

The full section (commands, candidates, dry-run output) is in `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` under `## Planned runs`. Produced with `env -u ZAI_API_KEY`, no network. Code tree `3cf2364`.

| Mode | Calls per candidate | Output cap per call | Calls, 5 candidates |
|------|---------------------|---------------------|---------------------|
| `--probe` | 15 | 256 (row 13 caps at 64) | 75 |
| `--usage` | 1 | 1,024 | 5 |
| `--effort` | 12 | 2,048 | 60 |
| Total | 28 | - | 140 |

Candidates: `glm-5.4`, `glm-5.3`, `glm-5.2`, `glm-5.1`, `glm-5`. Output-token cap over the run: 146,240. `--probe` also makes one `GET .../models` listing per run, which carries no output tokens.

## Owner approvals

Owner's reply, verbatim, 2026-12-09: "Approved". It adopted the orchestrator's recommendation (`approve-as-planned`) in full. The terms below are that recommendation as adopted; the owner's own words are the single word quoted.

- Candidate list: all 5 ids, unchanged from the dry-run, so Task 1 was not re-run.
- Spend ceiling: 140 chat calls and 146,240 output tokens (plus the one `GET .../models` per `--probe` run). No currency ceiling stated by the owner.
- Quota-capture method: (a), none. The 65-05 `ZAI_QUOTA_CODES` mapping stays "inferred from documentation, unit-tested against scripted bodies" (owner-accepted unverified, precedent R-2).
- Who runs it: the owner, on the owner's own machine. No assistant ran it.

## Probe outcome

Owner's report, verbatim, 2026-12-09: "probe done: ~/paladin-probe/65-zai-raw-transcript.md, all exits 0".

- Raw transcript: `~/paladin-probe/65-zai-raw-transcript.md` on the owner's machine, untracked and outside the working tree. A session copy outside the repository exists for plan 65-10. Neither is committed.
- Runs (harness `date (UTC):` and `commit:` lines, each `commit: c2b4ad11`):
  - `--probe`: 2026-12-09 21:44:57Z
  - `--usage`: 2026-12-09 21:52:15Z
  - `--effort`: 2026-12-09 21:55:19Z
- Exit statuses: all 0.
- Commit-line rule: `git merge-base --is-ancestor 3cf2364 c2b4ad1` is true, and `git diff --stat 3cf2364 c2b4ad1` lists only `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md`. The probe ran the code tree the plan recorded.
- Credential variables found (names only): `ZAI_API_KEY`; other providers `SKIPPED`.
- Spend: 75 `--probe` chat calls plus 1 models listing, 5 `--usage`, 60 `--effort`, so 140 chat calls. This equals the approved call ceiling and does not exceed it. Output tokens were not counted by this plan; the per-call caps bound them at or below 146,240.
- Quota capture (method (a)): the transcript's quota section reads "none observed", so the quota mapping stays owner-accepted unverified.
- Post-run checks: the raw file is outside the repository (`git ls-files --error-unmatch` cannot track it); `git status --short` is clean; a key-shape grep over the session copy found 0 matches; `./scripts/check-key-shapes.sh` exits 0.

## Task Commits

1. **Task 1 (tracer): Record the probe plan and its call counts offline** - `17b0589` (docs)
2. **Task 2: Owner approvals recorded** - `c2b4ad1` (docs)
3. **Task 3: Owner runs the approved live probe** - done by the owner; acceptance recorded in `ff45b60` (docs)

**Plan metadata:** see the `docs(65-09): complete z.ai probe operator gate plan` commit that follows this file.

## Files Created/Modified

- `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` - `## Planned runs`, `## Owner approvals` and `## Live run record` filled; the transcript, `## Provenance`, `## Scrub check` and `## Intake notes` are left for plan 65-10.

## Decisions Made

- Adopted the orchestrator-recommended bounds (approve-as-planned) on the owner's "Approved".
- Quota mapping stays owner-accepted unverified because method (a) captured no quota-class body and none is filled from documentation.

## Deviations from Plan

None - plan executed exactly as written. Task 3 is a `checkpoint:human-action`; the owner completed it and this continuation recorded its acceptance. The call count (140) was reported by the operator side rather than recounted by this plan.

## Issues Encountered

None.

## User Setup Required

None beyond what the owner already did: `ZAI_API_KEY` was set only in the owner's own shell for the probe.

## Known Stubs

None. The unfilled `<...>` placeholders in `## Provenance`, `## Scrub check` and `## Intake notes` and the `<transcript goes here>` line in 65-SEED-PROBE.md are the template's placeholders for plan 65-10, by design.

## Threat Flags

None. No new network endpoint, auth path or schema was introduced; only a planning document changed.

## Next Phase Readiness

- Plan 65-10 can scrub and curate the raw transcript, seed `seeded::ZAI` rows from it and take the owner's rulings on default model, stop cap, effort wire and quota list.
- ZAI-05 stays open: it is not ticked in REQUIREMENTS.md because seeding lands in plans 65-10 and 65-11.
- The raw transcript must reach 65-10 from the owner's file or the session copy; it must not be copied into the tree before the scrub.

## Self-Check: PASSED

- `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` exists and holds `## Planned runs`, `## Owner approvals` and `## Live run record`.
- Commits `17b0589`, `c2b4ad1` and `ff45b60` exist on `claude/inspiring-rubin-pf3kvg`.
- `git status --short` shows no transcript file in the tree; `./scripts/check-key-shapes.sh` exits 0.

---
*Phase: 65-z-ai-full-provider*
*Completed: 2026-12-09*
