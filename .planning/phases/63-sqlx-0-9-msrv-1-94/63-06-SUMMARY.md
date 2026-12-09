---
phase: 63-sqlx-0-9-msrv-1-94
plan: 06
subsystem: infra
tags: [docker, postgres, mysql, sqlx, msrv, tls, evidence, ci]

requires:
  - phase: 63-03
    provides: sqlx 0.9.1, MSRV 1.94, Dockerfiles on rust:1.97.1-slim-bookworm
  - phase: 63-04
    provides: MIGRATION.md M-B-60 (MySQL TLS requirement) and the sqlx-cli 0.9.1 pin
provides:
  - owner-measured Docker builds of all three Dockerfiles on rust:1.97.1-slim-bookworm
  - Postgres contract suites green on sqlx 0.9 against the postgres:16-alpine compose image
  - mysql:8.0 container measurement confirming MIGRATION.md M-B-60
affects: [phase verification of SEC-10, SEC-11, SEC-12, MIGRATION.md M-B-60 wording]

tech-stack:
  added: []
  patterns:
    - "Evidence record in the 59-CI-EVIDENCE.md house form: Status table with SHA, exit and date per row, verbatim output under each item, Open items section"

key-files:
  created:
    - .planning/phases/63-sqlx-0-9-msrv-1-94/63-CI-EVIDENCE.md
  modified: []

key-decisions:
  - "The owner's reply counted as approval because every Status row is measured and passing; the rows record the owner-reported output, not an executor re-run"
  - "MIGRATION.md was not edited: M-B-60 is confirmed, not contradicted, and the plan forbids a docs edit here"

requirements-completed: [SEC-10]
requirements-contributed: [SEC-11]

coverage:
  - id: D1
    description: "Dockerfile, Dockerfile.chef and Dockerfile.server build on rust:1.97.1-slim-bookworm at a tree containing 5484bfc"
    requirement: "SEC-10"
    verification:
      - kind: manual
        ref: "63-CI-EVIDENCE.md Docker builds: exit 0 x3 at c0551e8 (956 s, 1279 s, 978 s), owner-reported"
        status: pass
    human_judgment: false
  - id: D2
    description: "Postgres contract suites on sqlx 0.9.1 against postgres:16-alpine: 182 passed, 0 failed, 0 SKIP lines"
    requirement: "SEC-11"
    verification:
      - kind: integration
        ref: "63-CI-EVIDENCE.md Postgres section: owner run at c0551e8, exit 0; executor apt-server run at 89efc5d also 182 passed"
        status: pass
    human_judgment: false
  - id: D3
    description: "mysql:8.0 (8.0.45), sqlx-cli 0.9.1 without mysql-rsa, cold cache: required exit 0, disabled exit 1 with 'RSA auth backend disabled', preferred exit 0"
    requirement: "SEC-11"
    verification:
      - kind: manual
        ref: "63-CI-EVIDENCE.md mysql:8.0 TLS matrix, owner-reported at c0551e8"
        status: pass
    human_judgment: false

duration: one executor session plus one checkpoint wait (owner build wall times sum to 3213 s)
completed: 2026-12-08
status: complete
---

# Phase 63 Plan 06: Docker, Postgres and mysql:8.0 Evidence Summary

**The three items no earlier plan could measure without a Docker daemon are now evidenced beside a SHA: all three Dockerfiles build on `rust:1.97.1-slim-bookworm`, the Postgres contract suites pass 182 of 182 on sqlx 0.9.1 against `postgres:16-alpine`, and the `mysql:8.0` container behaves exactly as MIGRATION.md M-B-60 says.**

## Commits

| Task | Commit | Content |
|------|--------|---------|
| 1 (tracer) | `327245b` | Evidence record with the executor's own run (apt Postgres, static `FROM` check) and commands for the rest |
| 2 | n/a | Blocking human-verify checkpoint; the owner ran the Docker, Postgres and mysql:8.0 items |
| 3 | `31c6f52` | Owner results recorded, `## Open items` replaced |

Both commits touch only `.planning/phases/63-sqlx-0-9-msrv-1-94/63-CI-EVIDENCE.md`.

## Results

All three owner runs: HEAD `c0551e8eed875653f065a0f56de666fdea80a0af` (contains `5484bfc` and `89efc5d`), 2026-12-08, Docker 29.9.2, `Cargo.lock` at sqlx 0.9.1.

| Item | Evidence source | Result |
|------|-----------------|--------|
| Docker builds (SEC-10, D-10) | owner, local `docker build -f` | `Dockerfile` exit 0 in 956 s; `Dockerfile.chef` exit 0 in 1279 s; `Dockerfile.server` exit 0 in 978 s; builder stage on `rust:1.97.1-slim-bookworm` in each |
| Postgres suites (D-08) | owner, local, compose `postgres-test` (`postgres:16-alpine`), CI's own command | exit 0; `test result: ok. 182 passed; 0 failed; 0 ignored; 0 measured; 313 filtered out; finished in 76.57s`; 0 `SKIP:` lines |
| mysql:8.0 TLS matrix (D-12) | owner, local, `mysql:8.0` container, `SELECT VERSION()` = 8.0.45, sqlx-cli 0.9.1 without `mysql-rsa`, `FLUSH PRIVILEGES` before each mode, plugin `caching_sha2_password` | `required` exit 0; `disabled` exit 1 `RSA auth backend disabled; enable feature mysql-rsa ... or use TLS.`; `preferred` exit 0 (self-signed cert) |

The executor's earlier Postgres run on a local Ubuntu apt server (`89efc5d`, 182 passed, 0 `SKIP:`) is kept in the evidence file as a cross-check; the compose-image run supersedes it as the D-08 evidence and the counts agree.

## Owner deviations from the given script (none affects a result)

- Postgres: the first run exited 101 before compiling (`Permission denied (os error 13)` creating `target/debug`, an empty root-owned `target/` on the host); the passing run used a scratch `CARGO_TARGET_DIR`, test command unchanged.
- Logs and the MySQL scratch directory went to the owner's session scratchpad, not `/tmp/pg.log` or a bare `mktemp -d`.
- The MySQL readiness wait was a TCP ping inside the container capped at 240 s.
- The MySQL step also printed the user-setup and flush exit codes and the auth plugin.
- The scripted `docker rmi` removed only `paladin-p63:dockerfile`; the other two images were removed afterwards.
- Cleanup was complete: no `paladin-p63` image or container, compose stack down with its volume removed, scratch sqlx-cli and target deleted. The password was never printed or logged.

## Deviations from Plan

None. The plan was executed as written. The mysql:8.0 result did not contradict M-B-60, so the "stop with a reported gap" branch did not apply.

## Gaps and follow-ups for the owner

- **No blocking gap.** SEC-10's Docker clause, D-08 and D-12 are all evidenced.
- **Evidence strength:** the three rows are owner-reported outputs on `c0551e8`, not executor-observed (no Docker daemon in the executor's environment) and not CI run URLs. The CI `Docker Build` and `Postgres Storage Contract Suites (live server)` jobs remain the gates on the pull request; no completed CI run for a phase-63 SHA is recorded in the evidence file.
- **Possible follow-up, MIGRATION.md M-B-60 wording:** the row says "Measured on MySQL 8.0.46 on 2026-12-07" (the Ubuntu apt build). The `mysql:8.0` container measured 8.0.45 with the same behaviour. The plan forbids editing MIGRATION.md here and M-B-60 is confirmed, so it was not touched. If wanted, add "and on the `mysql:8.0` container image (8.0.45)" to the measurement sentence in a later docs edit.
- **Carried over, unrelated to this plan:** `tests/scripts/check-migration-allowlist_test.sh` fails 2 of 51 on the real tree (pre-existing, in `deferred-items.md`); the SEC-11 flagged assumption from 63-05 (floor removal alone is red only under `--locked`) remains an open owner decision.

## Known Stubs

None. No source file changed.

## Threat Flags

None. T-63-22 is mitigated by the SHA, exit status and date beside every row and the owner checkpoint; T-63-23 by recording passwords only as `<redacted>` (`grep -cE 'MYSQL_ROOT_PASSWORD=[^<]'` prints 0); T-63-24 by the cold-cache `disabled` run failing with the RSA error rather than falling back.

## Next Phase Readiness

- SEC-10 is complete: GATE-09 boundary (63-05), literals and docs (63-03, 63-04) and now the Docker builds. SEC-11 and SEC-12 were already complete.
- Phase 63 has all six plans summarised; the next step is phase verification.

## Self-Check: PASSED

- FOUND: .planning/phases/63-sqlx-0-9-msrv-1-94/63-CI-EVIDENCE.md (sections: Environment probe, Status, Docker builds, Postgres contract suites, mysql:8.0 TLS matrix, Open items)
- FOUND: commits 327245b and 31c6f52
- Status table has no `not run here` row; no unredacted `MYSQL_ROOT_PASSWORD=` value
