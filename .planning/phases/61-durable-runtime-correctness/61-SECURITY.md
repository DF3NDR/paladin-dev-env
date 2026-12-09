---
phase: 61
slug: durable-runtime-correctness
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
created: 2026-12-07
---

# Phase 61 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Worker to run repository | Terminal status and outcome written by `transition_with_outcome` in the in-memory, SQLite and Postgres adapters | Run outcome, redacted and bounded error text |
| Submission to Treasurer | Allowance admission claimed, confirmed or abandoned around persist and enqueue | Allowance notices, spend settlements |
| Operator config to loader | Treasurer price and allowance fields read from YAML | Billing figures (not secrets) |
| Worker to webhook receiver | Existing Phase 27 delivery, enqueued only after a committed terminal or park write | Signed run-status payloads |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-61-01 (61-01) | Repudiation / Elevation of spend | `transition_with_outcome` in the three adapters | high | mitigate | One atomic step per adapter (single UPDATE with `status = from` in the WHERE; one write-lock section); clauses 2 and 6 prove no partial or mixed row; plan 61-07 proves no re-execution after a landed commit | closed |
| T-61-02 (61-01) | Tampering (SQL injection) | the new SQLite and Postgres UPDATE | high | mitigate | Every value through `QueryBuilder::push_bind`; only column names are literal; acceptance reads the two builders (canon class, also owned by /gsd-secure-phase) | closed |
| T-61-03 (61-01) | Information disclosure | persisted `error` text | medium | mitigate | The adapters store the text they are given and never log it; the worker keeps `bounded_run_error` (redact, then bound) above the call (plan 61-04 acceptance) | closed |
| T-61-04 (61-01) | Elevation of privilege (governance) | crate-wide `trait_method_added = "allow"` in paladin-ports | medium | mitigate | Allow mirrored by an allowlist entry (gate-enforced), justification states it is crate-wide and retired at the 0.12.0 re-pin; plan 61-08 lists it as a release-phase retirement item | closed |
| T-61-05 (61-01) | Denial of service | readers of pre-fix terminal rows | low | mitigate | Clause 7 plus the paladin-web DTO test pin that an all-None outcome on a terminal row reads and serialises without a panic (D-05) | closed |
| T-61-06 (61-02) | Tampering (silent precision loss in a billing figure) | Treasurer price and allowance fields | high | mitigate | `money_string` refuses any f64 whose shortest form exceeds 15 significant digits (D-12) on all seven fields (D-13); 19-digit price and allowance refusal tests through `Settings::load_from_file` | closed |
| T-61-07 (61-02) | Denial of service (a valid config refused) | the same fields | medium | mitigate | Rule never refuses at most 15 digits (`f64::DIGITS` argument); `unquoted_credible_prices_keep_their_decimal_value`, the boundary table and the quoted byte-identity test stay green | closed |
| T-61-08 (61-02) | Information disclosure | refusal message | low | accept | The message carries no value text (only the f64 is known) and prices are not secrets; the config crate adds only the key path | closed |
| T-61-09 (61-02) | Tampering (residual) | a value typed with 18 or more digits collapsing to 15 or fewer | low | accept | Changed by less than f64 resolution; closing it needs the loader rework D-12 rejected; documented in the `money_string` rustdoc | closed |
| T-61-10 (61-03) | Repudiation (false assurance from a masked flake) | the three named tests | medium | mitigate | Fixed by construction (gate; explicit window), never by retry, ignore, sleep or timeout (D-16); region-scoped greps prove no sleep or timeout remains in the two cancel test bodies; 20-run bar and stress variant in plan 61-08 | closed |
| T-61-11 (61-03) | Repudiation (overstated root cause) | FIXES-11 evidence | low | mitigate | SUMMARY and plan 61-08 evidence state "exposure eliminated, cause not established" (D-19) | closed |
| T-61-12 (61-03) | Denial of service (test hang without a wall-clock bound) | the two cancel tests | low | accept | The gate is released unconditionally after cancel() returns; a genuine hang is bounded by the CI job timeout (D-16 consequence, 61-RESEARCH R6) | closed |
| T-61-13 (61-04) | Repudiation / Elevation of spend | agent completion, persist_failure, persist_agent_halt, graph transition | high | mitigate | One atomic `transition_with_outcome` per site (D-02); CR-01 regression and the N-by-mode matrix assert one execution after a landed commit and no duplicate (run_id, attempt) | closed |
| T-61-14 (61-04) | Information disclosure | persist_failure error text | high | mitigate | `bounded_run_error` (redact, then bound) stays above the write; acceptance checks the order inside persist_failure (security.instructions.md "redact before truncate") | closed |
| T-61-15 (61-04) | Spoofing (false completion signal) | terminal events and webhook enqueue | medium | mitigate | Events, ack and webhook stay strictly after a successful terminal write; the terminal-write-fails tests assert zero terminal events | closed |
| T-61-16 (61-04) | Denial of service (lease held by retries) | terminal write error handling | medium | mitigate | No in-place retry (D-18, prohibition); errors surface as nack or Err exactly as before | closed |
| T-61-17 (61-05) | Tampering / Repudiation (allowance notice given back for a run that runs) | AdmissionSettlement and the submission lifecycle | medium | mitigate | Detached persist-enqueue-settle task (D-06); Drop no longer reads the row (D-07); drop-at-every-poll tests for submit and fork (D-09) | closed |
| T-61-18 (61-05) | Denial of service (stranded Queued row blocking its thread) | insert then enqueue | medium | mitigate | Both run in the detached task; the no-Treasurer drop test asserts row exists iff enqueued | closed |
| T-61-19 (61-05) | Denial of service (panic) | tokio::spawn outside a runtime; JoinError | medium | mitigate | `Handle::try_current()` with inline fallback (Pitfall 5); JoinError mapped to `RunSubmissionError::Backend`, never unwrapped | closed |
| T-61-20 (61-05) | Information disclosure | guard error log | low | mitigate | The line names the run id only; prohibition plus Drop-region grep | closed |
| T-61-21 (61-05) | Repudiation (residual) | process crash between claim and settlement; drop inside admit | low | accept | Documented residual kept in treasurer/mod.rs (D-08); a durable outbox is out of scope | closed |
| T-61-22 (61-06) | Tampering (an eval passing a run it should fail) | run_status_matches | low | mitigate | One explicit arm; test proves `cancelled` fails against a Completed run | closed |
| T-61-23 (61-06) | Elevation of privilege (governance) | crate-wide `enum_variant_added = "allow"` | medium | mitigate | Three-artifact break in one commit; gate script enforces the mirror; retirement at the 0.12.0 re-pin listed by plan 61-08 | closed |
| T-61-24 (61-07) | Repudiation (false assurance) | the matrix | medium | mitigate | K measured per scenario by a dry run; both modes; every route; prohibition against weakened assertions; the BeforeApply terminal row asserts the extra execution instead of hiding it | closed |
| T-61-25 (61-07) | Elevation of spend (duplicate settlement) | graph completion with Treasurer ledger | high | mitigate | Recording ledger asserts no SettlementKey settles twice in any fault row (Task 1) | closed |
| T-61-26 (61-08) | Repudiation (overstated guarantee) | ADR-0058 (g) note, evidence file | medium | mitigate | Figures derived from the code; non-deterministic replacement named (D-11); "cause not established" stated (D-19); judgment-tier prohibitions | closed |
| T-61-27 (61-08) | Tampering (code change hidden in a doc-only edit) | redis_fence.rs, node_cache/redis.rs | medium | mitigate | Comment-only diff gate in Task 1's verify (D-10) | closed |
| T-61-28 (61-08) | Information disclosure | phase diff | high | mitigate | Manual credential-handling review over the phase diff (security.instructions.md) plus `make security` and clippy `-D warnings` on the final tree | closed |
| T-61-29 (61-08) | Repudiation (masked flake) | 20-run bar | medium | mitigate | No re-runs to obtain 20 clean; stress variant as the discriminating check; failures recorded, never skipped | closed |
| T-61-30 (61-08) | Elevation of privilege (governance) | crate-wide semver lint allows | medium | mitigate | Listed under "Release-phase retirement" in the evidence file | closed |
| T-61-31 (61-09) | Denial of service (a run lost to one write fault) | run_once Resume and ResumeWith arms | high | mitigate | The redelivery restates the durable Waypoint's outcome instead of making a call the engine refuses; both regression tests and the three matrix sweeps assert the row never shows Failed | closed |
| T-61-32 (61-09) | Elevation of spend (second execution or settlement) | restated park, consumed-answers resume | high | mitigate | No engine call on a restated park; a Completed thread's stored outcome is returned without running a node; `assert_route_invariants` (unchanged) asserts execution counts, no (run_id, attempt) twice, and the attempt bump on every cell | closed |
| T-61-33 (61-09) | Repudiation (false assurance) | fault matrix | medium | mitigate | The cells move under the general invariants with the function body byte-identical; red output recorded before the fix; one mutation check per fix | closed |
| T-61-34 (61-09) | Spoofing (false or repeated signal) | `awaiting_input` webhook on a restated park | low | accept | Owner decision D-20: a park is notified at least once. The delivery is enqueued only after the park write committed and the ack, as on every route; a message delivered again for a parked run enqueues a second delivery, a real second POST because deliveries are not de-duplicated. Pinned at exactly one delivery per fault cell and exactly two for a twice-delivered message (Task 1); documented in MIGRATION 12.1 by plan 61-08 | closed |
| T-61-35 (61-09) | Information disclosure | new comments, logs and error paths | medium | mitigate | The change adds no log line and no error text; pending answer values are never formatted; the manual credential-handling review of security.instructions.md finds no key, secret or external response body touched (recorded in the SUMMARY) | closed |
| T-61-36 (61-09) | Denial of service (lease held by retries) | clear and park write error handling | medium | mitigate | No in-place retry (D-18, prohibition); errors surface from run_once exactly as before | closed |
| T-61-37 (61-09) | Denial of service (a stream that ends without a terminal event) | SSE subscriber attached during a restated-park dispatch | low | accept | The restated park calls no engine, so nothing is published while the thread is bound, and `unbind` then ends the subscriber's stream with no terminal event (events.rs :288, :318-321). The dispatch that wrote the park Waypoint already emitted `ParleyRaised` and `RunFinished`, and the run row reads `awaiting_input` for a client that polls after the close. No event is added (Task 1) | closed |
| T-61-38 (61-09) | Denial of service (an answer refused during a redelivery) | AwaitingInput claim arm, unchanged | low | accept | Owner decision D-22: between the claim flip and the restated park the row reads `running`, and `record_resume` refuses an answer with its existing typed error; the caller retries. The claim arm is not edited (region diff in Task 1) | closed |
| T-61-SC (61-01) | Tampering | package installs | low | accept | No package is installed by this plan (61-RESEARCH Package Legitimacy Audit: none) | closed |
| T-61-SC (61-06) | Tampering | package installs | low | accept | No package installed | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-61-01 | T-61-08 (61-02) | The message carries no value text (only the f64 is known) and prices are not secrets; the config crate adds only the key path | owner (plan 61-02 threat model) | 2026-12-07 |
| AR-61-02 | T-61-09 (61-02) | Changed by less than f64 resolution; closing it needs the loader rework D-12 rejected; documented in the `money_string` rustdoc | owner (plan 61-02 threat model) | 2026-12-07 |
| AR-61-03 | T-61-12 (61-03) | The gate is released unconditionally after cancel() returns; a genuine hang is bounded by the CI job timeout (D-16 consequence, 61-RESEARCH R6) | owner (plan 61-03 threat model) | 2026-12-07 |
| AR-61-04 | T-61-21 (61-05) | Documented residual kept in treasurer/mod.rs (D-08); a durable outbox is out of scope | owner (plan 61-05 threat model) | 2026-12-07 |
| AR-61-05 | T-61-34 (61-09) | Owner decision D-20: a park is notified at least once. The delivery is enqueued only after the park write committed and the ack, as on every route; a message delivered again for a parked run enqueues a second delivery, a real second POST because deliveries are not de-duplicated. Pinned at exactly one delivery per fault cell and exactly two for a twice-delivered message (Task 1); documented in MIGRATION 12.1 by plan 61-08 | owner (plan 61-09 threat model) | 2026-12-07 |
| AR-61-06 | T-61-37 (61-09) | The restated park calls no engine, so nothing is published while the thread is bound, and `unbind` then ends the subscriber's stream with no terminal event (events.rs :288, :318-321). The dispatch that wrote the park Waypoint already emitted `ParleyRaised` and `RunFinished`, and the run row reads `awaiting_input` for a client that polls after the close. No event is added (Task 1) | owner (plan 61-09 threat model) | 2026-12-07 |
| AR-61-07 | T-61-38 (61-09) | Owner decision D-22: between the claim flip and the restated park the row reads `running`, and `record_resume` refuses an answer with its existing typed error; the caller retries. The claim arm is not edited (region diff in Task 1) | owner (plan 61-09 threat model) | 2026-12-07 |
| AR-61-08 | T-61-SC (61-01) | No package is installed by this plan (61-RESEARCH Package Legitimacy Audit: none) | owner (plan 61-01 threat model) | 2026-12-07 |
| AR-61-09 | T-61-SC (61-06) | No package installed | owner (plan 61-06 threat model) | 2026-12-07 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-07 | 40 | 40 | 0 | /gsd-secure-phase orchestrator (ASVS L1, register authored at plan time) |

### Audit notes 2026-12-07

- Depth is ASVS level 1: mitigations were confirmed by reading and grepping the implementation
  for a sample of the register (T-61-01, -02, -03, -04, -06, -10, -13, -14, -17, -19, -21, -22,
  -23, -25, -27, -30) and by the phase's own evidence (61-VERIFICATION.md,
  61-CORRECTNESS-EVIDENCE.md, the plan SUMMARYs) for the rest. No auditor subagent ran.
- T-61-28 was open at the start of this audit. `make security` failed on the final tree on two
  advisories published 2026-12-06 against `serde_json` 1.0.150: RUSTSEC-2026-0649 (RawValue from
  Map skips JSON validation) and RUSTSEC-2026-0650 (parsing Value from untrusted input can
  overflow the stack). The owner chose to fix rather than accept: `Cargo.lock` now pins
  `serde_json` 1.0.157 and `make security` reports "advisories ok, bans ok, licenses ok,
  sources ok" with the 12 already allowlisted warnings. The advisories were not introduced by
  Phase 61; they postdate `main`'s last green run (2026-12-03).
- The manual credential-handling review recorded in 61-CORRECTNESS-EVIDENCE.md covers the phase
  diff; the lockfile bump touches no first-party code.
- There is still no merge-gating Rust SAST (security.instructions.md, "Known gap"); this audit
  does not claim taint-analysis coverage.

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-07
