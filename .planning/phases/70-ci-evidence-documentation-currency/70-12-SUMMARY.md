---
phase: 70-ci-evidence-documentation-currency
plan: 12
subsystem: docs
tags: [check-doc-env, env-vars, onboarding, kubernetes, gap-closure]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "scripts/check-doc-env.sh and its allowlist (plan 70-07)"
provides:
  - "check-doc-env.sh keeps a product read set and a test read set; test reads satisfy the testing guide only"
  - "Onboarding page and generated .env name APP_MINIO_* and APP_REDIS_*; REDIS_URL and QDRANT_URL labelled as setup-check inputs"
  - "k8s/deployment.yaml passes APP_MINIO_ACCESS_KEY and APP_MINIO_SECRET_KEY"
  - "Pending todo for the onboarding merge-mode defects"
affects: [70-14, cli-onboarding, kubernetes-manifests, documentation-gates]

tech-stack:
  added: []
  patterns:
    - "A documented variable name is satisfied by product, script or example code, not by a test literal"
    - "Generated configuration text is tested by applying its lines through the real EnvOverridable overlays with an injected lookup"

key-files:
  created:
    - .planning/todos/pending/2026-12-27-onboarding-merge-drops-other-provider-keys.md
  modified:
    - scripts/check-doc-env.sh
    - scripts/check-doc-env.allowlist
    - tests/scripts/check-doc-env_test.sh
    - docs/src/appendix/cli-onboarding.md
    - Makefile
    - src/application/cli/templates/env.rs
    - CHANGELOG.md
    - k8s/deployment.yaml
    - k8s/secret.yaml.example
    - docs/src/operations/troubleshooting.md

key-decisions:
  - "A name read only under a tests/ directory satisfies docs/src/contributing/testing-guide.md and no other page without a reasoned allowlist entry (reverses FA-70-07-a)"
  - "REDIS_URL and QDRANT_URL stay in the page and template, labelled as inputs of paladin-cli setup-check only"
  - "The Kubernetes Secret keys keep their names; only the container variable names gain the APP_ prefix"

requirements-completed: [DOCS-11]

coverage:
  - id: D1
    description: "The guard rejects a name that only tests read on every page except the testing guide"
    requirement: DOCS-11
    verification:
      - kind: other
        ref: "./tests/scripts/check-doc-env_test.sh (73 assertions)"
        status: pass
    human_judgment: false
  - id: D2
    description: "The onboarding page names the object-store and queue variables the product reads, and labels the two setup-check variables"
    requirement: DOCS-11
    verification:
      - kind: other
        ref: "./scripts/check-doc-env.sh and the grep/awk line counts of Task 1 verify (3, 2, 2)"
        status: pass
    human_judgment: false
  - id: D3
    description: "Uncommenting the queue and object-store lines of a newly generated .env changes QueueConfig and FileStorageConfig"
    requirement: DOCS-11
    verification:
      - kind: unit
        ref: "src/application/cli/templates/env.rs#uncommented_object_store_and_queue_lines_reach_the_config"
        status: pass
      - kind: unit
        ref: "src/application/cli/templates/env.rs#unprefixed_commented_settings_are_labelled_as_setup_check_inputs"
        status: pass
    human_judgment: false
  - id: D4
    description: "The Kubernetes manifest passes the object-store credentials under APP_MINIO_ names, and every secretKeyRef key exists in the example Secret"
    requirement: DOCS-11
    verification:
      - kind: other
        ref: "python3 -I yaml assertion of Task 3 verify; make check-gates"
        status: pass
    human_judgment: false

duration: 12min
completed: 2026-12-27
status: complete
---

# Phase 70 Plan 12: Optional settings the product reads Summary

**The doc-env guard no longer accepts a test literal on operator pages, and the onboarding page, the generated `.env` and the Kubernetes manifest now use `APP_MINIO_*` (and, for the queue, `APP_REDIS_*`), the names the application reads.**

## Performance

- **Duration:** 12 min
- **Started:** 2026-12-27T20:51:38Z
- **Completed:** 2026-12-27T21:04:06Z
- **Tasks:** 3
- **Files modified:** 11 (10 modified, 1 created)

## Accomplishments

- The stricter guard found the live defect by itself on the real tree, then passed after the page was corrected, with eight reasoned allowlist entries and none for the onboarding page.
- A newly written `.env` now offers queue and object-store lines that reach `QueueConfig` and `FileStorageConfig`.
- The Kubernetes container variables are `APP_MINIO_ACCESS_KEY` and `APP_MINIO_SECRET_KEY`; the Secret keys did not move.

## Task Commits

1. **Task 1: guard and onboarding page** - `48ef2f75` (fix)
2. **Task 2: generated .env** - `f67ea332` (fix)
3. **Task 3: Kubernetes manifest** - `a0e389a0` (fix)

## RED evidence

### Task 1, harness with the new cases on the unchanged guard (6 of 73 failed)

```text
FAIL: expected exit 1 for: a name only tests/ reads is unread (got 0)
FAIL: expected exit 1 for: a name only crates/x/tests/ reads is unread (got 0)
FAIL: expected exit 1 for: a product read of APP_X_URL does not satisfy X_URL (got 0)
FAIL: output for 'an entry for a test-only name silences its file only' does not contain: UNREAD_ENV: docs/src/other.md:1: T_ONLY_URL
FAIL: output for 'the entry for a test-only name is not stale' contains: STALE_ALLOW
FAIL: expected exit 2 for: names read only under tests/ (got 0)
FAILED: 6 of 73 assertion(s) failed
```

The other new cases (testing guide silent, both `src/` and `tests/` silent, non-UTF-8 test file) passed before the change, as they describe behaviour that had to be kept.

### Task 1, stricter guard on the real tree, before the page edit (exit 1)

```text
UNREAD_ENV: docs/src/api-reference/wargraph-doc-schema.md:141: UPDATE_WARGRAPH_SCHEMA
UNREAD_ENV: docs/src/appendix/cli-onboarding.md:167: MINIO_ENDPOINT
UNREAD_ENV: docs/src/appendix/cli-onboarding.md:168: MINIO_ACCESS_KEY
UNREAD_ENV: docs/src/appendix/cli-onboarding.md:169: MINIO_SECRET_KEY
UNREAD_ENV: docs/src/deployment/cicd.md:218: RUSTFS_CONSOLE_ENABLE
UNREAD_ENV: docs/src/deployment/docker.md:428: RUSTFS_CONSOLE_ENABLE
UNREAD_ENV: docs/src/getting-started/configuration.md:282: OLLAMA_TEST_URL
UNREAD_ENV: docs/src/getting-started/configuration.md:291: OLLAMA_TEST_URL
UNREAD_ENV: docs/src/user-guides/eval-harness.md:58: UPDATE_EVAL_SCHEMA
UNREAD_ENV: docs/src/user-guides/memory-management.md:705: JENKINS_URL
UNREAD_ENV: docs/src/user-guides/memory-management.md:780: PALADIN_LOCAL_EMBEDDER_DIR
UNREAD_ENV: docs/src/user-guides/memory-management.md:781: PALADIN_LOCAL_ORT_PATH
FAIL: 12 use(s) of 10 unread name(s) in 7 docs file(s); 0 bad allowlist line(s); 0 stale entr(ies); 0 stale flat key(s)
```

This matches the planning-notes table exactly. Each of the nine legitimate uses was opened and its reader confirmed before an entry was added.

### Task 2, the two new tests on the unchanged template

```text
uncommented_object_store_and_queue_lines_reach_the_config ... FAILED
  assertion `left == right` failed: left: "unset", right: "localhost:9000"
unprefixed_commented_settings_are_labelled_as_setup_check_inputs ... FAILED
  REDIS_URL stands in a block that does not name setup-check
test result: FAILED. 2 passed; 2 failed
```

## Verification observed

| Task | Command | Result |
|------|---------|--------|
| 1 | `./tests/scripts/check-doc-env_test.sh` | exit 0, 73 assertions |
| 1 | `./scripts/check-doc-env.sh` | exit 0, 35 allowlist entries, no `STALE_ALLOW` |
| 1 | `shellcheck -S warning` on the guard and harness | exit 0 |
| 1 | line counts `APP_MINIO_` / `APP_REDIS_` / setup-check group | 3 / 2 / 2 |
| 2 | `cargo test -p paladin-ai --features cli --lib templates::env` | 4 passed |
| 2 | `cargo fmt --all --check`, `check-env-mutation.sh`, `check-changelogs.sh`, `check-doc-env.sh` | exit 0 |
| 2 | `cargo clippy -p paladin-ai --features cli --all-targets -- -D warnings` | exit 0 |
| 2 | `make api-surface` | exit 0, surface unchanged, `.project/current-exports.txt` untouched |
| 3 | yaml assertions and `make check-gates` | exit 0 |

## Merge-mode defects (Task 2 step 4)

All three points were confirmed by a throwaway test, which was then removed: (a) an existing `ZAI_API_KEY` is not written back, (b) the existing file's comments are dropped, (c) none of the commented queue, object-store or setup-check lines is written. Filed as `.planning/todos/pending/2026-12-27-onboarding-merge-drops-other-provider-keys.md` (area `cli`, severity `major`). Not fixed here. The onboarding page's "Merge Strategy" list still says comments are maintained where possible; the todo records that this is false.

## Not fixed (recorded)

- **Sanctum variables:** no shipped binary calls `Settings::get_sanctum_config`. A search finds callers only in `examples/sanctum_configuration.rs`, `benches/config_benchmarks.rs` and a unit test in `src/config/settings.rs`, so the documented `APP_SANCTUM_*` variables act only on an application that calls it.
- **Kubernetes:** `k8s/deployment.yaml` runs a placeholder command, so nothing consumes the variables yet, and it sets no `APP_MINIO_ENDPOINT`. No `Settings` field is named or aliased `minio` (the field is `file_storage`), so the `minio:` section of `k8s/configmap.yaml` is not read.
- **Kubernetes, same defect class, found during Task 3:** the deployment passes `REDIS_PASSWORD`, while the application reads `APP_REDIS_PASSWORD` (`src/config/queue.rs`). It also sets no `APP_REDIS_HOST`. This plan covered object-store names only, so neither was changed.
- **Unprefixed names outside `docs/src`:** `.devcontainer/README.md`, `QUICKSTART.md` and `CI-CD.md` show `MINIO_*`. The guard does not scan them. The compose file exports these names for the tests, as the plan says; I did not check how the three pages present them.

## For later plans (files left alone)

- `docs/src/deployment/cicd.md` line 61 describes the guard as naming "only environment variables some code reads". A test read no longer counts, except in the testing guide.
- `.planning/codebase/TESTING.md` line 287 says the guard fails on a name "nothing reads". Same drift.
- The two remaining limits of the guard (inline test modules and `tests.rs` or `*_tests.rs` files under `src/`; a name offered for a purpose its reader does not serve) are in the script header and are for `CONCERNS.md` in plan 70-14.

## Decisions Made

Listed under `key-decisions` in the frontmatter.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Vector-store sentence on the onboarding page says who reads the variables**
- **Found during:** Task 1
- **Issue:** The plan's wording ("the vector store is set in the `sanctum` section or with the `APP_SANCTUM_*` variables") would suggest that the shipped binaries act on them, which the plan's own notes say they do not.
- **Fix:** The sentence adds "which an application reads through its own `Settings`".
- **Files modified:** `docs/src/appendix/cli-onboarding.md`
- **Committed in:** `48ef2f75`

---

**Total deviations:** 1 auto-fixed (wording accuracy).
**Impact on plan:** None on scope.

## TDD Gate Compliance

Tasks 1 and 2 are marked `tdd="true"`, but the plan asks for one `fix(70-12)` commit per task, so there is no separate `test(...)` commit. RED was run before the implementation in both tasks and is quoted above.

## Issues Encountered

`cargo fmt --all --check` failed once after the Task 2 GREEN step on two long lines in `env.rs`; `cargo fmt --all` rewrapped them and the full verify chain was run again.

## Not verified

- `mdbook` is not installed here, so no link check ran. The two new links (`cli-setup-check.md#environment` and `configuration.md#sanctum-long-term-vector-memory`) were checked against the heading text by eye only.
- The manifest was not applied to a cluster, and the CI `kubernetes-smoke` job was not run.
- The interactive `paladin-cli onboarding` wizard was not run; the tests call `EnvTemplate::generate`.
- No service was started against a real Redis or object store (no Docker socket).
- `cargo test` for the whole workspace and `make security` were not run; no dependency changed.

## User Setup Required

None. An operator with a `.env` from an earlier version has to rename the object-store lines by hand (noted in the CHANGELOG).

## Next Phase Readiness

Gap 1 of `70-VERIFICATION.md` is addressed. Plan 70-13 can run next on this tree.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-27*

## Self-Check: PASSED

The created files exist, and commits `48ef2f75`, `f67ea332` and `a0e389a0` are in the history. `DOCS-11` was not marked complete in `REQUIREMENTS.md`: the shared-ID gate (`requirements.ready-ids`) holds it until plan 70-14, which also declares it, has a SUMMARY.
