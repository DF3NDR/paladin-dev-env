---
phase: 64
slug: utoipa-trio-advisory-register-close-out
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
created: 2026-12-09
---

# Phase 64 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| crates.io registry to `Cargo.lock` | New and bumped third-party code enters the build: the utoipa 6 family, `zip` 9.4.1, `serde_with` 3.21.0, patched `event-listener` and `rustix`; `scc` leaves | Third-party source code |
| Committed `openapi.json` to API consumers and the CI client generator | A published contract; a wire-visible change reaches consumers | API schema (not secret) |
| Register files and advisory database to `make security` and CI required checks | Suppressions and advisory classes decide whether a known advisory fails the build | Advisory ids, exception rows |
| Persisted run schedules to `parse_run_cron` / `next_after` | Operator-authored cron expressions and IANA names are re-parsed on every tick; a parse failure stops the schedule firing | Cron expressions, timezone names |
| External advisory sources and the GitHub code-scanning UI to phase evidence | Mapping and alert state reported by the owner, not readable by the agent (HTTP 403) | Alert numbers, advisory ids, alert state |
| `MIGRATION.md` and CHANGELOG to downstream consumers | Consumers rely on these to adapt to dependency majors no tool reports | Public documentation |

---

## Threat Register

Register authored at plan time (`<threat_model>` blocks in plans 64-01 to 64-07). Verified at ASVS level 1 (grep depth) on the tree at `d7b3bcb` (merge of PR #71) plus the UAT commit.

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-64-01 | Tampering | `cron::tests` pin values | medium | mitigate | 12 `dst_pin_` / `pin_` tests in `crates/paladin-storage/src/cron.rs`; predicted-vs-measured table in `64-01-SUMMARY.md` | closed |
| T-64-02 | Denial of service | future spike changing schedule firing | medium | mitigate | The `dst_pin_` (9) / `pin_` split exists in `cron.rs`, so a DST difference routes to the owner (D-08) and any other falls back | closed |
| T-64-03 | Repudiation | ADR-0065 amendment | low | mitigate | Dated "Phase 64 amendment (2026-12-08)" section citing D-08 in `.planning/decisions/0065-*.md`; original decision text kept | closed |
| T-64-04 | Tampering | `Cargo.lock` (new crates) | medium | mitigate | `64-RESEARCH.md` Package Legitimacy Audit: "Packages flagged as suspicious [SUS]: none"; `make security` exits 0 on the final tree | closed |
| T-64-SC (64-02) | Tampering | cargo dependency updates | high | mitigate | Same audit; `cargo deny check` (sources, bans, licenses) passes; `zip` locked at 9.4.1 | closed |
| T-64-05 | Information disclosure / Tampering | `openapi.json` | medium | mitigate | `64-SPEC-DIFF.md` records the D-01..D-04 classification and sha256 values; the comparison was proven red first (`64-NEGATIVE-RUNS.md`) | closed |
| T-64-06 | Tampering | v0.9 golden fixture | medium | mitigate | `64-02-SUMMARY.md` records the frozen v0.9 golden as byte-identical, with the golden test in the gate list | closed |
| T-64-07 | Repudiation | `SECURITY-EXCEPTIONS.md` | low | mitigate | Guard red run recorded in `64-NEGATIVE-RUNS.md` before deletion; `scripts/check-advisory-register.sh` exits 0 | closed |
| T-64-08 | Denial of service (build) | `zip` build-dependency | low | accept | Accepted risk AR-64-01 | closed |
| T-64-09 | Tampering / Spoofing | `osv-scanner` binary | high | mitigate | `64-OSV-ALERTS.md` records `osv-scanner` as not installed and that no binary was downloaded; the owner checkpoint was used | closed |
| T-64-10 | Repudiation | `64-OSV-ALERTS.md` mapping | medium | mitigate | The mapping table carries a "Mapping source" column and the alert-23 verdict names its source and date | closed |
| T-64-11 | Tampering | alert-number to advisory-id table (A1) | low | mitigate | Assumption A1 settled by the owner's run on 2026-12-08, recorded in the D-15 section of `64-CLOSEOUT.md` | closed |
| T-64-12 | Elevation of privilege / Tampering | unsound unsafe code in `event-listener`, `rustix`, `scc` | medium | mitigate | `Cargo.lock`: `event-listener` 5.4.2, `rustix` 1.1.6, `scc` absent; `cargo audit` reports no unsound warning | closed |
| T-64-13 | Tampering | future unsound advisories passing as warnings | medium | mitigate | D-13 gate present in `.cargo/audit.toml` and `deny.toml`; red run on the pre-bump lock in `64-NEGATIVE-RUNS.md` | closed |
| T-64-14 | Denial of service (CI) | gate turning `main` red on a known warning | low | mitigate | Bump commit `bae2cdb` is an ancestor of gate commit `e2557ac`; Security Audit and License & Dependency Policy passed on PR #71 | closed |
| T-64-15 | Repudiation | alert-23 governing row | medium | mitigate | Alert 23 (GHSA-7gcf-g7xr-8hxj) was fixed, not governed: `serde_with` 3.21.0 in `Cargo.lock` (`65d8252`), disposition recorded in `64-OSV-ALERTS.md`; no exception row is needed | closed |
| T-64-SC (64-04) | Tampering | cargo dependency updates | high | mitigate | Only named `cargo update -p` specs (`64-04-SUMMARY.md`: `bae2cdb` and `65d8252` touch only `Cargo.lock`); `cargo deny check` passes | closed |
| T-64-16 | Denial of service | schedule firing after a parser change | high | mitigate | The parser did not change: `64-SPIKE.md` outcome is FALLBACK (D-11), `croner` stays at 2.2.0 and the D-07 pins pass on it | closed |
| T-64-17 | Tampering | stale bundled tzdata (`chrono-tz` 0.10.4) | medium | accept | Accepted risk AR-64-02 | closed |
| T-64-18 | Spoofing (input validation) | timezone name acceptance widening under jiff | medium | mitigate | `pin_lowercase_zone_names_are_unknown_timezone` and `pin_factory_zone_is_unknown_timezone` exist in `cron.rs`; the cron parser did not move to jiff: `croner` stays at 2.2.0 and `crates/paladin-storage` has no `jiff` dependency | closed |
| T-64-19 | Repudiation | D-09 verdict | low | mitigate | `64-SPIKE.md` records the commands and raw results; the unreachable tracker (HTTP 403) is counted as FAIL | closed |
| T-64-SC (64-05) | Tampering | `croner` 5 / `jiff` / `jiff-tzdb` (spike path) | high | mitigate | The spike path was not taken: `croner` stays at 2.2.0 and `jiff-tzdb` is absent from `Cargo.lock`. `jiff` itself is in the lock (0.2.27 via `env_logger`, 1.1.0 via `rmcp` 3.12.1 since Phase 60), but not through this phase or the cron path | closed |
| T-64-20 | Repudiation | missing SEC-19 rows | low | mitigate | `MIGRATION.md` §12 carries the `paladin-web` utoipa 6 rows; D-17 completeness table in `64-CLOSEOUT.md` | closed |
| T-64-21 | Tampering | allowlist drift | low | mitigate | `scripts/check-migration-allowlist.sh` exits 0 (register and allowlist set-equal, 11 pairs) | closed |
| T-64-22 | Information disclosure | docs | low | accept | Accepted risk AR-64-03 | closed |
| T-64-23 | Repudiation | `64-CLOSEOUT.md` gate claims | medium | mitigate | Each gate is recorded with its command, SHA, exit code and date in `64-CLOSEOUT.md` | closed |
| T-64-24 | Repudiation | OSV alert closure | medium | mitigate | `64-CLOSEOUT.md` states the executor did not verify GitHub state and records the owner's report; the owner then confirmed alerts 23, 24 and 25 closed after the merge (`64-UAT.md` test 1, 2026-12-09) | closed |
| T-64-25 | Tampering | intermediate commits with a red guard | low | mitigate | Per-commit guard runs through the `ADVISORY_REGISTER_ROOT` seam recorded in `64-CLOSEOUT.md` | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-64-01 | T-64-08 | `zip` runs only in `utoipa-swagger-ui`'s build script over its own vendored bundle. The move to 9.4.1 removed the six advisories, so the residual risk is a build-time failure, not a runtime exposure. | Plan 64-02 threat model | 2026-12-08 |
| AR-64-02 | T-64-17 | `chrono-tz` 0.10.4 bundles tzdata 2025b and has no patched version. It is carried under the governed RUSTSEC-2026-0555 exception (review date 2027-06-30) with event triggers (croner >= 5.0.2, a rule change in a used zone). The effect is schedule timing, not a security boundary. The owner accepted the fallback basis in UAT test 2. | DF3NDR (owner) | 2026-12-09 |
| AR-64-03 | T-64-22 | The docs name advisory ids and crate versions that are already public in `Cargo.lock` and the RustSec database. | Plan 64-06 threat model | 2026-12-08 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-09 | 28 | 28 | 0 | /gsd-secure-phase 64 (orchestrator, ASVS L1 grep depth; no auditor spawned, register authored at plan time with zero open) |

Not covered by this audit: CodeQL reported 13 alerts on PR #71 (7 `rust/cleartext-logging` in `src/config/treasurer.rs` tests, 2 deserialization in `crates/paladin-web/src/thread_controller.rs`, 4 deserialization in `tests/integration/mcp_streamable_http_test.rs`). They were triaged as false positives in a PR comment and are open on `main`; none is in a Phase 64 threat-model component, and they have no rows in `CODEQL-DISMISSALS.md` yet. CodeQL is advisory-only in this repository.

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
