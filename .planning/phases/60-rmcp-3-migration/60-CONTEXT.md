# Phase 60: rmcp 3 Migration - Context

**Gathered:** 2026-12-03
**Status:** Ready for planning
**Source:** ADR Ingest Express Path (.planning/decisions/0066-rmcp-pin-policy.md)

<domain>
## Phase Boundary

Phase 60 moves the Arsenal MCP client from `rmcp` `=2.1.0` to `rmcp` 3.12.x. It closes the one
advisory with a live exposure: a runaway or hostile MCP server cannot exhaust memory, and a
credential header cannot follow a redirect to another host.

It delivers (SEC-07, SEC-08, SEC-09):

- Both `rmcp` manifest entries on the requirement ADR-0066 sets, the lock moved to 3.12.x, the
  Arsenal MCP client compiling under `cargo clippy -D warnings`, and
  `cargo check --workspace --all-features --all-targets` green.
- The RUSTSEC-2026-0457 and RUSTSEC-2026-0462 exception rows deleted from all three mirrored files
  (`SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml`) in the same change that moves the
  lock, with `make security` and the register guard passing.
- A test against a scripted MCP server showing that an endless response body is cut off at a
  bounded size.
- A test showing that a credential header is not forwarded across a redirect to another origin, and
  a test that plants a credential in an `rmcp` error body and shows it redacted before it is
  bounded.
- A manual `MIGRATION.md` row for the `MCPClient::server_capabilities()` change, because
  `MCPClient` is `#[doc(hidden)]` and outside the API-surface snapshot.

ADR-0066 decided the pin policy and left "moving the lock from 2.1.0 to 3.x" to this phase. This
context was generated from that ADR without a discuss-phase interview. D-01 to D-05 below are the
ADR's five decisions; D-06 and D-07 are owner decisions taken after research; everything else is
listed under Claude's Discretion.

</domain>

<decisions>
## Implementation Decisions

The IDs below are Phase 60's own. ADR-0066 cites Phase 59's D-07, D-08 and D-09; those are always
written here with their phase ("Phase 59 D-07") so they are not confused with this phase's IDs.

### Version requirement (ADR-0066 decision 1)
- **D-01:** Both `rmcp` entries in the root `Cargo.toml`, the `[dependencies]` entry and the
  `[dev-dependencies]` entry, change together from `=2.1.0` to the caret requirement `"3.12"`. The
  floor is 3.12.0 and `Cargo.lock` holds the exact resolved version. The exact-pin habit ends for
  `rmcp`, so a future 3.x advisory fix is a lockfile bump, not a Paladin release. (Phase 59 D-07.)
  — **Reversibility:** costly — returning to an exact pin later means a manifest edit and a release
  for every `rmcp` patch consumers need.

### Feature set (ADR-0066 decision 2)
- **D-02:** The `rmcp` `auth` feature stays off. The OAuth client is the surface RUSTSEC-2026-0457
  concerns and no Paladin code path needs it; the caret requirement must not become a route to
  enabling it.

### Response-size caps (ADR-0066 decision 3)
- **D-03:** No custom Streamable HTTP client may bypass rmcp's size caps. Any code that supplies
  its own HTTP client to `rmcp`'s Streamable HTTP transport keeps rmcp's response-size limits in
  force; a hand-rolled client that reads bodies without a size cap is not allowed.

### Enforcement (ADR-0066 decision 4)
- **D-04:** Enforcement is GATE-06 plus this phase's SEC-08 and SEC-09 tests, with no new guard
  script. GATE-06 (`scripts/check-advisory-register.sh`, built in plan 59-08) checks the locked
  version against each register row's patched range, so a lock inside a patched range is what the
  gate accepts. This phase's SEC-08 and SEC-09 tests cover the rules above. No dedicated `rmcp`
  guard is added. (Phase 59 D-09.)

### Scope of the pin rule (ADR-0066 decision 5)
- **D-05:** The pin-policy change covers `rmcp` only; it is not a workspace-wide pin rule.
  `fastembed =7.1.0` and `ort =2.0.0-rc.13` stay exact pins and are not touched here. Their
  disposition is settled in Phase 68. (Phase 59 D-08.)

### Owner decisions after research (2026-12-03)
- **D-06:** Paladin builds its own stock `reqwest_mcp::Client` with redirect policy `Policy::none()`
  and hands it to `rmcp`'s Streamable HTTP transport; no redirect is followed, same-origin or
  cross-origin. `rmcp` 3.12's default client follows same-origin 307/308 and re-sends the bearer
  token and custom headers (measured in 60-RESEARCH.md), which would break the house rule. A stock
  `reqwest` client built by Paladin is not a "custom Streamable HTTP client" in the sense of SC2
  and D-03: `rmcp`'s own `StreamableHttpClient` implementation and its size caps stay in force
  (60-RESEARCH.md Option B).
- **D-07:** `MCPClient` carries the configured bearer and header values (zeroized, no `Debug`) so
  `rmcp` error text is redacted by exact match first, then by pattern, and only then bounded to
  512 characters.

### Claude's Discretion
ADR-0066 does not decide the following. They are open to research and planning, inside the locked
decisions above and the project's security instructions:

- The complete compile-fix edit list. The milestone research compile trial found three edits
  (`ClientInfo` renamed to `ClientConfig`; `MCPClient::server_capabilities()` returning
  `Option<Arc<ServerPeerInfo>>`; the test fixture's `call_tool` returning `CallToolResponse`), and
  the roadmap says that list may be incomplete for tests and examples.
- The exact 3.12.x patch version the lock resolves to.
- The design of the SEC-08 test: the scripted server, and where and how the bound is asserted.
- The design of the SEC-09 tests, inside D-06 and D-07.
- Where in the `MCPClient` error mapping the D-07 redaction is applied.
- The wording and placement of the `MIGRATION.md` row for `server_capabilities()`.
- Whether this phase also corrects the "3.9.0 floor" wording that ROADMAP.md and REQUIREMENTS.md
  still carry (see Specific Ideas).
- Plan and wave decomposition.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Pin policy and owner decisions
- `.planning/decisions/0066-rmcp-pin-policy.md` — ADR-0066 (Accepted, 2026-12-02): the source of
  D-01 to D-05, the advisory patched-range table, the considered options and the consequences.
- `.planning/phases/59-owner-decisions-gate-repair/59-CONTEXT.md` — Phase 59 D-07, D-08 and D-09,
  the owner decisions ADR-0066 records.
- `.planning/phases/59-owner-decisions-gate-repair/59-VERIFICATION.md` — records that ROADMAP
  Phase 60 SC1 still says "3.9.0 floor" and that the wording should follow ADR-0066 when this
  phase is planned.

### Phase scope and requirements
- `.planning/ROADMAP.md` § "Phase 60: rmcp 3 Migration" — the goal, the three success criteria and
  the scope notes.
- `.planning/REQUIREMENTS.md` — SEC-07, SEC-08, SEC-09.

### Milestone research (compile trial and pitfalls)
- `.planning/research/SUMMARY.md` — the "Phase B: rmcp 2 -> 3.12 (live exposure)" section and the
  "rmcp re-introduction paths" risk.
- `.planning/research/STACK.md`, `.planning/research/PITFALLS.md`,
  `.planning/research/ARCHITECTURE.md` — the `rmcp` sections behind that summary.

### Exception register and its guard
- `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml` — the three mirrored files that carry
  the RUSTSEC-2026-0457 and RUSTSEC-2026-0462 rows.
- `scripts/check-advisory-register.sh` and `tests/scripts/check-advisory-register_test.sh` — the
  register guard (GATE-06, `make check-advisory-register`) and its regression test. The test file
  also names both advisories.
- `.planning/phases/59-owner-decisions-gate-repair/59-08-SUMMARY.md` — how GATE-06 was built, and
  its note that the guard goes red once the lock moves until both `rmcp` rows are deleted in the
  same commit.

### Manifest, lock and migration register
- `Cargo.toml` — the `rmcp` `[dependencies]` entry (line 109) with the `http` and `reqwest_mcp`
  entries and their comments (lines 104 to 128), and the `rmcp` `[dev-dependencies]` entry
  (line 247).
- `Cargo.lock` — the resolved `rmcp` version (2.1.0 today).
- `MIGRATION.md` § 12 — sections 12.2 (Rust API changes) and 12.3 (Toolchain & dependencies).

### Arsenal MCP client code and tests
- `src/infrastructure/adapters/arsenal/mcp_protocol.rs` — `MCPClient` (line 62) and
  `server_capabilities()` (line 225); the file with most of the `rmcp` uses.
- `src/infrastructure/adapters/arsenal/mcp_streamable_http_adapter.rs`,
  `src/infrastructure/adapters/arsenal/mcp_stdio_adapter.rs` — the two transport adapters.
- `tests/integration/mcp_streamable_http_test.rs`, `tests/integration/mcp_stdio_test.rs`,
  `tests/integration/arsenal_execution_integration_test.rs`, `tests/unit/mcp_protocol_test.rs`,
  `examples/arsenal_stdio_tools.rs` — the tests and the example that name `rmcp`.
- `src/application/services/arsenal/arsenal_execution_service.rs`,
  `src/application/cli/config/loader.rs`, `crates/paladin-ports/src/output/arsenal_port.rs` — also
  name `rmcp`; not yet checked whether in code or only in comments.

### Security review rules
- `.github/instructions/security.instructions.md` — the manual credential-handling review:
  response bodies are redacted before truncation, and HTTP clients that send a credential header
  do not follow redirects.
- `crates/paladin-llm/src/redaction.rs` — the redaction helper that review names.

</canonical_refs>

<specifics>
## Specific Ideas

- **Floor wording drift.** ROADMAP.md Phase 60 success criterion 1 and REQUIREMENTS.md SEC-07 still
  say "3.12.x with a 3.9.0 floor". ADR-0066 lists "a caret requirement with a 3.9.0 floor" under
  Considered Options as rejected by the owner (Phase 59 D-07) in favour of the compile-trialled
  3.12.0 floor. D-01 is the binding figure: requirement `"3.12"`, floor 3.12.0.
- **Advisory bounds (ADR-0066 Context).** Any 3.12.x clears all four `rmcp` advisories:

  | Advisory | Patched | Unaffected | In the exception register |
  |---|---|---|---|
  | RUSTSEC-2026-0457 | `>= 3.7.0` | `< 2.0.0` | yes |
  | RUSTSEC-2026-0462 | `>= 3.9.0` | `< 0.2.0` | yes |
  | RUSTSEC-2026-0189 | `>= 1.4.0` | (none) | no |
  | RUSTSEC-2026-0461 | `>= 3.6.0` | `< 3.0.0` | no |

- **Row dates.** Per 59-08-SUMMARY, the two `rmcp` exception rows are dated 2027-01-15 and begin
  warning on 2026-12-16.
- **Same-commit rule.** ADR-0066's consequences say the two rows are deleted by the commit that
  moves the lock, and that GATE-06 turns red if the lock moves without that deletion.
- **MSRV.** `rmcp` 3.12.0 declares an MSRV of 1.88, so the move is MSRV-neutral against both the
  current floor and ADR-0064's 1.94.
- **Current feature sets (`Cargo.toml`).** `[dependencies]`: `client`, `transport-child-process`,
  `transport-streamable-http-client`, `transport-streamable-http-client-reqwest`, `reqwest`, with
  `default-features = false`. `[dev-dependencies]`: `server`, `transport-streamable-http-server`.
- **Paladin already supplies an HTTP client to rmcp.** `Cargo.toml` aliases `reqwest` 0.13 as
  `reqwest_mcp` because, per its comment, `reqwest_mcp::Client` is the exact type rmcp 2.1.0's
  `StreamableHttpClientTransport` is written against. D-03 applies to that path.
- **Shared transitive versions.** Comments in the root `Cargo.toml`,
  `crates/paladin-battalion/Cargo.toml` and `crates/paladin-eval/Cargo.toml` state that
  `schemars` 1.2.1 is resolved through `rmcp` 2.1.0, and the root manifest ties `http = "1"` and
  `reqwest` 0.13 to what `rmcp` itself requires. The lock move may change these.

</specifics>

## Success Criteria

From ADR-0066's positive consequences. ROADMAP.md's three success criteria remain the phase's
acceptance bar; these hold in addition once the phase is done.

- A future `rmcp` 3.x advisory fix reaches the tree by `cargo update -p rmcp`, with no manifest
  change.
- The two exception-register rows for `rmcp` (RUSTSEC-2026-0457 and RUSTSEC-2026-0462) are deleted
  by the commit that moves the lock; GATE-06 turns red if the lock moves without that deletion.
- Consumers who depend on `rmcp` through Paladin can resolve any 3.x at or above 3.12.0.

## Risk Summary

From ADR-0066's negative consequences.

- **Reversibility: costly.** Returning to an exact pin later means a manifest edit and a release
  for every `rmcp` patch consumers need.

<scope_fence>
## Scope Fence

Out of scope for Phase 60:

- Enabling the `rmcp` `auth` feature (D-02).
- A custom Streamable HTTP client, or any client that reads bodies without rmcp's size caps (D-03).
- A new `rmcp` guard script (D-04).
- Any change to the other exact pins. `fastembed =7.1.0` and `ort =2.0.0-rc.13` are settled in
  Phase 68 (D-05).
- A move to `rmcp` 4.x. It is outside the caret and needs a deliberate manifest edit and its own
  decision.
- Checking that every dependency-major `MIGRATION.md` row exists. Phase 64 (SEC-19) does that; this
  phase writes only its own row.

</scope_fence>

<deferred>
## Deferred Ideas

- A dedicated `rmcp` guard. ADR-0066 adds none, and says that if one is wanted later it is a new
  gate and belongs with Phase 60.
- The disposition of the `fastembed` and `ort` exact pins: Phase 68.
- `rmcp` 4.x: a future decision of its own.

</deferred>

---

*Phase: 60-rmcp-3-migration*
*Context gathered: 2026-12-03 via ADR Ingest Express Path*
