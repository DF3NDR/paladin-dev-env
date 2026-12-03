---
phase: 59-owner-decisions-gate-repair
plan: 02
subsystem: security-governance
tags: [rustsec, advisory-register, review-date, cargo-deny, cargo-audit, governance]
status: complete

requires:
  - phase: 59
    provides: "Plan 59-01 ADR-0064 (MSRV 1.94), ADR-0065 (chrono disposition), ADR-0066 (rmcp caret 3.12)"
provides:
  - "All 23 SECURITY-EXCEPTIONS.md register rows carry a plain ISO review_date later than 2026-12-02"
  - "Conditional wording moved out of review_date into revisit_condition on the eleven formerly free-text rows"
  - "Ten long-lived rows re-measured 2026-12-02 and their stale reasons corrected"
  - "deny.toml and .cargo/audit.toml comment prose mirrored in the same commits (ADR-0024)"
affects: [59-08, 60-rmcp-migration, 63-msrv-and-sqlx, 64-utoipa-register-close-out]

tech-stack:
  added: []
  patterns:
    - "Register date is data a script can read; conditions live in revisit_condition"
    - "A row retired by a phase is dated shortly after that phase so a slip turns the guard red"
    - "Long-lived families get distinct dates so no single day lapses them all"

key-files:
  created: []
  modified:
    - SECURITY-EXCEPTIONS.md
    - deny.toml
    - .cargo/audit.toml

key-decisions:
  - "rmcp rows 2027-01-15; rsa and libsqlite3-sys 2027-02-15; zip x6, paste, chrono-tz 2027-03-01; chrono 2027-06-30 (D-12, D-20)"
  - "Long-lived family dates: testcontainers 2027-06-15, rust-s3 2027-06-30, content 2027-07-15, CLI 2027-07-30 (D-15)"
  - "No long-lived row was retired: every one needs a manifest edit, none clears by cargo update alone (D-14)"

requirements-completed: [SEC-18]

duration: ~25min
completed: 2026-12-02
---

# Phase 59 Plan 02: Re-date the Advisory Register Summary

**All 23 advisory-register rows now carry a plain ISO review_date (2027-01-15 to 2027-07-30) with conditional wording in revisit_condition, and the ten long-lived rows have measured, dated reasons with stale claims corrected.**

## Performance

- **Tasks:** 3 of 3 (Task 1 was the tracer)
- **Files modified:** SECURITY-EXCEPTIONS.md, deny.toml, .cargo/audit.toml
- **No Cargo.toml, Cargo.lock or guard-script change.** Data and comment prose only (RESEARCH Pitfall 1: data before the date clause that plan 59-08 adds).

## Accomplishments

- Task 1 (tracer): both rmcp rows re-dated to 2027-01-15, reason names Phase 60 and ADR-0066. Tracer gate (auto mode): the `<verify>` command was re-run after the commit and exited 0, so expansion proceeded.
- Task 2: rsa and libsqlite3-sys 2027-02-15 (Phase 63); six zip rows, paste, chrono-tz 2027-03-01 (Phase 64); chrono 2027-06-30 with the three ADR-0065 triggers (fork or successor, vulnerability-class advisory, direct dependency drops chrono) in revisit_condition.
- Task 3: ten long-lived rows re-measured and re-dated by family; four distinct dates.
- Date distribution across the 23 rows: 2027-01-15 x2, 2027-02-15 x2, 2027-03-01 x8, 2027-06-15 x2, 2027-06-30 x4, 2027-07-15 x2, 2027-07-30 x3.

## Task Commits

1. Task 1 (tracer): `29be23c` - re-date the two rmcp register rows to 2027-01-15
2. Task 2: `9ce69e4` - re-date the register rows a v0.12.0 phase retires
3. Task 3: `88778a8` - re-measure and re-date the ten long-lived register rows

## Per-row measurement table

All commands run 2026-12-02. `TREE` = `cargo tree --locked --workspace --all-features -e normal,build,dev -i <crate>@<locked version>`. `INDEX` = read-only lookup at `https://index.crates.io/`. `ADVDB` = raw advisory file in the RustSec advisory-db repository.

| Row | Crate | Command run | Result | Lockfile-only? | New date |
|-----|-------|-------------|--------|----------------|----------|
| RUSTSEC-2023-0071 | rsa 0.9.10 | TREE; INDEX sqlx-mysql, rsa; ADVDB; read of sqlx-mysql 0.8.6 `src/connection/auth.rs` | Reached via sqlx-mysql 0.8.6 under paladin-storage's optional `mysql` feature (prints nothing without `--all-features`). Advisory now lists patched `>= 0.10.0`; rsa 0.10.0 is published; sqlx-mysql 0.9.0 and 0.9.1 require `rsa ^0.10.0-rc.18` as an optional dependency. sqlx-mysql 0.8.6 uses rsa only for `RsaPublicKey` + `Oaep` password encryption (no private-key operation). | No (sqlx 0.9, Phase 63) | 2027-02-15 |
| RUSTSEC-2026-0459 | libsqlite3-sys 0.30.1 | TREE | Via sqlx-sqlite 0.8.6 -> sqlx (and sqlx-macros-core). Retired by Phase 63. | No | 2027-02-15 |
| RUSTSEC-2026-0367 / -0368 / -0369 / -0429 / -0545 / -0548 | zip 3.0.0 | TREE | Build-dependency of utoipa-swagger-ui 9.0.2 under paladin-web. Retired by Phase 64. | No | 2027-03-01 |
| RUSTSEC-2024-0436 | paste 1.0.15 | TREE; INDEX utoipa-axum | Sole parent is utoipa-axum 0.2.0 (not utoipa, as the row said). utoipa-axum 0.3.0 depends on `pastey ^0.2` and `utoipa ^6.0.0`. | No | 2027-03-01 |
| RUSTSEC-2026-0555 | chrono-tz 0.10.4 | TREE | Sole parent paladin-storage. ADR-0065 spike in Phase 64. | No | 2027-03-01 |
| RUSTSEC-2026-0543 | chrono | ADR-0065 | Stays on 0.4.x under the governed exception; three event triggers. | n/a | 2027-06-30 |
| RUSTSEC-2025-0111 | tokio-tar 0.3.1 | TREE; INDEX testcontainers; ADVDB | Sole parent testcontainers 0.24.0 (dev). Advisory `patched = []`. testcontainers 0.25.1 and later depend on astral-tokio-tar, not tokio-tar. Requirement is `0.24.0`. | No | 2027-06-15 |
| RUSTSEC-2025-0134 | rustls-pemfile 2.2.0 | TREE; INDEX bollard, tonic, qdrant-client, testcontainers | Two edges: bollard 0.18.1 (via testcontainers 0.24.0) and tonic 0.12.3 (via qdrant-client 1.18.0). bollard 0.20+ and tonic 0.14 declare no rustls-pemfile; testcontainers 0.27.0+ needs bollard ^0.20 (0.26.4 is yanked). The qdrant edge could clear by a lock bump (requirement `1.14` admits 1.19), the testcontainers edge cannot. | No (testcontainers edge) | 2027-06-15 |
| RUSTSEC-2026-0194 / -0195 | quick-xml 0.32.0 | TREE; INDEX rust-s3, aws-creds; ADVDB | Parents aws-creds 0.37.0 and rust-s3 0.35.1. rust-s3 0.38.0 and 0.39.0 depend on quick-xml ^0.41 and aws-creds ^0.40.0. Requirement is `0.35.1`. The 0.41.0 instance (rss) is already patched. | No (one manifest bump) | 2027-06-30 |
| RUSTSEC-2026-0249 | smartstring 1.0.1 | TREE; INDEX minidom, rxml | rxml 0.9.1 -> minidom 0.15.2 -> rust-s3 0.35.1. rust-s3 0.38+ -> minidom 0.16 -> rxml 0.11, which has no smartstring. | No (same rust-s3 bump) | 2027-06-30 |
| RUSTSEC-2026-0187 | lopdf 0.34.0 | TREE; INDEX pdf-extract; trial resolve in a scratch crate under the scratchpad (outside the repository); ADVDB | Advisory patched `>= 0.42.0`; pdf-extract 0.12.x depends on lopdf ^0.42. Trial resolve of `pdf-extract = "0.12"` locked pdf-extract 0.12.1, lopdf 0.42.0 and **ttf-parser 0.25.1**; ttf-parser's advisory (unmaintained, `patched = []`) is not in this lock today. | No | 2027-07-15 |
| RUSTSEC-2025-0057 | fxhash 0.2.1 | TREE; INDEX scraper, selectors | selectors 0.26.0 via scraper 0.23.1. selectors 0.36+ use rustc-hash; scraper 0.26 to 0.29 require selectors ^0.36 to ^0.41. Requirement is `0.23.1`. | No | 2027-07-15 |
| RUSTSEC-2025-0119 | number_prefix 0.4.0 | TREE; INDEX indicatif | Sole parent indicatif 0.17.11 (optional `cli`). indicatif 0.18.3+ uses unit-prefix. Requirement is `0.17`. | No | 2027-07-30 |
| RUSTSEC-2021-0141 | dotenv 0.15.0 | TREE; grep of call sites; INDEX dotenvy | Sole parent is the facade; five `dotenv::dotenv()` call sites (two binaries under `cfg(debug_assertions)`, integration tests). dotenvy 0.15.7 is the drop-in. | No | 2027-07-30 |
| RUSTSEC-2024-0449 | unsafe-libyaml 0.2.11 | TREE; INDEX serde_yaml | Unchanged: serde_yaml 0.9.34+deprecated is still the newest 0.9 and needs unsafe-libyaml ^0.2.11. | No | 2027-07-30 |

## Verification

- `make check-advisory-register` exits 0 after every commit (23 rows, 23 deny.toml entries, 14 .cargo/audit.toml entries).
- `make test-shell-guards` exits 0 (85 assertions).
- ISO-date python check over the register: 23 rows, every `review_date` matches `YYYY-MM-DD`, is later than 2026-12-02, and every `revisit_condition` is non-empty.
- Register id order identical to the pre-edit baseline; per-id `grep -c` counts across the three files unchanged.
- `git diff --stat -- Cargo.toml Cargo.lock` is empty.
- Not run here: `make security`. cargo-audit and cargo-deny are not installed in the sandbox; CI's `Security Audit` and `License & Dependency Policy` jobs on the PR head are that measurement, recorded by plan 59-11.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] rsa row described the wrong dependency path and a false compensating control**
- **Found during:** Task 2 (rsa re-measurement)
- **Issue:** The row said rsa arrives through testcontainers-based integration tests and is "dev/test only". `cargo tree` shows it arrives through paladin-storage's optional `mysql` feature (also part of the facade's `storage-mysql`, `storage` and `full`), so it can be in a user's build. The compensating control ("never by a shipped release binary") did not hold for that case.
- **Fix:** Corrected `path`, `why_present`, `scope`, `compensating_control` and `why_not_fixable`. The new control is a measured fact: sqlx-mysql 0.8.6 uses rsa only for public-key (`RsaPublicKey` + `Oaep`) password encryption, with no private-key operation, which is what the Marvin side channel leaks.
- **Files modified:** SECURITY-EXCEPTIONS.md, .cargo/audit.toml, deny.toml (comments)
- **Commit:** 9ce69e4

**2. [Rule 1 - Bug] paste row named the wrong parent**
- **Found during:** Task 2
- **Issue:** The row said paste comes via utoipa; the tree shows utoipa-axum 0.2.0 is its only parent.
- **Fix:** Corrected `path`, `why_present`, `why_not_fixable`; mirrored the deny.toml comment.
- **Commit:** 9ce69e4

**3. [Rule 1 - Bug] Stale why_not_fixable claims on five long-lived rows**
- **Found during:** Task 3
- **Issue:** "No rust-s3 release uses quick-xml >= 0.41" (false since 0.38.0); "no fixed rsa" (patched `>= 0.10.0`); tokio-tar, fxhash, number_prefix and dotenv reasons said only "not migrated" without naming the manifest requirement that would have to move.
- **Fix:** Rewrote each reason with the measured path, upstream fix, manifest requirement and "lockfile-only: no", dated 2026-12-02; corrected the matching `.cargo/audit.toml` comments.
- **Commit:** 88778a8

### Plan statements adjusted

- The plan said astral-tokio-tar "carries its own unmaintained notice". I could not read the advisory database directory listing (GitHub API access is not enabled in this session), so the tokio-tar row says that astral-tokio-tar's own advisory status was not re-read, rather than asserting it.
- The plan said testcontainers 0.27.1+ uses astral-tokio-tar. The index shows 0.25.1 is the first release that does; the row uses the measured version.
- The plan said `rsa ^0.10.0-rc.18` is a prerelease that sorts below 0.10.0. That is true of the version, but the requirement itself admits 0.10.0; the row says so.
- Retirements: none. Every long-lived row needs a manifest edit, so D-14's lockfile-only retirement did not apply.

**Total deviations:** 3 auto-fixed (all Rule 1, register data), 0 architectural.

## Issues Encountered

None blocking. The rustls-pemfile qdrant edge could clear by `cargo update -p qdrant-client` alone, but the testcontainers edge could not, so the row stays; the plan forbids running that update.

## Known Stubs

None.

## Threat Flags

None. No file added or changed introduces a new network endpoint, auth path or trust-boundary schema.

## Next Phase Readiness

- Plan 59-08 can add the date clause to `scripts/check-advisory-register.sh`: every row already parses as an ISO date later than 2026-12-02.
- Phases 60, 63 and 64 each delete the rows this plan dated shortly after them (2027-01-15, 2027-02-15, 2027-03-01). A slip turns the guard red.

## Self-Check: PASSED

- FOUND: SECURITY-EXCEPTIONS.md, deny.toml, .cargo/audit.toml (modified, committed)
- FOUND commits: 29be23c, 9ce69e4, 88778a8
