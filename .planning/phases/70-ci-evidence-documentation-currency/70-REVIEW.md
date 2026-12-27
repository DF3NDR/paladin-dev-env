---
phase: 70-ci-evidence-documentation-currency
reviewed: 2026-12-27T21:47:58Z
depth: standard
files_reviewed: 43
files_reviewed_list:
  - .github/workflows/ci.yml
  - crates/paladin-core/src/platform/container/principal.rs
  - crates/paladin-llm/src/rate_limit_headers.rs
  - crates/paladin-ports/src/output/embedding_port.rs
  - crates/paladin-ports/src/output/sanctum_port.rs
  - docs/src/api-reference/crate-map.md
  - docs/src/appendix/cli-configuration.md
  - docs/src/appendix/cli-onboarding.md
  - docs/src/appendix/cli-setup-check.md
  - docs/src/appendix/cli-usage.md
  - docs/src/appendix/sanctum-deployment.md
  - docs/src/contributing/testing-guide.md
  - docs/src/deployment/cicd.md
  - docs/src/deployment/docker.md
  - docs/src/getting-started/configuration.md
  - docs/src/operations/troubleshooting.md
  - docs/src/user-guides/arsenal-tools.md
  - docs/src/user-guides/parley-and-chronicle.md
  - k8s/deployment.yaml
  - k8s/secret.yaml.example
  - scripts/check-cli-name.sh
  - scripts/check-codeql-dismissals.sh
  - scripts/check-doc-env.allowlist
  - scripts/check-doc-env.sh
  - scripts/check-ignore-inventory.sh
  - scripts/check-version-strings.sh
  - scripts/coverage.sh
  - src/application/cli/commands/setup_check.rs
  - src/application/cli/config/paladin_config.rs
  - src/application/cli/templates/env.rs
  - src/application/services/run/worker.rs
  - src/bin/paladin-cli.rs
  - tests/cli/command_name_test.rs
  - tests/cli/mod.rs
  - tests/cli/setup_check_test.rs
  - tests/cli/snapshots/cli__setup_check_test__setup_check_keyless.snap
  - tests/cli/snapshots/cli__setup_check_test__setup_check_keyless_verbose.snap
  - tests/scripts/check-cli-name_test.sh
  - tests/scripts/check-codeql-dismissals_test.sh
  - tests/scripts/check-doc-env_test.sh
  - tests/scripts/check-ignore-inventory_test.sh
  - tests/scripts/check-version-strings_test.sh
  - tests/scripts/coverage_test.sh
findings:
  critical: 1
  warning: 8
  info: 6
  total: 15
status: issues_found
---

# Phase 70: Code Review Report

**Reviewed:** 2026-12-27
**Depth:** standard (re-review after gap-closure plans 70-12 to 70-14)
**Files Reviewed:** 43
**Status:** issues_found

## Summary

Both blockers of the 2026-12-26 review are fixed on this tree. One new blocker was found: choosing
"Merge" in `paladin-cli onboarding` deletes keys and comments from the user's `.env`. The code
predates this phase, but it sits in a file the gap closure edited and was not in the earlier review
scope.

### Previous blockers

| Earlier finding | State | How checked |
|---|---|---|
| CR-01, stale `lcov.info` uploaded after a failed run | Resolved | `git ls-files lcov.info` is empty; `rm -f` precedes every probe; `if:` needs `!cancelled()` and a non-empty `hashFiles`; `coverage_test.sh` passes 12 of 12. No CI run was observed. |
| CR-02, test literals counted as reads | Resolved for `tests/` directories | `check-doc-env.sh` and its 73 assertions pass; `MINIO_*` and `REDIS_HOST/PORT` are now test-only reads; onboarding, `env.rs` and the two k8s object-store names are corrected. A related gap remains (WR-04). |

The other earlier findings still hold and are carried forward as WR-01 to WR-03 and IN-01 to IN-05.

### Points checked in the gap-closure changes, with no defect found

- The Codecov `if:` cannot hide a failed upload: the step keeps `fail_ci_if_error: true`, and it is
  skipped only for a cancelled run, a run with no report, a fork pull request or Dependabot (read).
- `rm -f lcov.info` runs before every exit path of `coverage.sh`; only `set` and `cd` precede it (read).
- The `APP_REDIS_*` and `APP_MINIO_*` names in `env.rs` match `queue.rs` and `file_storage.rs`
  (read; the four `env.rs` unit tests pass).
- Every `secretKeyRef` key in `k8s/deployment.yaml` exists in `k8s/secret.yaml.example` (read).
- `check-doc-env.sh` cannot pass on an empty scan in practice: with no Rust reads the documented
  names are reported unread, and an empty product set exits 2 (read; harness run). Its stated
  inline-`#[cfg(test)]` limit has three current instances (`CADENCE_REDIS_URL`,
  `ETHERSCAN_API_KEY`, `UPDATE_OPENAPI`); all are reader-chosen names or a test switch.

### What was run and what was not

Run: the five documentation and register guards, six shell harnesses, the `env.rs` unit tests,
`cargo test -p paladin-ports --doc` (248 passed, 97 ignored), the `setup_check` and `command_name`
CLI tests (10 passed), and scratch fixtures for CR-01, WR-01, WR-02 and WR-04.

Not run: the full workspace tests, clippy, coverage, any GitHub Actions job, any Docker or
Kubernetes manifest. Files changed only in comments or rustdoc (`principal.rs`, `worker.rs`,
`paladin_config.rs`, the two port files) were read as phase diffs, not in full.

Noticed outside the file list (read only): `src/config/settings.rs:675` sets the object store's
`max_retries` from `max_idle_conns`; `src/application/cli/commands/onboarding.rs` says "At least one
is required" and then continues instead of retrying.

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: Onboarding "Merge" deletes API keys and comments from the user's `.env`

**File:** `src/application/cli/templates/env.rs:86-134` (written out by
`src/application/cli/commands/onboarding.rs:594-605` with truncation)
**Confirmation:** Confirmed by running. The function was copied unchanged into a scratch program.
**Issue:** The merge rebuilds the file from a map:

- Lines 117-129 write only the three known provider keys, then every key that does **not** end in
  `_API_KEY`. Any other `*_API_KEY` is dropped.
- Line 93 collects the existing comments into `comments`, which is never written.

With an input holding `# my own note`, `# GROQ_API_KEY=commented-out`, `GEMINI_API_KEY=...`,
`export XAI_API_KEY=...`, `ETHERSCAN_API_KEY=...` and `DATABASE_URL=...`, the output held only
`OPENAI_API_KEY` and `DATABASE_URL`. The three keys and both comments were gone. The file is then
truncated and rewritten with no backup, so the secrets are lost. The merged file also loses the
"Optional Services" block, and the remaining lines come out in random `HashMap` order.
`test_merge_env_content` passes because its only extra variable does not end in `_API_KEY`.
`docs/src/appendix/cli-onboarding.md:144-148` promises that merge preserves settings and comments.

A related path, confirmed by reading only: `onboarding.rs:595` uses `.ok()` on the read, so an
unreadable or non-UTF-8 `.env` is treated as absent and overwritten under "Merge".
**Fix:** Keep the existing lines in order, replace only the keys being updated and append the rest.

```rust
let updates: Vec<(&str, &str)> = new_content
    .lines()
    .filter(|l| !l.trim_start().starts_with('#'))
    .filter_map(|l| l.split_once('='))
    .map(|(k, v)| (k.trim(), v.trim()))
    .collect();
let mut seen = HashSet::new();
let mut out = String::new();
for line in existing.lines() {
    let body = line.trim_start();
    let prefix = if body.starts_with("export ") { "export " } else { "" };
    let key = body[prefix.len()..].split_once('=').map(|(k, _)| k.trim());
    match updates.iter().find(|(k, _)| Some(*k) == key) {
        Some((k, v)) => {
            seen.insert(*k);
            out.push_str(&format!("{prefix}{k}={v}\n"));
        }
        None => {
            out.push_str(line);
            out.push('\n');
        }
    }
}
for (k, v) in updates.iter().filter(|(k, _)| !seen.contains(k)) {
    out.push_str(&format!("{k}={v}\n"));
}
```

A commented line has a key starting with `#`, so it never matches. Add a test with a fourth
`*_API_KEY` and a comment, and make `onboarding.rs` return the read error.

## Warnings

### WR-01: `check-doc-env.sh` treats ordinary `.env` lines as shell locals

**File:** `scripts/check-doc-env.sh:371-386`
**Confirmation:** Confirmed by running a fixture (carried forward).
**Issue:** `GARRISON_TYPE=sqlite` and `LOG_LEVEL=debug` in a `# .env` block, read by no code, give
`OK`, exit 0. A name assigned alone on a line is a local unless it has a listed prefix or suffix,
and the classification applies to the whole page.
**Fix:** Treat a name as local only when the same fenced block also expands it (`$NAME`,
`${NAME}`), or when the block is not an env listing. Add the fixture to the harness.

### WR-02: `check-cli-name.sh` misses common forms of the bare command

**File:** `scripts/check-cli-name.sh` (the `bare` and `via_cargo` patterns and the per-line loop in
`main()`)
**Confirmation:** Confirmed by running a fixture (carried forward).
**Issue:** All of these pass with exit 0: `paladin --quiet agent run`,
`paladin --verbose setup-check`, `cargo run --bin paladin ... -- \` continued on the next line,
`paladin help agent`, `paladin \` continued, and `["paladin", "agent", "run"]`.
**Fix:** Join backslash-continued lines before matching, allow the two global flags between
`paladin` and the subcommand, and add `help` to the word list.

### WR-03: The garrison YAML examples do not load

**File:** `docs/src/appendix/cli-configuration.md:378-381` (same shape at 71-76 and in the other
garrison blocks of the page)
**Confirmation:** Confirmed by reading the struct and the loader (carried forward). Not executed.
**Issue:** `path:` sits directly under `garrison:`. The schema is `garrison.config.path`
(`paladin_config.rs`, `GarrisonConfig`), and the loader fails with `garrison.config.path is required
for type: sqlite`. `max_entries` at that level is ignored and `ttl_seconds` is not a field.
Outside the file list, `examples/cli_configs/paladin_full_config.yaml:108` uses `garrison_type:`
where the struct requires `type:`.
**Fix:**

```yaml
garrison:
  type: "sqlite"
  config:
    path: "/var/lib/paladin/memory/agent.db"
```

### WR-04: A shell variable in any script satisfies a documented environment name

**File:** `scripts/check-doc-env.sh:266-288`
**Confirmation:** Confirmed by running a fixture and by probing the real read set.
**Issue:** Every `$NAME` and `${NAME}` under `scripts/`, `.github/workflows`, `docker/`, `k8s/` and
the Makefile counts as a product read, including a script's own local variables. A fixture with
`MODE=fast; echo "$MODE"` in `scripts/x.sh` and `export MODE=production` in the docs gives `OK`,
exit 0. On the real tree `NAME`, `VERSION`, `TAG`, `MODE`, `COUNT` and `FLOOR` are all in the
product set. This is not among the two limits the header states, so an operator page can tell
the reader to export a name that nothing reads.
**Fix:** In shell and workflow files, subtract names the same file assigns as locals (the
`shell_locals` logic already exists) unless it reads them with a default (`${NAME:-}`). At minimum,
state this as a third limit in the header.

### WR-05: The deployment passes `REDIS_PASSWORD`, which Paladin does not read

**File:** `k8s/deployment.yaml:114-119`
**Confirmation:** Confirmed by reading (`src/config/queue.rs:64`, `Settings` fields,
`k8s/configmap.yaml`). Not deployed.
**Issue:** The queue reads `APP_REDIS_PASSWORD`. This is the defect 70-12 fixed for the two
object-store names, left in place two entries above them; an authenticated Redis would be contacted
with no password. The manifest also sets neither `APP_REDIS_HOST` nor `APP_MINIO_ENDPOINT`, and the
ConfigMap's `redis:` and `minio:` sections are not `Settings` fields (`queue` and `file_storage`
are), so both addresses would default to localhost. The effect is latent today because the container
command is a `sleep` placeholder. The gate does not catch it because `docker-compose.yml` expands
`${REDIS_PASSWORD}`.
**Fix:**

```yaml
- name: APP_REDIS_PASSWORD
  valueFrom:
    secretKeyRef:
      name: paladin-secrets
      key: REDIS_PASSWORD
      optional: true
- name: APP_REDIS_HOST
  value: paladin-redis
- name: APP_MINIO_ENDPOINT
  value: paladin-rustfs:9000
```

An empty `REDIS_PASSWORD` (the example's default) then becomes `Some("")`; omit the key or check
how the adapter treats it.

### WR-06: The troubleshooting commands for `paladin-secrets` break the deployment

**File:** `docs/src/operations/troubleshooting.md:92-94, 397-398, 506-510`
**Confirmation:** Confirmed by reading against `k8s/deployment.yaml` and `secret.yaml.example`.
**Issue:**

- Lines 92-94 and 397-398 use the key `openai-api-key`; the deployment requires `OPENAI_API_KEY`.
  The first command pipes into `kubectl apply`, which can replace the secret's content with the
  wrong key only.
- Lines 506-510 (edited in this phase) create `paladin-secrets` with the four store keys and no
  `OPENAI_API_KEY`, which is not optional. On an existing secret `kubectl create` fails with
  "already exists".
- None of the three passes `-n paladin`, so each writes to the current namespace.

**Fix:** Patch only the keys that change.

```bash
kubectl -n paladin patch secret paladin-secrets --type merge -p \
  '{"stringData":{"MINIO_ACCESS_KEY":"<key>","MINIO_SECRET_KEY":"<secret>"}}'
```

Use the same form with `OPENAI_API_KEY` for the other two, then restart the deployment.

### WR-07: `setup-check` reports success right after onboarding without seeing the `.env`

**File:** `src/application/cli/commands/setup_check.rs:155-166, 364-383`
**Confirmation:** Confirmed by reading (only `src/main.rs` calls `dotenv`) and by the passing test
`an_empty_env_file_and_no_keys_exits_zero`.
**Issue:** Onboarding writes `.env` and tells the user to run `setup-check` to verify. `paladin-cli`
does not load that file, so every provider row is skipped, `.env file` passes on existence alone,
and the command prints "All checks passed!" with exit 0, although nothing was validated. The
"Next Steps" box also says to verify variables in `.env`. The setup-check docs page describes this,
but the command output does not.
**Fix:** When `.env` exists and no provider variable is set, report a warning such as "`.env` is not
loaded; export it with `set -a; . ./.env; set +a`", or load the file in `setup-check`.

### WR-08: The onboarding page describes behaviour the wizard does not have

**File:** `docs/src/appendix/cli-onboarding.md:137-148, 231-252, 295-301, 327-341`
**Confirmation:** Confirmed by reading `onboarding.rs` and `interactive/wizard.rs` and by searching
the source and `examples/`.
**Issue:**

- Merge is said to preserve settings and comments (see CR-01).
- "Resumable Wizard State" describes `.paladin/onboarding.state`. No code writes or reads a state
  file; `with_resume` only sets an in-memory flag.
- "Non-Interactive Mode" says exported keys skip key input. `ApiKeyInputStep` always prompts, and
  line 341 of the same section says no variable is read.
- `cp examples/.env.template .env` names a file that does not exist.
- The prompt is shown with Merge first; the code offers Overwrite first.

**Fix:** Delete the resume and non-interactive sections, replace the template command with
`cp .env.example .env`, and correct the merge text and prompt order.

## Info

### IN-01: The action that receives `CODECOV_TOKEN` is referenced by a mutable tag

**File:** `.github/workflows/ci.yml:1699`
**Confirmation:** Confirmed by reading (carried forward).
**Issue:** `codecov/codecov-action@v5` can be moved to other code, and the step takes a repository
secret in a required job.
**Fix:** Pin to a full commit SHA with the version in a comment.

### IN-02: `setup-check` reports a failing `rustc` as passing

**File:** `src/application/cli/commands/setup_check.rs:133-145`
**Confirmation:** Confirmed by reading (carried forward; predates the phase).
**Issue:** The exit status is ignored, so a rustup shim with no toolchain passes with empty
parentheses.
**Fix:** Add `.filter(|o| o.status.success())` after `.ok()`.

### IN-03: The feature gate does not read command-line or title-case forms

**File:** `scripts/check-version-strings.sh:704`
**Confirmation:** Confirmed by reading (carried forward). No live instance was searched for in this
pass.
**Issue:** A table headed `Feature Flag` (capital F) is skipped silently, and `--features <name>` in
commands is not checked.
**Fix:** Compare the header case-insensitively and consider a class for `--features` values.

### IN-04: Public rustdoc points into internal planning files

**File:** `crates/paladin-llm/src/rate_limit_headers.rs:85-152`
**Confirmation:** Confirmed by reading (carried forward).
**Issue:** Published documentation cites `.planning/...` paths that docs.rs readers cannot open and
that move when phases are archived.
**Fix:** Keep the URL and fetch date in `///`; move the paths to `//` comments.

### IN-05: The CodeQL anchor clause accepts a non-unique anchor

**File:** `scripts/check-codeql-dismissals.sh:280` (clause `CLAUSE_ANCHOR`)
**Confirmation:** Containment-only check confirmed by reading. The earlier count of 2 non-unique
rows out of 45 was not re-measured.
**Issue:** A row can drift onto another line holding the same text and still pass.
**Fix:** Require a unique anchor, or record which occurrence is meant.

### IN-06: One row of the upload-condition table tests nothing new

**File:** `tests/scripts/coverage_test.sh:228-229`
**Confirmation:** Confirmed by reading.
**Issue:** "push with a report after a failed earlier step" passes the same input as "push with a
report"; the model has no failed-step state, so the row's name claims coverage it does not give.
The `NO_STATUS_FUNCTION` check is what actually protects the floor-failure case.
**Fix:** Remove the row, or add a `failed` field and evaluate `success()`/`failure()`.

---

_Reviewed: 2026-12-27_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
