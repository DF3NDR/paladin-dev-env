# ADR-0066: rmcp is required with a caret "3.12", not an exact pin

## Status

Accepted

**Date:** 2026-12-02

**Phase:** 59 (Owner Decisions & Gate Repair), plan 59-01; applied by Phase 60.

## Context

`rmcp`, the official Model Context Protocol SDK that the Arsenal uses for its MCP client, is
pinned `=2.1.0` in two places in the root `Cargo.toml`: the `[dependencies]` entry (the client
features: `client`, `transport-child-process`, `transport-streamable-http-client`,
`transport-streamable-http-client-reqwest`, `reqwest`) and the `[dev-dependencies]` entry (the
server features the test harness uses). `Cargo.lock` resolves 2.1.0.

Four advisories name `rmcp`, with these patched and unaffected bounds:

| Advisory | Patched | Unaffected |
|---|---|---|
| RUSTSEC-2026-0457 | `>= 3.7.0` | `< 2.0.0` |
| RUSTSEC-2026-0462 | `>= 3.9.0` | `< 0.2.0` |
| RUSTSEC-2026-0189 | `>= 1.4.0` | (none) |
| RUSTSEC-2026-0461 | `>= 3.6.0` | `< 3.0.0` |

RUSTSEC-2026-0457 and -0462 are in the exception register against the locked 2.1.0; -0189 and
-0461 are related but not registered. Every `rmcp` 3.x from 3.7.0 clears RUSTSEC-2026-0457, every
3.x from 3.9.0 clears -0462, and any 3.12.x clears all four. `rmcp` 3.12.0 exists and declares an
MSRV of 1.88, so it is MSRV-neutral against both the current floor and ADR-0064's 1.94.

With an exact pin, every `rmcp` advisory fix needs a Paladin release, because a consumer cannot
resolve a newer `rmcp` than the one the manifest names. That is the cost this ADR removes.

Out of scope: moving the lock from 2.1.0 to 3.x (Phase 60 does that), the other exact pins in the
workspace, and the MCP transport code.

## Decision

1. **Once on 3.x, both manifest entries require `rmcp` with the caret requirement `"3.12"` (D-07).**
   The floor is 3.12.0 and `Cargo.lock` holds the exact resolved version. The exact-pin habit
   (`=2.1.0` today) ends for `rmcp`, so a future 3.x advisory fix is a lockfile bump, not a Paladin
   release. Both the `[dependencies]` and the `[dev-dependencies]` entries change together.

2. **The `auth` feature stays off.** The OAuth client is the surface RUSTSEC-2026-0457 concerns,
   and no Paladin code path needs it; a caret requirement must not become a route to enabling it.

3. **No custom Streamable HTTP client may bypass rmcp's size caps.** Any code that supplies its own
   HTTP client to `rmcp`'s Streamable HTTP transport keeps rmcp's response-size limits in force; a
   hand-rolled client that reads bodies without a size cap is not allowed.

4. **Enforcement is GATE-06 plus Phase 60's tests, with no new guard script (D-09).** GATE-06
   (plan 59-08) checks the locked version against each register row's patched range, so a lock
   inside a patched range is what the gate accepts. Phase 60's SEC-08 and SEC-09 tests cover the
   rules above. No dedicated `rmcp` guard is added; if one is wanted later it is a new gate and
   belongs with Phase 60.

5. **The scope is `rmcp` only; this is not a workspace-wide pin rule (D-08).** `fastembed =7.1.0`
   and `ort =2.0.0-rc.13` stay exact pins and are named out of scope here. Their disposition is
   settled in Phase 68.

## Considered Options

- **An exact pin on a 3.x patch (for example `=3.12.0`).** Rejected: it keeps the current cost,
  where every `rmcp` advisory fix becomes a Paladin release before consumers can take it.
- **A caret requirement with a 3.9.0 floor.** This was the research recommendation carried in the
  roadmap note ("caret with a 3.9.0 floor and a 3.12.x target"). The owner rejected it in D-07 in
  favour of the compile-trialled 3.12.0 floor: 3.9.0 is the lowest version that clears the
  advisories, but 3.12.0 is the version the owner chose as the floor after a compile trial.
- **A workspace-wide rule that every dependency is a caret requirement.** Rejected by D-08: the
  other exact pins exist for their own reasons and are decided where they are used.

## Consequences

- **Reversibility: costly** — returning to an exact pin later means a manifest edit and a release
  for every `rmcp` patch consumers need (D-07).
- A future `rmcp` 3.x advisory fix reaches the tree by `cargo update -p rmcp`, with no manifest
  change. A new `rmcp` 4.x is outside the caret and needs a deliberate manifest edit and its own
  decision.
- The two exception-register rows for `rmcp` (RUSTSEC-2026-0457 and -0462) are deleted by the
  Phase 60 commit that moves the lock. GATE-06 turns red if the lock moves without that deletion.
- Consumers who depend on `rmcp` through Paladin can resolve any 3.x at or above 3.12.0.

## Code Locations

- `Cargo.toml` (`rmcp` in `[dependencies]` near line 109 and in `[dev-dependencies]` near line 247)
- `Cargo.lock` (the resolved `rmcp` version)
- `SECURITY-EXCEPTIONS.md` (the RUSTSEC-2026-0457 and RUSTSEC-2026-0462 rows)
- The GATE-06 locked-version check (plan 59-08) and Phase 60's SEC-08 and SEC-09 tests
