---
phase: 70-ci-evidence-documentation-currency
reviewed: 2026-12-30T21:35:52Z
depth: standard
files_reviewed: 56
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
  - docs/src/appendix/sentinel.md
  - docs/src/contributing/testing-guide.md
  - docs/src/deployment/cicd.md
  - docs/src/deployment/docker.md
  - docs/src/deployment/kubernetes.md
  - docs/src/deployment/production.md
  - docs/src/getting-started/configuration.md
  - docs/src/operations/performance-tuning.md
  - docs/src/operations/troubleshooting.md
  - docs/src/user-guides/arsenal-tools.md
  - docs/src/user-guides/garrison-memory.md
  - docs/src/user-guides/parley-and-chronicle.md
  - examples/cli_configs/advanced_paladin.yaml
  - examples/cli_configs/basic_paladin.yaml
  - examples/cli_configs/paladin_full_config.yaml
  - examples/cli_configs/paladin_with_arsenal.yaml
  - examples/cli_configs/paladin_with_garrison.yaml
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
  - tests/cli/doc_garrison_yaml_test.rs
  - tests/cli/mod.rs
  - tests/cli/onboarding_page_test.rs
  - tests/cli/setup_check_test.rs
  - tests/cli/snapshots/cli__setup_check_test__setup_check_keyless.snap
  - tests/cli/snapshots/cli__setup_check_test__setup_check_keyless_verbose.snap
  - tests/scripts/check-cli-name_test.sh
  - tests/scripts/check-codeql-dismissals_test.sh
  - tests/scripts/check-doc-env_test.sh
  - tests/scripts/check-ignore-inventory_test.sh
  - tests/scripts/check-version-strings_test.sh
  - tests/scripts/coverage_test.sh
  - tests/scripts/doc-secret-commands_test.sh
findings:
  critical: 1
  warning: 11
  info: 11
  total: 23
status: issues_found
---

# Phase 70: Code Review Report

**Reviewed:** 2026-12-30 (HEAD `43e0a55e`)
**Depth:** standard (re-review after gap-closure plans 70-15 to 70-18)
**Files Reviewed:** 56
**Status:** issues_found

## Summary

The three gaps taken on by plans 70-15 to 70-18 (WR-03, WR-06, WR-08) are closed for what they
named. The new tests and the new shell harness pass, and no defect was found that makes one of them
pass a wrong garrison section or secret command of the kind it was written for.

CR-01 (onboarding "Merge" drops keys) still stands, as planned, carried by a pending todo.

Six new warnings and five new info items follow. Most are in text that the existing checks do not
read: whole `config.yml` examples around the corrected garrison sections, CLI commands next to the
corrected YAML, commented samples in the example files, and two new sentences on the corrected pages.

### State of earlier findings

| Earlier finding | State | Evidence |
|---|---|---|
| CR-01, Merge deletes keys and comments | Stands (todo) | `env.rs` unchanged; `onboarding_page_says_what_merge_loses_and_nothing_else` passes, which requires the loss |
| WR-01, WR-02, WR-04, guard blind spots | Stand | No file under `scripts/` changed since `9c807535`; fixtures not re-run |
| WR-03, garrison YAML does not load | Resolved | `ee1b9e7c`, `5a66d9db`, `fbac0c88`, `bdc9ab9c`, `4e6e1ef6`, `34087a78`; `doc_garrison_yaml_test.rs` passes |
| WR-05, `REDIS_PASSWORD` in k8s | Stands (todo) | `k8s/deployment.yaml` unchanged |
| WR-06, troubleshooting secret commands | Resolved | `c9a5fc8a`; `doc-secret-commands_test.sh` passes 16 of 16 |
| WR-07, `setup-check` and `.env` | Stands (todo) | `setup_check.rs` unchanged |
| WR-08, onboarding page | Resolved, one new error (WR-12) | `3de45706`; `onboarding_page_test.rs` passes |
| IN-01 to IN-06 | Stand | The files are unchanged since `9c807535` |

### What was run and what was not

Run: `cargo test -p paladin-ai --features cli --test cli` filtered to `doc_garrison_yaml`,
`onboarding_page`, `setup_check` and `command_name` (39 passed);
`tests/scripts/doc-secret-commands_test.sh` (16 passed); `paladin --config` on the two documented
deployment configurations (WR-09); `paladin-cli` on an `sse` agent file, on the Sentinel page's
commands and on `onboarding` without a terminal.

Not run: the full workspace tests, clippy, coverage, the other shell guards, any CI job, any Docker
or Kubernetes command. No provider was contacted.

Code, scripts, manifests and workflow files did not change since the 2026-12-27 review, so they were
not read again in full; their findings are carried forward from that review.

Noticed outside the file list (read only): `src/config/settings.rs` sets the object store's
`max_retries` from `max_idle_conns`; `onboarding.rs` says "At least one is required" and then
continues instead of retrying.

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: Onboarding "Merge" deletes API keys and comments from the user's `.env`

**File:** `src/application/cli/templates/env.rs:86-134` (written out by
`src/application/cli/commands/onboarding.rs:594-605` with truncation)
**Confirmation:** Confirmed by running on 2026-12-27; the code is unchanged and the current
onboarding page test still observes the loss.
**Issue:** The merge rebuilds the file from a map:

- Lines 117-129 write only the three known provider keys, then every key that does **not** end in
  `_API_KEY`. Any other `*_API_KEY` is dropped.
- Line 93 collects the existing comments into `comments`, which is never written.

The file is truncated and rewritten with no backup, so the secrets are lost. The surviving lines come
out in random `HashMap` order. `onboarding.rs:595` uses `.ok()` on the read, so an unreadable or
non-UTF-8 `.env` is treated as absent and overwritten under "Merge".
`docs/src/appendix/cli-onboarding.md` now states the loss (`3de45706`); the product is unchanged.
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

Make `onboarding.rs` return the read error. When this lands, change the Merge text on the page and
the two sentences in `tests/cli/onboarding_page_test.rs` in the same commit.

## Warnings

### WR-01: `check-doc-env.sh` treats ordinary `.env` lines as shell locals

**File:** `scripts/check-doc-env.sh:371-386`
**Confirmation:** Confirmed by running a fixture on 2026-12-27 (carried forward; file unchanged).
**Issue:** `GARRISON_TYPE=sqlite` and `LOG_LEVEL=debug` in a `# .env` block, read by no code, give
`OK`, exit 0. A name assigned alone on a line is a local unless it has a listed prefix or suffix,
and the classification applies to the whole page.
**Fix:** Treat a name as local only when the same fenced block also expands it (`$NAME`,
`${NAME}`), or when the block is not an env listing. Add the fixture to the harness.

### WR-02: `check-cli-name.sh` misses common forms of the bare command

**File:** `scripts/check-cli-name.sh` (the `bare` and `via_cargo` patterns and the per-line loop in
`main()`)
**Confirmation:** Confirmed by running a fixture on 2026-12-27 (carried forward; file unchanged).
**Issue:** All of these pass with exit 0: `paladin --quiet agent run`,
`paladin --verbose setup-check`, `cargo run --bin paladin ... -- \` continued on the next line,
`paladin help agent`, `paladin \` continued, and `["paladin", "agent", "run"]`.
**Fix:** Join backslash-continued lines before matching, allow the two global flags between
`paladin` and the subcommand, and add `help` to the word list.

### WR-04: A shell variable in any script satisfies a documented environment name

**File:** `scripts/check-doc-env.sh:266-288`
**Confirmation:** Confirmed by running a fixture on 2026-12-27 (carried forward; file unchanged).
**Issue:** Every `$NAME` and `${NAME}` under `scripts/`, `.github/workflows`, `docker/`, `k8s/` and
the Makefile counts as a product read, including a script's own local variables. A fixture with
`MODE=fast; echo "$MODE"` in `scripts/x.sh` and `export MODE=production` in the docs gives `OK`,
exit 0.
**Fix:** In shell and workflow files, subtract names the same file assigns as locals unless it reads
them with a default (`${NAME:-}`). At minimum, state this as a third limit in the header.

### WR-05: The deployment passes `REDIS_PASSWORD`, which Paladin does not read

**File:** `k8s/deployment.yaml:114-119`
**Confirmation:** Confirmed by reading (`src/config/queue.rs`, `APP_REDIS_PASSWORD`). Not deployed.
Carried by todo `2026-12-30-k8s-deployment-passes-redis-password-paladin-does-not-read.md`.
**Issue:** The queue reads `APP_REDIS_PASSWORD`, so an authenticated Redis would be contacted with
no password. The manifest also sets neither `APP_REDIS_HOST` nor `APP_MINIO_ENDPOINT`. The effect
is latent while the container command is a `sleep` placeholder.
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

### WR-07: `setup-check` reports success right after onboarding without seeing the `.env`

**File:** `src/application/cli/commands/setup_check.rs:155-166, 364-383`
**Confirmation:** Confirmed by reading and by the passing test
`an_empty_env_file_and_no_keys_exits_zero` (carried forward).
**Issue:** Onboarding writes `.env` and tells the user to run `setup-check` to verify. `paladin-cli`
does not load that file, so every provider row is skipped, `.env file` passes on existence alone,
and the command exits 0 although nothing was validated.
**Fix:** When `.env` exists and no provider variable is set, report a warning such as "`.env` is not
loaded; export it with `set -a; . ./.env; set +a`", or load the file in `setup-check`.

### WR-09: The documented deployment `config.yml` files still do not load

**File:** `docs/src/deployment/docker.md:190-241`, `docs/src/deployment/kubernetes.md:418-464`
**Confirmation:** Confirmed by running `paladin --config` on both blocks, extracted unchanged.
**Issue:**

- Docker example: `missing configuration field "arsenal.default_timeout_seconds"`.
- Kubernetes ConfigMap: `missing configuration field "queue.redis_db"`.

Both also lack the top-level `llm_type`, `llm_url`, `llm_api_key`, `sources` and `max_file_size`,
which `Settings` declares without a default. The corrected `garrison` sections sit in files that
stop the binary at startup. `doc_garrison_yaml_test.rs` loads only the section, so it cannot see
this (its header says so). The `deferred-items.md` entry on incomplete examples names only
`getting-started/configuration.md`. The defect predates the phase.
**Fix:** Start both examples from `config.example.yml`, which loads, and extend the test to load
each whole `config.yml` block with `Settings::load_from_file`. If that is left for later, add a
pending todo and mark the blocks as excerpts.

### WR-10: The `garrison` section of `config.yml` changes nothing, but the pages offer it as a memory fix

**File:** `docs/src/operations/troubleshooting.md:145-160`, `docs/src/deployment/docker.md:793-806`,
`docs/src/getting-started/configuration.md:376-377`, `docs/src/user-guides/garrison-memory.md:240-254`
**Confirmation:** Confirmed by searching `src` and `crates`: nothing outside `settings.rs` calls
`get_garrison_config` or reads `Settings::garrison`. Recorded in `deferred-items.md` under 70-17.
**Issue:** An operator with an out-of-memory pod is told to lower `max_entries` and `max_tokens`.
The edit has no effect at run time, and `APP_GARRISON_*` has none either. The gap closure rewrote
these blocks so that they load, which makes the advice look verified.
**Fix:** Say on each page that the application loads the section and does not yet apply it, and
remove the two "reduce the Garrison limits" remedies. Track the missing wiring in a pending todo.

### WR-11: The Sentinel page sends readers to flags and command forms the CLI rejects

**File:** `docs/src/appendix/sentinel.md:429-469, 474-475`
**Confirmation:** Confirmed by running the built `paladin-cli`: `--image` gives `unexpected argument
'--image' found`; `agent run vision_analyzer --image ... --task ...` gives `unexpected argument
'vision_analyzer' found`.
**Issue:**

- The new sentence says to pass files "with `--image` and `--document`". `--image` exists only in a
  build with the `vision` feature, and `--document` returns an error without `content-processing`.
  Neither is part of the documented `--features cli` install, and the page names neither feature.
- The "CLI Usage" commands above it use a positional agent name and `--task`, which do not exist in
  any build. This part is recorded in `deferred-items.md` under 70-15.

**Fix:** State the build once and use the real forms.

```bash
cargo install paladin-ai --features cli,vision,content-processing --locked --bin paladin-cli
paladin-cli agent run -c vision_config.yaml -i "Describe this image" --image photo.jpg
```

### WR-12: The onboarding page says the `new` commands replace existing files; they ask first

**File:** `docs/src/appendix/cli-onboarding.md:333-337`
**Confirmation:** Confirmed by reading `commands/agent.rs:139-150` and `commands/battalion.rs:119-130`
and by running `agent new` over an existing file without a terminal: it stopped with `Interactive
prompts require a TTY environment` and the file was unchanged.
**Issue:** "These commands replace existing files of the same name" is false. Both ask
`File '...' already exists. Overwrite?` and fail without a terminal. Without `-p`, `agent new` may
also prompt. A page that was corrected to describe the real behaviour states the opposite here, and
`onboarding_page_test.rs` does not check it.
**Fix:** Replace the sentence with "If a file exists, each command asks before it replaces it."

### WR-13: The commented `sse` samples in the example files are rejected when uncommented

**File:** `examples/cli_configs/paladin_with_arsenal.yaml:104-141`,
`examples/cli_configs/paladin_full_config.yaml:168-177`
**Confirmation:** Confirmed by running an agent file with a `type: "sse"` server: `type 'sse' is
deprecated: the mislabeled plain-HTTP adapter has been retired. Use 'streamable_http' instead.`
**Issue:** Four samples say "Uncomment to use" with `type: "sse"`. Each makes `agent run` fail.
`example_agent_files_load` checks commented `garrison` samples only.
**Fix:** Use `type: "streamable_http"` with `endpoint`, rename the headings, and check commented
`# arsenal:` samples in the same test.

### WR-14: A troubleshooting step prints every API key to the terminal

**File:** `docs/src/operations/troubleshooting.md:405`
**Confirmation:** Confirmed by reading against `k8s/deployment.yaml`, whose env holds
`OPENAI_API_KEY`, `APP_MINIO_SECRET_KEY` and others. Predates the phase. Not run on a cluster.
**Issue:** `kubectl exec deployment/paladin -- env | grep -i key` shows the secret values, which
then end up in scrollback or a pasted bug report. It also lacks `-n paladin`.
**Fix:** Print names only.

```bash
kubectl -n paladin exec deployment/paladin -- sh -c 'env | cut -d= -f1 | grep -i key'
```

## Info

### IN-01: The action that receives `CODECOV_TOKEN` is referenced by a mutable tag

**File:** `.github/workflows/ci.yml:1699`
**Confirmation:** Confirmed by reading (carried forward).
**Issue:** `codecov/codecov-action@v5` can be moved to other code, and the step takes a repository
secret.
**Fix:** Pin to a full commit SHA with the version in a comment.

### IN-02: `setup-check` reports a failing `rustc` as passing

**File:** `src/application/cli/commands/setup_check.rs:133-145`
**Confirmation:** Confirmed by reading (carried forward).
**Issue:** The exit status is ignored.
**Fix:** Add `.filter(|o| o.status.success())` after `.ok()`.

### IN-03: The feature gate does not read command-line or title-case forms

**File:** `scripts/check-version-strings.sh:704`
**Confirmation:** Confirmed by reading (carried forward).
**Issue:** A table headed `Feature Flag` (capital F) is skipped silently, and `--features <name>` in
commands is not checked.
**Fix:** Compare the header case-insensitively and consider a class for `--features` values.

### IN-04: Public rustdoc points into internal planning files

**File:** `crates/paladin-llm/src/rate_limit_headers.rs:85-152`
**Confirmation:** Confirmed by reading (carried forward).
**Issue:** Published documentation cites `.planning/...` paths that docs.rs readers cannot open.
**Fix:** Keep the URL and fetch date in `///`; move the paths to `//` comments.

### IN-05: The CodeQL anchor clause accepts a non-unique anchor

**File:** `scripts/check-codeql-dismissals.sh:280` (clause `CLAUSE_ANCHOR`)
**Confirmation:** Confirmed by reading (carried forward).
**Issue:** A row can drift onto another line holding the same text and still pass.
**Fix:** Require a unique anchor, or record which occurrence is meant.

### IN-06: One row of the upload-condition table tests nothing new

**File:** `tests/scripts/coverage_test.sh:228-229`
**Confirmation:** Confirmed by reading (carried forward).
**Issue:** "push with a report after a failed earlier step" passes the same input as "push with a
report".
**Fix:** Remove the row, or add a `failed` field to the model.

### IN-07: The scheduler section gives a wrong channel size and a different cron format

**File:** `docs/src/appendix/cli-configuration.md:196-215, 494-497`
**Confirmation:** Confirmed by reading `src/config/scheduler.rs`. No cron string was parsed.
**Issue:** The default `channel_size` is 200, not 100. `default_cron` is documented in the code as
6-field (`sec min hour day month weekday`, default `0 0 * * * *`); the page teaches five fields.
The gap closure added a sentence to this section and left the values.
**Fix:** Use the code's defaults and six-field examples.

### IN-08: The `GarrisonConfig` table is wrong

**File:** `docs/src/user-guides/garrison-memory.md:167-171`
**Confirmation:** Recorded in `deferred-items.md` under 70-17; read on the page.
**Issue:** It names an `Oldest` eviction strategy, which does not exist, and gives `max_tokens` as
none by default (`Some(4000)`). It contradicts the corrected section lower on the same page.
**Fix:** `max_tokens` 4000, `eviction_strategy` `ImportanceBased`.

### IN-09: The corrected example files still carry ignored keys and stale statements

**File:** `examples/cli_configs/` (`paladin_with_garrison.yaml`, `advanced_paladin.yaml`,
`basic_paladin.yaml`, `paladin_full_config.yaml`, `paladin_with_arsenal.yaml`)
**Confirmation:** Confirmed by parsing each file's keys against `PaladinYamlConfig`, and by reading.
**Issue:**

- All five set `user_name`, which the loader ignores; the plan removed it from the doc pages.
  `advanced_paladin.yaml:102` sets an ignored `description` on an MCP server.
- `paladin_with_garrison.yaml` says `max_tokens: 4000` "controls total token usage"; the stored
  entries carry no token count, so it never applies. It also sends readers to `paladin_with_rag.yaml`,
  which does not load, and to `docs/GARRISON.md` and `docs/CLI_USAGE.md`, which do not exist.

**Fix:** Delete the ignored keys and correct the comments. Report unknown top-level keys for example
files in the test.

### IN-10: Limits of the new checks that their headers do not state

**File:** `tests/cli/doc_garrison_yaml_test.rs:121-147`,
`tests/scripts/doc-secret-commands_test.sh:262-267`, `tests/cli/onboarding_page_test.rs:161-193`
**Confirmation:** Confirmed by reading. No current page uses any of these forms.
**Issue:**

- `fenced_blocks` sees backtick fences only, so a `garrison` section in a `~~~yaml` block is neither
  checked nor reported by the walk.
- The secret harness judges a command only if a word holds `paladin-secrets`. A later
  `kubectl apply -f k8s/secret.yaml.example`, which would write placeholders over the real keys, or
  a delete by label, passes.
- The Merge test ties two of the page's five stated losses to behaviour (not `export`, non-UTF-8 or
  lines without `=`).

**Fix:** Accept `~~~` as a fence, judge `apply`, `replace` and `delete` commands that name
`k8s/secret*` or `secret`, and add the three inputs to the merge test.

### IN-11: The deployment pages use secret key names the shipped manifest does not read

**File:** `docs/src/deployment/kubernetes.md:470-495`, `docs/src/deployment/production.md:160-178`
**Confirmation:** Confirmed by reading against `k8s/deployment.yaml`. Recorded in
`deferred-items.md`.
**Issue:** `openai-api-key` and the others are lower-case. A secret made from these pages does not
satisfy the required `OPENAI_API_KEY` of `k8s/deployment.yaml`. The troubleshooting page warns about
this; the two pages do not.
**Fix:** Use the upper-case names of `k8s/secret.yaml.example` on both pages.

---

_Reviewed: 2026-12-30_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
