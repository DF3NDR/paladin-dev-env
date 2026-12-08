# Phase 63 sqlx 0.9 and MSRV 1.94 — CI Evidence Record (SEC-10 Docker clause, D-08, D-12)

**Phase:** 63-sqlx-0-9-msrv-1-94
**Plan:** 63-06
**Branch:** `claude/inspiring-rubin-pf3kvg`
**Written:** 2026-12-08 (Task 1; the owner results are added by Task 3 after the checkpoint)
**HEAD (`EV_HEAD`):** `89efc5de307736a8e84c2922be1ec104b79c6b43`
**63-03 task commit (sqlx 0.9.1, MSRV 1.94, Dockerfiles on `rust:1.97.1-slim-bookworm`):** `5484bfc1dbaf7f500777cf1a49a77995ba79cb4b`
**63-04 sqlx-cli pin commit:** `8a5cad07c27fdd2942e372cbed07ff10159872ae`

This record follows the `59-CI-EVIDENCE.md` house form. Every figure is the output of a command run beside the SHA it
ran on. An item with no run is marked `not run here`; nothing is assumed. No credential is recorded: throwaway
passwords appear only as `<redacted>`, and the Postgres URL is the CI compose file's documented test credential
(`docker/docker-compose.test.yml`, a tmpfs-backed throwaway container).

## Environment probe

`docker --version`: `Docker version 29.9.3, build 5457199` (client only).

`docker info`, error line:

```text
failed to connect to the docker API at unix:///var/run/docker.sock; check if the path is correct and if the daemon is running: dial unix /var/run/docker.sock: connect: no such file or directory
```

There is no Docker daemon, so no image can be built or pulled here, and the `postgres:16-alpine` and `mysql:8.0`
container images cannot be run. This container does carry distro server packages (Ubuntu 24.04 apt: PostgreSQL
16.15, MySQL 8.0.46). Only the Postgres one was used, and it is recorded below as what it is: a local apt server,
not the compose container.

## Status

| Item | How measured | SHA | Exit | Date | Result |
|------|--------------|-----|------|------|--------|
| Docker builds: `Dockerfile`, `Dockerfile.chef`, `Dockerfile.server` | not run here | n/a | n/a | n/a | not run here (no Docker daemon). Static check only: all three `FROM` lines read `rust:1.97.1-slim-bookworm` at `EV_HEAD`. That is not a build. |
| Postgres contract suites (D-08) | local command, live Ubuntu apt PostgreSQL 16.15 server on 127.0.0.1:5433 (not the `postgres:16-alpine` compose container) | `89efc5de307736a8e84c2922be1ec104b79c6b43` | 0 | 2026-12-08 | 182 passed, 0 failed, 0 `SKIP:` lines. Pending owner or CI confirmation against the compose container (`Postgres Storage Contract Suites (live server)`). |
| mysql:8.0 TLS matrix (D-12) | not run here | n/a | n/a | n/a | not run here (needs the `mysql:8.0` container image). |

CI state for `EV_HEAD` when this was written: the `ci.yml` run `48111541340` for `89efc5de307736a8e84c2922be1ec104b79c6b43`
was `queued`, with the jobs `Postgres Storage Contract Suites (live server)` (check-run `147638015186`) and `Docker Build`
not yet started; no conclusion exists for either. Read via `gh api repos/DF3NDR/paladin-dev-env/commits/89efc5de307736a8e84c2922be1ec104b79c6b43/check-runs`.
No earlier phase-63 SHA has a completed Docker or Postgres job either: the runs for `1c271e6` and `a0f9339` ended `cancelled`
(superseded by later pushes). The CI `Docker Build` job builds `Dockerfile` only, and only after `lint` and `test` pass;
`Dockerfile.chef` and `Dockerfile.server` need a local build either way.

## Docker builds (SEC-10, D-10)

**Result: not run here.** No daemon.

Static fact at `EV_HEAD` (`grep -n 'FROM ' Dockerfile Dockerfile.chef Dockerfile.server`):

```text
Dockerfile:10:FROM rust:1.97.1-slim-bookworm AS builder
Dockerfile.chef:10:FROM rust:1.97.1-slim-bookworm AS chef
Dockerfile.server:19:FROM rust:1.97.1-slim-bookworm AS builder
```

Commands for the checkpoint (a machine with Docker, this branch at `89efc5de307736a8e84c2922be1ec104b79c6b43` or later;
each prints its own exit status and wall time):

```bash
for spec in "Dockerfile paladin-p63:dockerfile" "Dockerfile.chef paladin-p63:chef" "Dockerfile.server paladin-p63:server"; do
  set -- $spec
  start=$(date +%s)
  docker build -f "$1" -t "$2" . ; rc=$?
  echo "$1 exit=$rc wall=$(( $(date +%s) - start ))s sha=$(git rev-parse HEAD) date=$(date -u +%F)"
done
docker rmi paladin-p63:dockerfile paladin-p63:chef paladin-p63:server
```

Alternative for `Dockerfile` only: the CI `Docker Build` job on a SHA at or after `5484bfc1dbaf7f500777cf1a49a77995ba79cb4b`
(its measured wall time on 2026-08-03 was 2946 s for the two-platform build, so it is slow).

## Postgres contract suites (D-08)

**Result: measured, pending confirmation against the compose container.**

Server: `psql -Atc 'select version()'` printed
`PostgreSQL 16.15 (Ubuntu 16.15-0ubuntu0.24.04.1) on x86_64-pc-linux-gnu, compiled by gcc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0, 64-bit`.
It was started for this run only (`initdb --auth=trust`, data directory under `/var/tmp`, port 5433, role `paladin`,
database `paladin_waypoint_test`), `pg_isready` answered `127.0.0.1:5433 - accepting connections`, and it was stopped and its
data directory deleted afterwards. Differences from CI: Ubuntu apt 16.15 instead of the `postgres:16-alpine` image, trust
authentication, data on disk instead of tmpfs. The test URL and thread setting are CI's own.

Command (CI's own, `ci.yml` lines 962-1000; run from the repository root, on the tree whose HEAD is the SHA below, working tree clean):

```bash
WAYPOINT_POSTGRES_TEST_URL=postgres://paladin:paladin@localhost:5433/paladin_waypoint_test \
STORAGE_POSTGRES_TEST_URL=postgres://paladin:paladin@localhost:5433/paladin_waypoint_test \
  cargo test -p paladin-storage --features postgres --lib postgres -- --test-threads=1 --nocapture
```

- SHA: `89efc5de307736a8e84c2922be1ec104b79c6b43` (contains the 63-03 commit `5484bfc`; the build compiled `sqlx-core`, `sqlx-postgres`, `sqlx-sqlite` v0.9.1)
- Date: 2026-12-08, started 16:54:31Z, finished 16:55:16Z; exit status 0
- Runner binary line: `Running unittests src/lib.rs (target/debug/deps/paladin_storage-0a3a5f4cfc2bbf95)`

```text
running 182 tests
...
test result: ok. 182 passed; 0 failed; 0 ignored; 0 measured; 313 filtered out; finished in 18.92s
```

CI's two follow-up assertions, replayed on the captured log:

- `grep -c 'SKIP:' <log>` printed `0` (no suite took the SKIP path).
- Declared tests (`grep -hcE '^\s*#\[tokio::test\]' crates/paladin-storage/src/*/postgres.rs`, summed): `171`; passed: `182`; `182 >= 171`, so CI's selected-count assertion would pass.

Passed tests by module (from the `test <module>::postgres::` lines): `treasury` 47, `run` 47, `waypoint` 37 (36 in `waypoint::postgres` plus
`waypoint::redact::tests::redacts_password_from_postgres_style_url`, matched by the `postgres` substring filter), `run_schedule` 14,
`run_trace` 14, `webhook` 12, `assistant` 10.

What this does not show: the `postgres:16-alpine` image, and the CI job itself. The checkpoint asks the owner to confirm with the CI run
`Postgres Storage Contract Suites (live server)` for a SHA at or after `5484bfc` (or the `docker compose` command sequence below).

Compose sequence for the owner (verbatim from `ci.yml`):

```bash
docker compose -f docker/docker-compose.test.yml up -d postgres-test
timeout 180 sh -c 'until docker inspect paladin-postgres-test --format="{{.State.Health.Status}}" 2>/dev/null | grep -qx healthy; do sleep 3; done'
docker exec paladin-postgres-test pg_isready -U paladin -d paladin_waypoint_test
set -o pipefail
WAYPOINT_POSTGRES_TEST_URL=postgres://paladin:paladin@localhost:5433/paladin_waypoint_test \
STORAGE_POSTGRES_TEST_URL=postgres://paladin:paladin@localhost:5433/paladin_waypoint_test \
  cargo test -p paladin-storage --features postgres --lib postgres -- --test-threads=1 --nocapture 2>&1 | tee /tmp/pg.log
grep -c 'SKIP:' /tmp/pg.log   # must print 0
docker compose -f docker/docker-compose.test.yml down -v
```

## mysql:8.0 TLS matrix (D-12)

**Result: not run here.** The plan's item is a measurement against the `mysql:8.0` container image; there is no daemon to run it.

This container does have an apt MySQL (`mysqld  Ver 8.0.46-0ubuntu0.24.04.5`). It was deliberately not run: that is the apt
build `63-RESEARCH.md` section 6 already measured on 2026-12-07, which `MIGRATION.md` M-B-60 cites ("Measured on MySQL 8.0.46"),
and D-12 asks for the container image precisely because the apt build is not it. Re-running the apt build would add no new evidence.
M-B-60 is therefore neither confirmed nor contradicted for the container image.

Command sequence for the checkpoint (sqlx-cli 0.9.1 built as the devcontainers build it, with no `mysql-rsa`). `<throwaway>` is a
password you choose; do not record it.

```bash
SCRATCH=$(mktemp -d)
CARGO_TARGET_DIR="$SCRATCH/target" cargo install --locked --version 0.9.1 sqlx-cli \
  --no-default-features --features sqlite,mysql,rustls --root "$SCRATCH/sqlx-cli"

docker run -d --name paladin-p63-mysql -e MYSQL_ROOT_PASSWORD=<throwaway> -p 3307:3306 mysql:8.0
until docker exec paladin-p63-mysql mysqladmin ping -uroot -p<throwaway> --silent; do sleep 3; done
docker exec paladin-p63-mysql mysql -uroot -p<throwaway> -e 'SELECT VERSION()'
docker exec paladin-p63-mysql mysql -uroot -p<throwaway> -e \
  "CREATE DATABASE probe; CREATE USER 'sha2'@'%' IDENTIFIED WITH caching_sha2_password BY '<throwaway>'; GRANT ALL ON probe.* TO 'sha2'@'%';"
mkdir "$SCRATCH/empty-migrations"

for mode in required disabled preferred; do
  docker exec paladin-p63-mysql mysql -uroot -p<throwaway> -e 'FLUSH PRIVILEGES'   # cold cache before every attempt
  echo "== ssl-mode=$mode"
  "$SCRATCH/sqlx-cli/bin/sqlx" migrate info --source "$SCRATCH/empty-migrations" \
    --database-url "mysql://sha2:<throwaway>@127.0.0.1:3307/probe?ssl-mode=$mode"; echo "exit=$?"
done
docker rm -f paladin-p63-mysql; rm -rf "$SCRATCH"
```

Expected (per M-B-60): `required` exits 0, `disabled` fails with `RSA auth backend disabled`, `preferred` exits 0. Record `SELECT VERSION()`, each
exit status and the `disabled` error text. If `disabled` connects on a cold cache, M-B-60 is contradicted and the plan stops with a reported
gap. A pre-built sqlx-cli 0.9.1 (same flags) from plan 63-04 sits at
`/tmp/claude-0/s/254557093672/scratchpad/sqlx-cli/bin/sqlx` on the executor's machine only.

## Open items

Written at Task 1; Task 3 replaces this section with the outcome after the checkpoint.

| Item | State | Consequence if it stays open |
|------|-------|------------------------------|
| Docker builds of `Dockerfile`, `Dockerfile.chef`, `Dockerfile.server` | not run here | SEC-10's "the Docker images build" clause stays unmet; SEC-10 is not marked complete |
| Postgres suites on `postgres:16-alpine` | measured on a local apt server only | D-08 is evidenced on a live server but not on the CI image; the owner or the CI job confirms |
| mysql:8.0 TLS matrix | not run here | D-12 unmet; `MIGRATION.md` M-B-60 stays limited to the MySQL 8.0.46 apt measurement |
