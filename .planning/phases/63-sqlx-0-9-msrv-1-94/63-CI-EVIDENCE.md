# Phase 63 sqlx 0.9 and MSRV 1.94 — CI Evidence Record (SEC-10 Docker clause, D-08, D-12)

**Phase:** 63-sqlx-0-9-msrv-1-94
**Plan:** 63-06
**Branch:** `claude/inspiring-rubin-pf3kvg`
**Written:** 2026-12-08 (Task 1: executor run; Task 3: owner results added after the checkpoint)
**HEAD (`EV_HEAD`, executor run):** `89efc5de307736a8e84c2922be1ec104b79c6b43`
**HEAD (`OWNER_HEAD`, owner run):** `c0551e8eed875653f065a0f56de666fdea80a0af` (contains `5484bfc` and `89efc5d`; the only change since `EV_HEAD` is the whitespace strip of `63-RESEARCH.md`, so the build inputs are identical)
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
| Docker builds: `Dockerfile`, `Dockerfile.chef`, `Dockerfile.server` | owner, local (Docker 29.9.2), `docker build -f <file>` | `c0551e8eed875653f065a0f56de666fdea80a0af` | 0, 0, 0 | 2026-12-08 | PASS: `Dockerfile` 956 s, `Dockerfile.chef` 1279 s, `Dockerfile.server` 978 s, each on `FROM rust:1.97.1-slim-bookworm`. |
| Postgres contract suites (D-08) | owner, local, `postgres:16-alpine` from the compose `postgres-test` service, CI's own command | `c0551e8eed875653f065a0f56de666fdea80a0af` | 0 | 2026-12-08 | PASS: 182 passed; 0 failed; 0 `SKIP:` lines. The executor's earlier apt-server run (`89efc5d`, also 182 passed, 0 `SKIP:`) is confirmed by this run on the CI image and superseded as the D-08 evidence. |
| mysql:8.0 TLS matrix (D-12) | owner, local, `mysql:8.0` container (`SELECT VERSION()` = 8.0.45), sqlx-cli 0.9.1 built `--no-default-features --features sqlite,mysql,rustls`, `FLUSH PRIVILEGES` before each mode | `c0551e8eed875653f065a0f56de666fdea80a0af` | required 0, disabled 1, preferred 0 | 2026-12-08 | PASS: matches `MIGRATION.md` M-B-60 (`disabled` fails with `RSA auth backend disabled`). |

2026-12-08: the owner replied that all three items were measured and PASS on `c0551e8eed875653f065a0f56de666fdea80a0af`, which the plan
counts as "approved". The rows above record the owner's reported output; the executor did not re-run them (no Docker daemon here). There is no
CI run URL for these rows. Every item is measured.

CI state for `EV_HEAD` when this was written: the `ci.yml` run `48111541340` for `89efc5de307736a8e84c2922be1ec104b79c6b43`
was `queued`, with the jobs `Postgres Storage Contract Suites (live server)` (check-run `147638015186`) and `Docker Build`
not yet started; no conclusion exists for either. Read via `gh api repos/DF3NDR/paladin-dev-env/commits/89efc5de307736a8e84c2922be1ec104b79c6b43/check-runs`.
No earlier phase-63 SHA has a completed Docker or Postgres job either: the runs for `1c271e6` and `a0f9339` ended `cancelled`
(superseded by later pushes). The CI `Docker Build` job builds `Dockerfile` only, and only after `lint` and `test` pass;
`Dockerfile.chef` and `Dockerfile.server` need a local build either way.

## Docker builds (SEC-10, D-10)

**Result: PASS (owner, local).** Three builds, three exit 0, on `c0551e8eed875653f065a0f56de666fdea80a0af`, 2026-12-08, Docker 29.9.2.
The executor's environment has no daemon (`docker info` error above), so these are the owner's outputs, not the executor's.

Owner's result lines (the loop below, printed per file):

```text
RESULT Dockerfile exit=0 wall=956s sha=c0551e8eed875653f065a0f56de666fdea80a0af date=2026-12-08
RESULT Dockerfile.chef exit=0 wall=1279s sha=c0551e8eed875653f065a0f56de666fdea80a0af date=2026-12-08
RESULT Dockerfile.server exit=0 wall=978s sha=c0551e8eed875653f065a0f56de666fdea80a0af date=2026-12-08
```

Base image, checked at `c0551e8` (`grep -n 'FROM ' Dockerfile Dockerfile.chef Dockerfile.server`, builder stage lines):

```text
Dockerfile:10:FROM rust:1.97.1-slim-bookworm AS builder
Dockerfile.chef:10:FROM rust:1.97.1-slim-bookworm AS chef
Dockerfile.server:19:FROM rust:1.97.1-slim-bookworm AS builder
```

Procedure the owner was given (each file prints its own exit status and wall time):

```bash
for spec in "Dockerfile paladin-p63:dockerfile" "Dockerfile.chef paladin-p63:chef" "Dockerfile.server paladin-p63:server"; do
  set -- $spec
  start=$(date +%s)
  docker build -f "$1" -t "$2" . ; rc=$?
  echo "RESULT $1 exit=$rc wall=$(( $(date +%s) - start ))s sha=$(git rev-parse HEAD) date=$(date -u +%F)"
done
docker rmi paladin-p63:dockerfile paladin-p63:chef paladin-p63:server
```

Owner's deviations (none affects the result): the `docker rmi` removed only `paladin-p63:dockerfile` in the scripted call; the other two images
were removed separately afterwards. No `paladin-p63` image or container remains on the owner's host.

The CI `Docker Build` job (two-platform build of `Dockerfile` only, measured at 2946 s on 2026-08-03) is not used here; the run above covers
all three files, and the CI job remains the gate on the pull request.

## Postgres contract suites (D-08)

**Result: PASS on the CI image (owner, local), confirming the executor's earlier apt-server run.**

### Owner run on the compose container (the D-08 evidence)

- SHA: `c0551e8eed875653f065a0f56de666fdea80a0af` (contains the 63-03 commit `5484bfc`; `Cargo.lock` at sqlx 0.9.1), date 2026-12-08, Docker 29.9.2.
- Server: image `postgres:16-alpine`, the `postgres-test` service of `docker/docker-compose.test.yml` (port 5433), CI's own command and `--test-threads=1`.
- Exit status 0. Result line:

```text
test result: ok. 182 passed; 0 failed; 0 ignored; 0 measured; 313 filtered out; finished in 76.57s
```

- `SKIP:` lines in the captured log: 0.
- Owner's deviation (none affects the result): the first run exited 101 before compiling (`Permission denied (os error 13)` creating `target/debug`)
  because the host repository's `target/` is an empty root-owned directory. The passing run set `CARGO_TARGET_DIR` to a scratch folder; the test
  command was otherwise unchanged. The log went to the owner's session scratchpad instead of `/tmp/pg.log`. Afterwards the compose stack was down
  and its volume removed.

The count is the same 182 as the executor's run below, which is the expected cross-check: same tree content, different server build and storage.

### Executor run on a local apt server (earlier; superseded as D-08 evidence, kept as the cross-check)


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

What this run did not show was the `postgres:16-alpine` image; the owner run above does. The CI job itself (`Postgres Storage Contract Suites
(live server)`) has no completed run for a phase-63 SHA in this record.

Compose sequence the owner was given (verbatim from `ci.yml`):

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

**Result: PASS (owner, local). M-B-60 is confirmed on the `mysql:8.0` container image; it is not contradicted.**

- SHA: `c0551e8eed875653f065a0f56de666fdea80a0af`, date 2026-12-08.
- Server: `mysql:8.0` container, `SELECT VERSION()` = `8.0.45`. This differs from the apt build that `63-RESEARCH.md` section 6 measured and `MIGRATION.md`
  M-B-60 cites (8.0.46, Ubuntu 24.04 apt); the behaviour is the same, so the version gap does not change the conclusion.
- Client: sqlx-cli 0.9.1 built `--no-default-features --features sqlite,mysql,rustls` (no `mysql-rsa`).
- Account: `sha2`, plugin confirmed `caching_sha2_password` by the owner. `FLUSH PRIVILEGES` exited 0 before each mode, so every attempt ran on a cold cache.
- Passwords: never printed or logged by the owner; recorded here as `<redacted>` only.

| Order | `ssl-mode` | Exit | Output |
|-------|------------|------|--------|
| 1 | `required` | 0 | none |
| 2 | `disabled` | 1 | `error: error with configuration: RSA auth backend disabled; enable feature mysql-rsa (or rsa if using sqlx-mysql directly) or use TLS.` |
| 3 | `preferred` | 0 | none; TLS negotiated with the image's auto-generated self-signed certificate |

Owner's deviations (none affects the result): the MySQL readiness wait used a TCP ping inside the container with a 240 s cap instead of the unbounded
socket ping; the step also printed the user-setup and flush exit codes and the user's auth plugin; the scratch directory and logs went to the owner's
session scratchpad. Cleanup: the container is gone, the scratch sqlx-cli and target are deleted.

Procedure the owner was given (sqlx-cli built as the devcontainers build it; `<throwaway>` was a password the owner chose and did not record):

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

Expected (per M-B-60) and observed agree: `required` exits 0, `disabled` fails with `RSA auth backend disabled`, `preferred` exits 0.

## Open items

None blocking. Every Status row is measured and passing, so SEC-10's Docker clause, D-08 and D-12 are evidenced beside a SHA. Two residual notes:

| Note | State | Consequence |
|------|-------|-------------|
| The owner's outputs are reported, not executor-observed | The executor has no Docker daemon; the three rows rest on the owner's pasted result lines | Evidence strength is "owner-reported local run beside `c0551e8`", not a CI run URL. The CI `Docker Build` and `Postgres Storage Contract Suites (live server)` jobs remain the gates on the pull request. |
| `MIGRATION.md` M-B-60 says "Measured on MySQL 8.0.46" | The `mysql:8.0` container measured 8.0.45 with the same behaviour | Not edited here (the plan forbids it and M-B-60 is confirmed, not contradicted). Possible follow-up: add "and on the `mysql:8.0` container image (8.0.45)" to the M-B-60 measurement sentence. |
