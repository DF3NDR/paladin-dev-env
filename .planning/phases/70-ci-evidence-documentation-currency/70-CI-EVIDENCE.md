# Phase 70 CI Evidence and Documentation Currency — Evidence Record

**Phase:** 70-ci-evidence-documentation-currency
**Branch:** `claude/inspiring-rubin-pf3kvg`
**Written:** 2026-12-24 (plan 70-03 onward)

This record follows the `58-CI-EVIDENCE.md` house form (D-18). Every figure and quotation in it comes from
a command run by the plan that records it, or is labelled as coming from somewhere else. A section with no
result yet says which plan fills it.

---

## Provenance

- **HEAD at the start of plan 70-03:** `39046b02a41b29139fd1649dbeb22d66dc59eaea` (`git rev-parse HEAD`).
- **Toolchain:** `rustc 1.97.1 (8bab26f4f 2026-07-14)` (`rustc --version`).
- **Host:** `Linux 6.18.44-fc-v5705 x86_64` (`uname -srm`), a cloud session container with no Docker
  daemon.

## OpenAI 429 response headers (DOCS-15)

### The fetch

- **Requested URL:** `https://platform.openai.com/docs/guides/rate-limits`
- **Final URL:** `https://developers.openai.com/api/docs/guides/rate-limits`
- **HTTP status:** `200`
- **Fetched (UTC):** 2026-12-24T19:34:55Z
- **Command:** `curl -sSL -o <scratch>/page.html -w '%{http_code} %{url_effective}\n' <requested URL>` — an
  unauthenticated GET with no API key, cookie or project detail; no paid call was made (D-16).
- **Text extraction:** `python3 -I` with the standard library's `html.parser` over the UTF-8 body
  (520,653 bytes), script and style content dropped, HTML entities decoded. Punctuation is kept as the page
  has it (including its curly apostrophes) and nothing is reworded; runs of whitespace are the only thing
  collapsed. The page body stays in the session scratch directory and is not committed.

### Verbatim: the table under "Rate limits in headers"

Lead-in sentence: "Responses can include the following header fields:"

| Field | Sample Value | Description |
|-------|--------------|-------------|
| x-should-retry | false | If the value is false, stop retrying even if the response includes a delay. |
| retry-after-ms | 56000 | How long to wait before retrying, in milliseconds. |
| Retry-After | 56 | When to retry, expressed as a delay in seconds or an HTTP date. |
| x-ratelimit-limit-requests | 60 | The maximum number of requests that are permitted before exhausting the rate limit. |
| x-ratelimit-limit-tokens | 150000 | The maximum number of tokens that are permitted before exhausting the rate limit. |
| x-ratelimit-remaining-requests | 59 | The remaining number of requests that are permitted before exhausting the rate limit. |
| x-ratelimit-remaining-tokens | 149984 | The remaining number of tokens that are permitted before exhausting the rate limit. |
| x-ratelimit-reset-requests | 1s | The time until the rate limit (based on requests) resets to its initial state. |
| x-ratelimit-reset-tokens | 6m0s | The time until the rate limit (based on tokens) resets to its initial state. |

The same table also lists `x-ratelimit-limit-project-tokens`, `x-ratelimit-remaining-project-tokens` and
`x-ratelimit-reset-project-tokens`; see *Findings carried forward*.

### Verbatim: when `Retry-After` may be present

> Project-token headers may be present when a project-scoped token limit applies. Retry-After may be present on 429 responses caused by a temporary rate limit and 503 responses caused by temporary model overload. It does not mean that quota, billing, or other errors that require user action can be resolved by retrying.

### Verbatim: which delay to prefer

From the list introduced by "Apply these rules in order for each HTTP 429.":

> Stop on x-should-retry: false, even with a delay. Return the error and request ID. A value of true doesn’t override cancellation, replay safety, or your limits.

> For a temporary failure, prefer a valid retry-after-ms in milliseconds, then Retry-After in seconds or as an HTTP date. If neither is valid, use bounded exponential backoff with jitter. A missing delay alone doesn’t rule out a retry. Don’t use x-ratelimit-reset-* to schedule a retry. These headers describe when limits reset.

### What Paladin does instead

Paladin does not follow the three pieces of advice quoted above. Line numbers are as of the plan 70-03
commit that added this section.

1. **It reads `Retry-After` first.**
   `crates/paladin-llm/src/rate_limit_headers.rs:505-507` (`hints_from_headers`).
2. **It reads `retry-after-ms` second**, only when `Retry-After` is absent or unusable.
   `crates/paladin-llm/src/rate_limit_headers.rs:508-512`.
3. **It never reads `x-should-retry`.** No non-comment line in `crates/` or `src/` names the header.

A third difference, found while quoting: with no explicit delay, the parser's hints fall back to an
`x-ratelimit-reset-*` value (the largest reset of an exhausted dimension, or the smallest reset when no
dimension reports a remaining count), which the guide says not to use for scheduling a retry.
`crates/paladin-ports/src/output/rate_limit_hints.rs:248-269` (`effective_retry_after`).

No parser line changed in this phase (D-24). The differences are recorded in
`.planning/todos/pending/2026-12-24-openai-retry-header-precedence-and-should-retry.md`.

### What this replaces

The 2026-10-09 operator attestation for the OpenAI header names, recorded in
`.planning/milestones/v0.11.0-phases/43-rate-pacing/43-PROVIDER-HEADER-EVIDENCE.md`. Two statements the rustdoc rested on are not borne out by the
page as fetched: that `retry-after-ms` is not an OpenAI-documented header, and the wording "minimum number
of seconds to wait before retrying a temporary rate-limit error, when present", which is not on the page.
The `error-codes` page was not fetched, so evidence resting on it keeps its 2026-10-09 date.

## Codecov upload (CIREL-11)

Recorded by plan 70-10 on 2026-12-26 (UTC). One push run uploaded `lcov.info`, alone and with a token, from
the `Coverage` job.

### The change and the secret

- **Secret (D-05):** the maintainer answered "Secret added", meaning that `CODECOV_TOKEN` exists as an Actions
  repository secret, on 2026-12-24 (UTC), before the workflow change was committed.
- **Commit:** `189830c1f79e66889cb1f3963c666b0861ad0d40` (`ci(70-10): authenticate the Codecov upload, send only
  lcov.info and fail on error`).

### The run

| Field | Value |
|-------|-------|
| Run id | `51990232074` (`ci.yml`, attempt 1) |
| Event | `push`, branch `claude/inspiring-rubin-pf3kvg` |
| Commit SHA | `189830c1f79e66889cb1f3963c666b0861ad0d40` |
| Job id (`Coverage`) | `160746723226` |
| Job times (UTC) | 2026-12-26T18:35:13Z to 18:45:06Z |
| Job conclusion | `success` |
| Step 8 `Measure coverage` | `success` (18:36:41Z to 18:45:00Z) |
| Step 9 `Coverage summary` | `success` |
| Step 11 `Upload coverage to Codecov` | `success` (18:45:01Z to 18:45:04Z), not skipped |
| `Workflow Lint` job (`160746722892`) | `success` |

- **Run status when read (2026-12-26T18:46:44Z):** `in_progress`. Integration Tests, Docker Integration Tests,
  Docker Build, Semver Checks, Publish Dry Run and Benchmark Compile Check had not finished, so this section
  claims nothing about the run as a whole.
- **Source:** `gh api` (REST) for the run, its jobs and steps, and `.../actions/jobs/160746723226/logs` for the
  log text below.
- **Coverage figure:** `Coverage summary` printed `Lines:     188599/201775 = 93.47%`, above the 82% floor
  (ADR-0006).

### Before and after

**Before** (Phase 47, run 40368801098, job 121733645613, as recorded in `47-CI-EVIDENCE.md` on 2026-10-26): the
step concluded `success` although the CLI logged
`Upload queued for processing failed: {"message":"Token required - not valid tokenless upload"}`, the action ran
with `CC_FAIL_ON_ERROR: false` and `Token length: 0`, and `.claude/gsd-core/references/edge-probe-fixtures/*/expected-coverage.json`,
two `.planning/intel/classifications/*.json` files and `coverage-summary.txt` were listed as coverage files next
to `lcov.info`.

**After** (job 160746723226, verbatim, the timestamps are the runner's; action 5.5.5, CLI v11.4.0):

```
2026-12-26T18:45:01.8884305Z   CC_FAIL_ON_ERROR: true
2026-12-26T18:45:01.8882902Z   CC_DISABLE_SEARCH: true
2026-12-26T18:45:01.8884546Z   CC_FILES: lcov.info
2026-12-26T18:45:01.8888700Z   CC_PLUGINS: noop
2026-12-26T18:45:01.8441660Z ==> Token set from input
2026-12-26T18:45:02.5759370Z  -> Token length: 36
2026-12-26T18:45:02.5770870Z       ./codecov  upload-coverage -t <redacted> --fail-on-error --git-service github --disable-search --file lcov.info --flag combined --gcov-executable gcov --plugin noop
2026-12-26T18:45:03.2060242Z info - 2026-12-26 18:45:03,205 -- Found 1 coverage files to report
2026-12-26T18:45:03.2065061Z info - 2026-12-26 18:45:03,206 -- > /home/runner/work/paladin-dev-env/paladin-dev-env/lcov.info
2026-12-26T18:45:03.8403805Z info - 2026-12-26 18:45:03,839 -- Your upload is now queued for processing. When finished, results will be available at: https://app.codecov.io/github/df3ndr/paladin-dev-env/commit/189830c1f79e66889cb1f3963c666b0861ad0d40
2026-12-26T18:45:03.8405820Z info - 2026-12-26 18:45:03,840 -- Sending upload (2069326 bytes) to storage
2026-12-26T18:45:04.0934399Z info - 2026-12-26 18:45:04,093 -- Upload queued for processing complete
```

The job log holds no `Token required` and no `Upload queued for processing failed`. The CLI found one coverage
file, `lcov.info`; it listed neither `coverage-summary.txt` nor any JSON file.

### What this run did not show

- **The fork skip was not exercised on a real fork.** No fork pull request exists; the `if:` condition was only
  read. The Dependabot clause was likewise only read.
- **A failing upload has not been observed.** `fail_ci_if_error: true` is set and reached the CLI as
  `--fail-on-error`; no run has yet had a rejected or failed upload.
- **Codecov's own processing is not in the log.** The log ends at "queued for processing"; whether codecov.io
  shows a report for the commit needs the maintainer's login.
- **No parallel pull-request run.** The branch had no open pull request, so only the push run uploaded and the
  concurrency case (FA-70-10-b) stays open for human confirmation.

## Bare-host coverage walk (CIREL-12)

Recorded by plan 70-11 on 2026-12-26 (UTC). **Result: the path was walked, and no bare-host coverage figure was
obtained.** `make coverage` fails after `make services-up`. With the test stack up it finds both services and
runs, and the walk ended there on two failing SQLite tests.

### Who walked it, and what this record is built from

- **Walked by** the maintainer on their own Linux host, on 2026-12-26 (UTC), with the text of
  `70-BARE-HOST-RUNBOOK.md`. No agent ran any step of the walk (D-17).
- **Source:** the terminal output the maintainer pasted into the session step by step. The maintainer did not
  send a filled result block; the block below was filled by the plan 70-11 executor from that output. "not
  supplied" means the walk may have produced it and it was not pasted; "not run" means the step was not done.
- **Commands suggested during the session** (not in the runbook): the probe through the Redis image, the
  teardown forms, the two extra checks and an ownership change on `target/`.
- **Redaction:** the shell prompt's user name is written `maintainer` and the home directory prefix `<home>`.
  Unrelated containers on the host are counted, not named. No password appeared in the output.

### Host and commit

| Fact | Value |
|------|-------|
| `uname -srm` | `Linux 6.8.0-138-generic x86_64` (a real host, not a container) |
| Docker | `29.10.2, build 57d3ebd`; Compose `v5.8.1` |
| `cargo llvm-cov --version` | `cargo-llvm-cov 0.7.1` (the runbook and CI pin 0.8.7) |
| Date (step 1) | 2026-12-26T18:43:08Z |
| `df -h .` | 875G total, 793G used, 38G available, 96% |
| `TEST_` / `REDIS_` / `RUSTFS_` / `MINIO_` names set | none (neither `env` line printed a name) |
| `.env` | present |
| `git status --short` before step 2 | `?? coverage-run.log` (where it came from is not on record) |
| Commit walked | `c362102006fe4bf8830f06827ddf46c590cc4ab6` (2026-12-23) |

**The walked commit predates the runbook.** `git merge-base --is-ancestor c3621020 HEAD` exits 0, but the
commit holds no `70-BARE-HOST-RUNBOOK.md`: the maintainer read the runbook from the pushed branch and ran it
on an older checkout. The plan asks for the branch's current head, and counts an earlier walk only if its
commit contains the runbook. Checked by the executor at HEAD `326c1ea376fd0be156cd39a41ac1b47f8a9fa8f4`:

- `git diff c3621020 HEAD --stat -- scripts/coverage.sh docker/ .env.example Cargo.toml Cargo.lock
  rust-toolchain.toml Dockerfile .gitignore lcov.info crates/paladin-storage` prints nothing.
- The `Makefile` differs, but not in the `coverage`, `services-up` or `services-down` targets: the changed
  lines are help texts of other targets, three new guard targets and the `check-gates` list. The
  `make: *** [Makefile:407: coverage]` line in the output matches line 407 of the walked `Makefile`.
- Other sources and tests do differ (CLI and tests of Phase 70). A figure measured at HEAD could differ, and a
  run at HEAD could meet failures this walk did not.

So the commands, scripts, compose files and failing test crate that were walked are those of HEAD. The walk is
accepted for CIREL-12 on that ground, as a recorded deviation from the runbook.

### Result block

```text
Bare-host coverage walk (CIREL-12)
host (uname -srm): Linux 6.8.0-138-generic x86_64
docker / compose versions: Docker 29.10.2, build 57d3ebd / Compose v5.8.1
cargo llvm-cov version: cargo-llvm-cov 0.7.1
commit (git rev-parse HEAD): c362102006fe4bf8830f06827ddf46c590cc4ab6
date (UTC): 2026-12-26T18:43:08Z
TEST_ / REDIS_ / RUSTFS_ / MINIO_ names set (names only): none
.env present or absent: present

step 2 command: make services-up
step 2 exit status: 0
step 2 paladin-app image built (yes / no, with the error): not supplied (that part of the output was elided)

step 3 command: make coverage
step 3 exit status: 2
step 3 output: "ERROR: Redis unreachable" (verbatim below)

step 4 command: redis-cli -h localhost -p 6379 ping
step 4 output and exit status: redis-cli not installed, exit 127; through redis:7-alpine, NOAUTH, exit 0

step 5 run (yes / no): yes, twice
step 5 commands: docker compose -f docker/docker-compose.test.yml up -d redis-test rustfs-test; make coverage
step 5 exit statuses: up 0; make coverage 2 (first attempt), 2 (second attempt)
step 5 coverage line (coverage: redis=... minio=...): coverage: redis=localhost:6380 minio=localhost:9010 floor=82%

coverage figure (Lines: line): none; the tests failed, so the run wrote no report. Snippet not run.

step 6 exit statuses: 0 (test stack down), 0 (make services-down)

traps hit (anything that did not work as the guide says): see "Traps hit" below
deviations from this runbook (anything you did differently, and why): see "Deviations from the runbook" below
```

### Steps

| Step | Command | Exit | Outcome |
|------|---------|------|---------|
| 1 | `git rev-parse HEAD` and the other host commands | none asked | Table above |
| 2 | `make services-up` | 0 | `paladin-redis` healthy on 6379, `paladin-rustfs` healthy on 9000-9001, `paladin-app` on 8080 with `health: starting`; no later health state supplied. Compose warned that `LLM_API_KEY` is not set |
| 3 | `make coverage` | 2 | **Failed:** Redis unreachable |
| 4 | `redis-cli -h localhost -p 6379 ping` | 127 | **Failed:** `redis-cli` is not installed on the host |
| 4 | `docker run --rm --network host redis:7-alpine redis-cli -h localhost -p 6379 ping` | 0 | `NOAUTH Authentication required.` |
| 5 | `docker compose -f docker/docker-compose.test.yml up -d redis-test rustfs-test` | 0 | Both containers started; Compose warned about the three orphan containers of the development stack |
| 5 | `make coverage`, first attempt | 2 | **Failed:** `target/llvm-cov-target` could not be created (permission denied) |
| 5 | ownership of `target/` changed by the maintainer | not supplied | "fixed ownership"; the command and the earlier owner are not on record |
| 5 | `make coverage`, second attempt | 2 | **Failed:** two tests of `sqlite_writer_contract`, `database is locked` |
| 5 | figure snippet | not run | No report was written |
| extra | `cargo test -p paladin-storage --test sqlite_writer_contract` | 0 | Ran **0 tests**, so it shows nothing about the failures |
| extra | `test -f lcov.info` | not supplied | Printed `lcov.info written`; not evidence, the file is tracked in git |
| 6 | `docker compose -f docker/docker-compose.test.yml down` | 0 | Output cut to its last three lines |
| 6 | `make services-down` | 0 | Services stopped |
| 6 | `docker ps; git status --short` | not supplied | No Paladin container running; seven unrelated containers. Only `?? coverage-run.log` |

### Failed steps, verbatim

Step 3:

```text
Measuring coverage...
ERROR: Redis unreachable at <unset>:?,
       redis:6379, or localhost:6380. Start services with 'make services-up'.
make: *** [Makefile:407: coverage] Error 1
exit=2
```

Step 4, the runbook's command and then the same probe through the image:

```text
Command 'redis-cli' not found, but can be installed with:
sudo apt install redis-tools
exit=127
```

```text
NOAUTH Authentication required.

exit=0
```

Step 5, first attempt:

```text
Measuring coverage...
coverage: redis=localhost:6380 minio=localhost:9010 floor=82%
info: cargo-llvm-cov currently setting cfg(coverage); you can opt-out it by passing --no-cfg-coverage
warning: process didn't exit successfully: `<home>/.rustup/toolchains/1.97.1-x86_64-unknown-linux-gnu/bin/cargo clean --package paladin-ai --package paladin-battalion --package paladin-ai-core --package paladin-ports --package paladin-llm --package paladin-storage --package paladin-content --package paladin-eval --package paladin-herald --package paladin-memory --package paladin-notifications --package paladin-web --package paladin-doc-examples --color never --manifest-path <home>/Development/ai/paladin/Cargo.toml --target-dir <home>/Development/ai/paladin/target/llvm-cov-target` (exit status: 101)
--- stderr
    Updating crates.io index
error: Permission denied (os error 13) at path "<home>/Development/ai/paladin/target/llvm-cov-targetAYdgyo"

error: failed to create directory `<home>/Development/ai/paladin/target/llvm-cov-target`: Permission denied (os error 13)
make: *** [Makefile:407: coverage] Error 101
exit=2
```

Step 5, second attempt (the maintainer elided the start):

```text
...
failures:

---- wal_file_autocommit_writers_all_commit stdout ----

thread 'wal_file_autocommit_writers_all_commit' (2793526) panicked at crates/paladin-storage/tests/sqlite_writer_contract.rs:73:5:
11 of 3200 writes failed; first error: error returned from database: (code: 5) database is locked (contains "database is locked": true)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- wal_file_begin_immediate_writers_all_commit stdout ----

thread 'wal_file_begin_immediate_writers_all_commit' (2795139) panicked at crates/paladin-storage/tests/sqlite_writer_contract.rs:73:5:
3 of 3200 writes failed; first error: error returned from database: (code: 5) database is locked (contains "database is locked": true)


failures:
    wal_file_autocommit_writers_all_commit
    wal_file_begin_immediate_writers_all_commit

test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 62.76s

error: test failed, to rerun pass `-p paladin-storage --test sqlite_writer_contract`
error: process didn't exit successfully: `<home>/.rustup/toolchains/1.97.1-x86_64-unknown-linux-gnu/bin/cargo test --tests --manifest-path <home>/Development/ai/paladin/Cargo.toml --target-dir <home>/Development/ai/paladin/target/llvm-cov-target --workspace --features integration-tests,llm-all -- --test-threads=1` (exit status: 101)
make: *** [Makefile:407: coverage] Error 101
exit=2
```

### Coverage figure

| Figure | Lines |
|--------|-------|
| This walk | **none obtained** |
| Floor (ADR-0006) | 82% |
| CI, recorded for CIREL-11 (run `51990232074`, job `160746723226`, commit `189830c1`) | 188599/201775 = 93.47% |

`cargo test` stops at the first test target that fails (the script passes no `--no-fail-fast`), so targets
after `sqlite_writer_contract` did not run on the host and may hold further failures.

### The two failing tests

- **Cause: not established.** Both tests give a writer 5 seconds (`BUSY_TIMEOUT`) on a file-backed WAL
  database with 32 writer tasks. Whether they fail every time on this host, or only under instrumentation, or
  only sometimes, is unknown. CI's `Coverage` job passed on commit `189830c1` (run above), and
  `git diff c3621020 189830c1 --stat -- crates/paladin-storage Cargo.toml Cargo.lock` prints nothing.
- **The re-run command was wrong.** The file starts with `#![cfg(feature = "sqlite")]`, and `paladin-storage`
  enables no feature by default, so both cargo's "to rerun" line and the session's copy of it select 0 tests.
  The command that selects the three tests is
  `cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract -- --test-threads=1`.
  The executor ran it in its own cloud container on 2026-12-26: 3 passed in 4.83s, uninstrumented. That is not
  a bare-host result.
- **Under instrumentation** (not run by anyone):
  `cargo llvm-cov -p paladin-storage --features sqlite --test sqlite_writer_contract -- --test-threads=1`.

### The runbook's predictions

| Prediction | Result |
|------------|--------|
| Step 1: neither `env` line prints a name | Held |
| Step 2: exit 0; Redis on 6379, RustFS on 9000 and 9001, `paladin-app` on 8080 | Held. Whether this run built the image was not supplied |
| Step 3: `make coverage` fails with `ERROR: Redis unreachable` | Held |
| Step 4: `NOAUTH Authentication required.`, possibly with exit 0 | Held, through the Redis image |
| Step 5: `make coverage` succeeds against the test stack | **Wrong.** It named `localhost:6380` and `localhost:9010` as predicted, then failed twice |
| Step 5: Compose may warn about orphan containers | Held |
| Step 5: "the snippet reads the `lcov.info` the run wrote" | **Wrong as a safeguard.** `lcov.info` is tracked (`git ls-files lcov.info` names it; committed by `9786e62c` on 2026-08-13), so a failed run leaves the old file to be read. The executor ran the snippet on the committed file: `23182/33944 = 68.29%`, which is not a measurement of any current tree |
| Step 6: `lcov.info` "is not ignored by git; delete it or leave it untracked" | **Wrong.** `.gitignore` lists it and git tracks it anyway, so it is neither untracked nor safe to delete |

### Traps hit

1. `make coverage` after `make services-up` alone stops at "Redis unreachable": the development Redis is on
   port 6379 with a password, and the script probes neither.
2. `redis-cli`, a host requirement of the runbook, was not installed.
3. `target/llvm-cov-target` could not be created until ownership of `target/` was changed; why is not on
   record.
4. Two SQLite writer-contract tests failed with `database is locked`.
5. The "to rerun" command cargo prints for that file selects no test.
6. `lcov.info` exists whether or not the run wrote it.

### Deviations from the runbook

1. The walked commit predates the runbook (see *Host and commit*).
2. `cargo-llvm-cov` 0.7.1 was used, not 0.8.7. Steps 2 to 4 do not reach it; its effect on step 5 is unknown.
3. Step 4 was probed through `redis:7-alpine`, because the host has no `redis-cli`.
4. After the first step 5 failure the maintainer changed ownership of `target/` and ran `make coverage` again.
   The first failure stays on record.
5. Step 6 was run with `2>&1 | tail -3` and `${PIPESTATUS[0]}`, and `docker ps` without the
   `--filter name=paladin`.
6. The figure snippet was not run.

### What was corrected

The testing guide's bare-host steps now start `redis-test` and `rustfs-test`, say why `make services-up` does
not serve coverage, and say that no bare-host figure has been obtained yet. The two error messages of
`scripts/coverage.sh` and the help text and comment of `make coverage` name the same command; probing,
credentials and exit codes are unchanged. The guide also says that `lcov.info` is tracked and how to tell
whether a run wrote it.
Plan 70-13 (2026-12-27) superseded that last sentence: the file is no longer tracked, the script deletes any
earlier one first, and the guide now says so.

### What this walk does not show

- That a contributor on a bare host can reproduce CI's figure by following the guide. No run completed.
- Anything about macOS or another Linux host.
- Anything about `make coverage-html`.

## Findings carried forward

- OpenAI retry-header precedence, `x-should-retry` and the reset-header fallback differ from the guide:
  todo `2026-12-24-openai-retry-header-precedence-and-should-retry.md` (D-24).
- The guide's table lists three project-scoped token headers (`x-ratelimit-limit-project-tokens`,
  `x-ratelimit-remaining-project-tokens`, `x-ratelimit-reset-project-tokens`) that the parser does not
  read. Noted in the same todo.
- The fetched page is public documentation and can change; the quotations above are what it said at the
  recorded time.
- No bare-host coverage run has completed: two SQLite writer-contract tests failed, and the cause of the
  `target/` permission error is not on record. Todo
  `2026-12-26-bare-host-coverage-run-has-never-completed.md`.
- `lcov.info` is tracked, so a failed run leaves an old report behind, locally and in CI's checkout, where the
  Codecov upload step runs `always()`. The CI behaviour is read from `ci.yml`, not observed. Todo
  `2026-12-26-tracked-lcov-info-survives-a-failed-coverage-run.md`.
  Settled by plan 70-13 on 2026-12-27: `lcov.info` is untracked, `scripts/coverage.sh` deletes it before it
  starts, and the upload step needs this run's own file (shown by `tests/scripts/coverage_test.sh` and by
  reading `ci.yml`; a skip after a failed CI run has not been observed).
- `make services-up` still cannot serve `make coverage`. The script was deliberately not taught to probe a
  password-protected Redis; the guide and messages now point at the test stack instead.
