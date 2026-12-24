---
completed: 2026-12-24
created: 2026-11-02T00:00:00Z
title: paladin-cli setup-check section order is unstable, keyless runs show bare headings, and the CLI's own messages name `paladin`
area: cli
severity: minor
files:
  - src/application/cli/commands/setup_check.rs
  - src/application/cli/commands/onboarding.rs
  - src/application/cli/templates/env.rs
  - docs/src/appendix/cli-setup-check.md
owner: repo maintainer
recheck_by: 2026-11-09
dispositioned_by: Phase 56 plan 56-06 (DF-16, DF-17)
resolves_phase: 70
---

## Problem

Found walking the published `0.11.0` CLI with no provider key (DF-16):

- `setup_check.rs` groups its results in a `HashMap<String, Vec<_>>` and prints the map in iteration
  order, so the sections (`System`, `LLM Provider`, `Service`, `Environment`) come out in a different
  order on every run.
- Without `--verbose` the `Skip` rows are not printed, so a keyless user sees `Service:` and
  `LLM Provider:` as bare headings with no rows. The only sign that no provider key is set is the
  `.env` warning. The command exits 2, which `cli-setup-check.md` documents for warnings.
- The sample output in `docs/src/appendix/cli-setup-check.md` is a different layout from the real one
  (`✓ Paladin CLI: v0.1.0` against the real `✓ Paladin CLI v0.11.0`; `Providers:` and
  `Services (Optional):` against `LLM Provider:` and `Service:`).
- The strings the binary prints name `paladin`, not `paladin-cli` (DF-17): the `.env` warning and the
  Next Steps box in `setup_check.rs`, `onboarding.rs` lines that say "Run 'paladin onboarding'" and
  "Run 'paladin setup-check'", and the `.env` header comments in `templates/env.rs`. Plan 56-07 fixes
  the docs lines only; these are code changes.

## Why it is parked (S3, DF-16)

Every fix touches source (`setup_check.rs`, `onboarding.rs`, `env.rs`) and some of it changes printed
output that a test may pin. That is more than a contained docs or example edit (D-05), and none of it
affects a result a script reads (the exit codes are right).

## When picked up

Print the categories in a fixed order (a `Vec` of categories, or a `BTreeMap` keyed by an order), print
a one-line "not configured" row for each skipped provider even without `--verbose`, replace `paladin`
with `paladin-cli` in the binary's own messages, then regenerate the sample on `cli-setup-check.md`
from a real run.

## Update 2026-11-05 (Phase 58 pre-tag audit, R-63)

Acknowledged and kept open by the Phase 58 pre-tag audit (`58-AUDIT-DISPOSITIONS.md` R-63). Owner: repo maintainer. Re-check by 2026-11-09, the maintainer's `DATE` recorded in `58-CI-EVIDENCE.md` `## Maintainer decisions (58-05)`.

## Resolution

Resolved by Phase 70 on 2026-12-24. Plan 70-02 (DOCS-12, DF-16) fixed the section order, added a row
for every unconfigured provider and service, and rewrote `docs/src/appendix/cli-setup-check.md` from
the source with its sample pinned to the binary's output. Plan 70-06 (DOCS-11, DF-17) finished the
name: the binary reports itself as `paladin-cli`, its messages, the examples and the docs use that
name, and `scripts/check-cli-name.sh` fails on a bare `paladin <subcommand>`.
