# Phase 70 runbook: walk the bare-host coverage path (CIREL-12)

**Status of this file:** a procedure, not evidence. Nothing here has been run on a bare host. Nothing is
claimed for CIREL-12 until plan 70-11 records a walk made with this file (D-17, D-18). The "Expected from
reading the files" notes are predictions made from the sources, not observations.

## Purpose

`docs/src/contributing/testing-guide.md`, section "Test Coverage", tells a contributor on a bare host to
run `make services-up` and then `make coverage`. Nobody has recorded doing that. A person with a Docker
host does it once, exactly as written, and sends back what happened. No agent performs this walk: the
build sessions have no Docker daemon.

## What the walk settles

| Question | Step |
|----------|------|
| Does `make services-up` come up on a bare host, including the `paladin-app` image build? | 2 |
| Does `make coverage` then run against those services? | 3 |
| Does the password-protected Redis on port 6379 get in the way? | 4 |
| If step 3 fails, does the test stack give a working path, and what figure does it measure? | 5 |

A result that differs from a prediction is a result to record, not a mistake to correct. Do not edit
scripts, compose files or environment files to make a step pass. Run it, record it, go on.

## Host requirements

- A bare host (Linux or macOS), **not** the project devcontainer and not any other container.
- Docker with the Compose plugin (`docker compose version` works) and network access to pull images.
- The toolchain pinned in `rust-toolchain.toml` (1.97.1; `rustup` installs it on first use), plus what a
  workspace build needs: a C/C++ compiler, `pkg-config`, the OpenSSL development headers and `curl`.
- `llvm-tools-preview`: `rustup component add llvm-tools-preview`
- `cargo-llvm-cov` 0.8.7: `cargo install cargo-llvm-cov --version 0.8.7 --locked`
- `redis-cli` and `python3`.
- Ports 6379, 9000, 9001, 8080, 6380 and 9010 free.
- Ample free disk: the coverage run builds the whole workspace a second time, instrumented.

## Rules for what you paste back

- Paste output **verbatim**. Do not reword or summarise it.
- Replace any password by `<redis password>`, and any other key, token or secret by `<redacted>`.
- Record environment variable **names** only, never their values. Do not paste any `.env` file.

## Steps

Run every step in one `bash` shell, from the root of a checkout of this repository at the commit you
want measured. Set these first; the logs go outside the repository:

```bash
export W="$HOME/paladin-bare-host-walk"
mkdir -p "$W"
```

### 1. Describe the host

```bash
git rev-parse HEAD
git status --short
uname -srm
docker --version
docker compose version
cargo llvm-cov --version
date -u +%Y-%m-%dT%H:%M:%SZ
df -h .
env | grep '^TEST_' | cut -d= -f1
env | grep -E '^(REDIS|RUSTFS|MINIO)_' | cut -d= -f1
test -f .env && echo ".env present" || echo ".env absent"
```

**Record:** all of the output above.

**Expected from reading the files (prediction):** neither `env` line prints anything. If one does, record
the names, and run the rest of the walk in a shell where they are unset (`unset NAME` for each), so the
walk is the one the guide describes.

### 2. Start the services as the guide says

```bash
make services-up 2>&1 | tee "$W/step2.log"; echo "exit=${PIPESTATUS[0]}"
docker compose -f docker/docker-compose.yml ps
```

**Record:** the exit status, the `ps` table, and whether the `paladin-app` image built (if it did not,
the last 40 lines of `$W/step2.log`).

**Expected from reading the files (prediction):** exit 0, with `paladin-redis` publishing 6379,
`paladin-rustfs` publishing 9000 and 9001, and `paladin-app` built from the root `Dockerfile` and
publishing 8080. The image build takes a long time.

If `make services-up` failed, record that first. Then, so that steps 3 and 4 can still be walked, start
only the two services coverage needs with
`docker compose -f docker/docker-compose.yml up -d redis rustfs`, and record that you did.

### 3. Measure coverage as the guide says

```bash
make coverage 2>&1 | tee "$W/step3.log"; echo "exit=${PIPESTATUS[0]}"
```

**Record:** the full output and the exit status. If it fails early the output is a few lines; paste all of
it. If it gets as far as building and testing, keep `$W/step3.log`, and paste its first 10 lines (they
include the `coverage: redis=... minio=... floor=...` line) and its last 60 lines.

**Expected from reading the files (prediction):** it fails within seconds with
`ERROR: Redis unreachable`, because `scripts/coverage.sh` probes `redis:6379` and `localhost:6380` and
never port 6379 on `localhost`. (It would not find the object store either: it probes `rustfs:9000` and
`localhost:9010`, not `localhost:9000`, but it stops at Redis first.)

**If step 3 succeeded instead:** run the figure snippet from step 5 now, record the `Lines:` line, skip
the rest of step 5 and go to step 6.

### 4. Probe the development Redis

```bash
redis-cli -h localhost -p 6379 ping 2>&1; echo "exit=$?"
```

**Record:** the output and the exit status.

**Expected from reading the files (prediction):** `NOAUTH Authentication required.`, because
`docker/docker-compose.yml` starts Redis with `--requirepass`. Read the text, not only the exit status:
`redis-cli` can print that error and still exit 0.

### 5. Only if step 3 failed: the test stack

```bash
docker compose -f docker/docker-compose.test.yml up -d redis-test rustfs-test 2>&1 | tee "$W/step5-up.log"; echo "exit=${PIPESTATUS[0]}"
make coverage 2>&1 | tee "$W/step5.log"; echo "exit=${PIPESTATUS[0]}"
```

Then read the figure with the guide's own snippet (it reads the `lcov.info` the run wrote):

```bash
python3 - <<'PY'
lf = lh = 0
for line in open("lcov.info"):
    if   line.startswith("LF:"): lf += int(line[3:])
    elif line.startswith("LH:"): lh += int(line[3:])
print(f"Lines: {lh}/{lf} = {100*lh/lf:.2f}%  (truncated: {int(100*lh/lf)})")
PY
```

**Record:** both exit statuses, the `coverage: redis=...` line, the `Lines:` line, and the last 60 lines of
`$W/step5.log`. If any test failed, paste each failing test's name and its output. Run the snippet only if
this run wrote `lcov.info`; say so if it did not.

**Expected from reading the files (prediction):** it succeeds. `rustfs-test` publishes 9010 and
`redis-test` publishes 6380 without a password, which are the two host endpoints `coverage.sh` probes,
and the `coverage:` line names `localhost:6380` and `localhost:9010`. Compose may warn about orphan
containers, because both files share a project name.

### 6. Tear both stacks down

```bash
docker compose -f docker/docker-compose.test.yml down 2>&1; echo "exit=$?"
make services-down 2>&1; echo "exit=$?"
docker ps --filter name=paladin
git status --short
```

Do not add `-v`: it would delete the development volumes. `lcov.info` is written to the repository root and
is not ignored by git; delete it or leave it untracked, but do not commit it.

**Record:** both exit statuses and what `docker ps` and `git status` print.

## Result block

Copy this block, fill it in and send it back to the session when it stops at the plan 70-11 checkpoint.
The session copies it into `70-CI-EVIDENCE.md`, section `Bare-host coverage walk (CIREL-12)`.

```text
Bare-host coverage walk (CIREL-12)
host (uname -srm):
docker / compose versions:
cargo llvm-cov version:
commit (git rev-parse HEAD):
date (UTC):
TEST_ / REDIS_ / RUSTFS_ / MINIO_ names set (names only):
.env present or absent:

step 2 command: make services-up
step 2 exit status:
step 2 paladin-app image built (yes / no, with the error):

step 3 command: make coverage
step 3 exit status:
step 3 output:

step 4 command: redis-cli -h localhost -p 6379 ping
step 4 output and exit status:

step 5 run (yes / no):
step 5 commands: docker compose -f docker/docker-compose.test.yml up -d redis-test rustfs-test; make coverage
step 5 exit statuses:
step 5 coverage line (coverage: redis=... minio=...):

coverage figure (Lines: line):

step 6 exit statuses:

traps hit (anything that did not work as the guide says):
deviations from this runbook (anything you did differently, and why):
```
