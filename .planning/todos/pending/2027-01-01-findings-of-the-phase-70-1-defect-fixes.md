---
created: 2027-01-01T00:00:00Z
title: "Findings made while fixing the phase 70.1 defects: help texts, example links, Sentinel description, wizard leftovers, slow Redis constructor failure"
area: cli
severity: minor
owner: repo maintainer
dispositioned_by: owner, 2027-01-01. Offered "fix the output crash and the agent new name defect now, or defer all nine to Phase 71", answered "Fix those two"; the other seven are deferred here.
---

## Problem

- The help of `muster --execute` says "Execute immediately after generation"; nothing is executed.
- The help of `maneuver` names an `execute` subcommand that does not exist.
- Rust examples and `examples/README.md` name pages under `docs/` that do not exist (`AUTONOMOUS.md`, `SANCTUM*.md`, `QUICKSTART.md` and others).
- `paladin-cli features` describes Sentinel as rate limiting and cost tracking; the one Sentinel page is about vision.
- A hard kill during the onboarding wizard's write can leave an owner-only `.env.*.tmp` file holding keys. It is in `.gitignore` since `978ddbd`; nothing removes it.
- After Skip, the wizard says "ready" only when the environment or the kept `.env` gives the key that was entered. Whether a different key already present should count is the owner's choice.
- `RedisQueueAdapter::new` and `RedisNodeCache::new` can take minutes to fail when the server closes or refuses (seen: a retry after about 1.5 seconds, then a 113 second wait). Not introduced by phase 70.1.

## Not decided

How each is to be fixed. See also the rows with no ruling at the end of the phase's `deferred-items.md`.
