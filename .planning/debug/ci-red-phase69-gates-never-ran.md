---
status: diagnosed
trigger: "ci-red-phase69-gates-never-ran: On branch claude/inspiring-rubin-pf3kvg, .github/workflows/ci.yml is red (run 50213155349, commit 5dff849a; main's last run d7b3bcbb was green). The two new phase-69 CI steps (Check env mutation HYG-07, Check worker secrets HYG-04) never executed because an earlier step in the same Code Quality job fails. A second job, Docker Integration Tests, also fails."
created: 2026-12-22T19:00:00Z
updated: 2026-12-22T19:55:00Z
goal: find_root_cause_only
symptoms_prefilled: true
---

## Current Focus
<!-- OVERWRITE on each update - reflects NOW -->

hypothesis: |
  DIAGNOSED (goal: find_root_cause_only - no fix applied).
  (A) Two independent rustdoc defects from phase 69 fail "Check documentation (all features,
      -D warnings)"; the second is masked by the first.
  (B) tests/shipped_config_boot_test.rs (69-15) hard-requires three files the Docker test image
      does not carry.
test: n/a - diagnosis complete
expecting: n/a
next_action: Hand the diagnosis to the planner (plan-phase --gaps for G-69-3). Nothing was modified outside this file.
bug_class: Bohrbug (deterministic; both failures reproduce on every completed run since their introducing commits)
reasoning_checkpoint:
  hypothesis: |
    A: the all-features rustdoc step fails because 69-14 wrote an explicit link target for a name
       already in module scope (graph.rs:99, run.rs:191), and 69-06 removed the import that two doc
       links in paladin-server.rs (633, 694) relied on. B: the Docker job fails because the new test
       reads k8s/server/*.example and scripts/sdk-smoke/smoke-config.yml through CARGO_MANIFEST_DIR
       while the image is built from a COPY allowlist that omits k8s/ and scripts/, and .dockerignore
       drops k8s/ from the build context.
  confirming_evidence:
    - "CI log 50213155349: 2 x `error: redundant explicit link target` at graph.rs:99:21 and run.rs:191:21, `could not document paladin-ai`."
    - "CI logs 49871045727 and 49887468787: the same step failed on `error: unresolved link to build_run_api_with_cadence` in src/bin/paladin-server.rs alone; the default-features step of 50213155349 still prints both as warnings at lines 633 and 694."
    - "Standalone rustdoc 1.97.1 repro reproduces the redundant-link lint for a pub item whose module imports the label, and its silence for private items and out-of-scope labels."
    - "CI log 50213155349 Docker job: 7/7 tests panic at tests/shipped_config_boot_test.rs:75:29 with ENOENT on k8s/server/secret.yaml.example; the Coverage job of the same run passes the same binary 7/7 on the full checkout."
    - "Same container run, entity_rename_guard prints `no [\"docs\", \"notes\", \"k8s\", \".github\"] directory in this build context (the Docker test image)`."
    - "docker/testserver/Dockerfile:84-94 (test stage COPY allowlist), .dockerignore:44 (`k8s/`), docker/docker-compose.test.yml:127-158 (no volumes)."
  falsification_test: |
    A: after changing only those 4 doc lines, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace
    --all-features --no-deps` still fails -> inventory incomplete. B: a container built from the
    current Dockerfile that does have /app/k8s/server/secret.yaml.example -> hypothesis wrong.
  fix_rationale: Not applied (diagnose only). See Resolution.fix for directions.
  blind_spots: |
    No all-features cargo doc was run locally (shared checkout, cost); the inventory rests on the CI
    logs plus a diff bounded by the last green branch run. paladin-doc-examples was not reached by
    the red all-features step (clean in the default-features step; its phase-69 diff adds no link).
    No Docker daemon: image contents are derived from the Dockerfile, .dockerignore and one in-container
    log line. Seven test targets sorted after shipped_config_boot_test (and the file-storage contract
    step) have not run in the container since 69-15; their phase-69 diffs add no repo-file reads.
  candidate_causes:
    - "A code: redundant explicit link target (69-14) - CONFIRMED"
    - "A code: dangling intra-doc link after an import was replaced (69-06) - CONFIRMED, masked"
    - "A config: default-features doc step cannot see warnings under CARGO_TERM_COLOR=always - CONFIRMED as a pre-existing gate hole, not the cause of the red run"
    - "A environment: toolchain drift - ELIMINATED (1.97.1 pinned in both runs)"
    - "B code: test panics on a missing file with no Docker-image handling - CONFIRMED"
    - "B config: image COPY allowlist and .dockerignore not extended for the new test - CONFIRMED"
    - "B environment: Docker/network flake - ELIMINATED (ENOENT, deterministic over 4 completed runs)"
    - "B data: wrong file content - ELIMINATED (7/7 pass on the host runner)"
  and_gate: |
    A: no. Each rustdoc defect fails the step on its own (shown separately by different runs); it is
    two sufficient causes, both must be fixed. B: yes, one mismatch with two sides - the test
    requires the files AND the image omits them; changing either side resolves it.
premise_correction: |
  The session title is wrong on one point. The two phase-69 gate steps DID run and were GREEN in
  run 50213155349. They live in the `cargo-deny` job ("License & Dependency Policy", ci.yml
  lines 213-222), not in `lint` ("Code Quality"). Only "Check public-API `# Examples` headings"
  was skipped in Code Quality.

## Symptoms
<!-- Written during gathering, then IMMUTABLE -->

expected: ci.yml runs on the branch and both new steps (Check env mutation, Check worker secrets) are green on the real tree.
actual: |
  Two independent failures, both look introduced by phase 69:
  (A) Code Quality job, step "Check documentation (all features, -D warnings)" fails with
      `error: redundant explicit link target` (rustdoc::redundant-explicit-links) on
      [`process_env`](crate::config::env_utils::process_env) at
      src/application/cli/commands/graph.rs:99 and src/application/cli/commands/run.rs:191;
      `could not document paladin-ai`. All later steps in the job are skipped, including the two
      new gate steps (ci.yml ~lines 205-223).
  (B) Docker Integration Tests job, step "Run integration tests in Docker": all 7 tests in
      tests/shipped_config_boot_test.rs (added in plan 69-15, commit 2b3aa3e8) panic at
      tests/shipped_config_boot_test.rs:75 with "k8s/server/secret.yaml.example should be
      readable: No such file or directory (os error 2)". The file exists in the repo.
errors: |
  error: redundant explicit link target  (rustdoc::redundant-explicit-links)
  could not document `paladin-ai`
  k8s/server/secret.yaml.example should be readable: No such file or directory (os error 2)
reproduction: UAT test 3 of phase 69 - push the branch so ci.yml runs (run 50213155349, commit 5dff849a). Both gate scripts (./scripts/check-env-mutation.sh, ./scripts/check-worker-secrets.sh) exit 0 locally.
started: Discovered during UAT of phase 69; main's last ci.yml run (d7b3bcbb) was green before the phase.

## Eliminated
<!-- APPEND only - prevents re-investigating -->

- hypothesis: The two new phase-69 gate steps (HYG-07 check-env-mutation, HYG-04 check-worker-secrets) never executed because an earlier step in the same Code Quality job failed.
  evidence: |
    ci.yml places both steps in job `cargo-deny` ("License & Dependency Policy", lines 213-222), not
    in job `lint` ("Code Quality", lines 52-85). `gh run view 50213155349 --json jobs` shows
    License & Dependency Policy = success with step #17 "Check tests do not mutate the process
    environment (HYG-07)" = success and step #18 "Check worker pods mount no admin API keys (HYG-04)"
    = success. Job log: "STATUS: OK / OK: 844 file(s) scanned, 0 process-env mutation(s)
    (allowlisted: 2)" and "STATUS: OK / OK: 2 worker manifest(s) scanned, 0 finding(s)". The only
    step skipped in Code Quality was #9 "Check public-API `# Examples` headings".
  timestamp: 2026-12-22T19:10:00Z

- hypothesis: (A, environment) A floating `stable` toolchain bump made rustdoc stricter between the green and red runs.
  evidence: |
    rust-toolchain.toml pins 1.97.1 and overrides the action-installed stable; both the last green
    branch run (49619115660 @ e5905007) and the red run log "the toolchain '1.97.1-...' is currently
    in use (overridden by .../rust-toolchain.toml)". rust-toolchain.toml is unchanged in
    e5905007..HEAD. Same rustdoc in both runs.
  timestamp: 2026-12-22T19:25:00Z

- hypothesis: (A, completeness) Other pre-existing links of the same textual shape `[`X`](crate::path::X)` across the tree are also redundant and would fail next.
  evidence: |
    A whole-tree grep finds 853 doc lines of that shape, but the shape alone is not the defect: the
    lint fires only when the label resolves ON ITS OWN in the effective scope to the same item.
    Standalone repro (scratchpad, rustdoc 1.97.1) confirms: fires for a pub item whose module
    imports the name; silent for a private item, for a label not in scope, for a differing label.
    Pre-existing module docs such as src/infrastructure/web/run_api_wiring.rs:6 are silent because
    the `pub mod x;` declaration carries an outer `///` doc, which makes rustdoc resolve the whole
    module doc in the PARENT scope, where the bare label does not resolve. The tree was clean under
    the identical toolchain at e5905007, so only e5905007..HEAD can add instances.
  timestamp: 2026-12-22T19:30:00Z

## Evidence
<!-- APPEND only - facts discovered -->

- timestamp: 2026-12-22T19:05:00Z
  checked: Knowledge base (.planning/debug/knowledge-base.md absent; 3 resolved sessions grepped)
  found: No prior session about rustdoc links, .dockerignore or the Docker test image.
  implication: No known-pattern candidate; proceed normally. MemPalace not queried (not available in this session).

- timestamp: 2026-12-22T19:08:00Z
  checked: gh run view 50213155349 (push, 5dff849a) job and step conclusions
  found: |
    Exactly 2 failed jobs: Code Quality (step #8 "Check documentation (all features, -D warnings)")
    and Docker Integration Tests (step #7 "Run integration tests in Docker"). 6 jobs skipped
    (Docker Build, Publish Dry Run, Kubernetes Smoke Test, Example Muster, End-to-End Tests,
    Benchmark Regression Signal) - downstream `needs`. All other 31 jobs success.
  implication: Two independent failures; nothing else is red on this commit.

- timestamp: 2026-12-22T19:12:00Z
  checked: Code Quality job log, all-features doc step (ci.yml:82 `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`)
  found: |
    2 errors, both in lib `paladin` (package paladin-ai):
    `error: redundant explicit link target` at src/application/cli/commands/graph.rs:99:21 and
    src/application/cli/commands/run.rs:191:21, text
    [`process_env`](crate::config::env_utils::process_env); then `could not document paladin-ai`.
    Both files import the name at module level (graph.rs:25, run.rs:40
    `use crate::config::env_utils::{EnvLookup, EnvOverridable, process_env};`) and both documented
    items are `pub async fn` (graph.rs:131, run.rs:218), so the bare label resolves to the same item.
  implication: (A1) The explicit target is redundant; rustdoc's own suggestion is [`process_env`].

- timestamp: 2026-12-22T19:14:00Z
  checked: git blame of both lines; feature gating of the module
  found: |
    Both lines come from e6c0a072 "refactor(69-14): CLI export commands read an injected env
    (HYG-07)" (2026-12-16). `application::cli` is `#[cfg(feature = "cli")]` (src/application/mod.rs:57)
    and `cli` is not in `default`, so the default-features doc step never compiles these files.
  implication: Introduced by plan 69-14. Only the all-features sweep can see it, which is why step #7 was silent about it.

- timestamp: 2026-12-22T19:20:00Z
  checked: Branch CI history (gh run list) and the doc-step output of earlier red runs
  found: |
    Last green branch run: 49619115660 @ e5905007 (2026-12-15), all 13 workspace crates documented
    under all-features. Runs 49871045727 @ bab469b1 and 49887468787 @ c4882e66 (before 69-14 landed)
    failed the SAME step on a DIFFERENT defect:
      error: unresolved link to `build_run_api_with_cadence`
        --> src/bin/paladin-server.rs:614:41 and :675:7  ->  could not document `paladin-ai`
    From 49914467214 @ 5a26e83f onward the lib errors (graph.rs/run.rs) appear instead and the bin
    errors disappear from the all-features step, but the default-features step of every later run,
    including 50213155349, still prints
      warning: unresolved link to `build_run_api_with_cadence`
        --> src/bin/paladin-server.rs:633:41 and :694:7
      warning: `paladin-ai` (bin "paladin-server" doc) generated 2 warnings
  implication: |
    (A2) A second rustdoc defect is still in the tree and is only MASKED: the bin doc unit does not
    run once the lib doc unit of the same package fails. Fixing graph.rs/run.rs alone leaves the
    step red on paladin-server.rs.

- timestamp: 2026-12-22T19:22:00Z
  checked: src/bin/paladin-server.rs at HEAD vs e5905007; git log -S
  found: |
    At e5905007 the bin imported and called `build_run_api_with_cadence` (line 42, line 279). Commit
    2d6f87a7 "feat(69-06): worker role boots deny-all without http.auth (HYG-04, D-18)" replaced the
    import and the call with `build_run_api_for_role` (current lines 41-44) and left two intra-doc
    links [`build_run_api_with_cadence`] at current lines 633 and 694 (docs of `build_waypoint_store`
    and `thread_state_from_store`). The name now occurs nowhere else in the file, there is no glob
    import, so it resolves under no feature set. cargo documents bin targets with private items, so
    these private fns are linted.
  implication: Introduced by plan 69-06. Under `-D warnings` this is `rustdoc::broken_intra_doc_links` = hard error, as runs 49871045727/49887468787 already demonstrated.

- timestamp: 2026-12-22T19:26:00Z
  checked: Why the default-features step "Check documentation" (ci.yml:74) is green while printing 2 warnings
  found: |
    Step is `cargo doc --workspace --no-deps 2>&1 | tee /tmp/doc-output.txt && ! grep -q "warning:" /tmp/doc-output.txt`.
    Workflow env sets CARGO_TERM_COLOR: always (ci.yml:47). Raw log bytes:
      ESC[1mESC[33mwarningESC[0mESC[1m: unresolved link to ...
      ESC[1mESC[33mwarningESC[0m: `paladin-ai` (bin "paladin-server" doc) generated 2 warnings
    The literal `warning:` never occurs contiguously, so the grep cannot match.
  implication: |
    (A3, pre-existing, not phase 69) The default-features zero-warning bar in CI is vacuous under
    forced colour. It is not what turned CI red, but it is why the 69-06 dangling links showed as a
    green step. Makefile `doc-check` (line 515) uses the same grep; it is only effective when cargo
    is not forced to colour.

- timestamp: 2026-12-22T19:28:00Z
  checked: Completeness of the rustdoc inventory for (A)
  found: |
    Red run 50213155349 all-features step: 12 of 13 workspace crates started documenting and 11
    finished clean; paladin-ai lib reported exactly 2 errors (rustdoc reports every lint hit of a
    crate in one pass); paladin-doc-examples was not reached, but the default-features step of the
    same run documented it clean and its only phase-69 change (orchestration.rs, 5 lines) adds no
    link. Diff-bounded inventory `git diff e5905007..HEAD -- '*.rs'` of added doc lines with an
    explicit link target: 19 lines; the label resolves on its own in exactly three:
    graph.rs:99, run.rs:191 (public, linted) and
    src/infrastructure/web/run_api_wiring.rs:1771
    [`AllowanceConfig::validate_against`](crate::config::treasurer::AllowanceConfig::validate_against)
    (AllowanceConfig imported at line 92). That third one sits on the private fn
    `allowance_targets_for_role` in a lib, so rustdoc strips it before link collection and does not
    lint it. The rest are `Self::method` / `Trait::method` / `std::str::FromStr` targets whose bare
    label is not in scope (not redundant).
  implication: Required rustdoc fix set = 4 lines in 3 files (graph.rs:99, run.rs:191, paladin-server.rs:633, :694). run_api_wiring.rs:1771 is a latent same-shape instance, optional.

- timestamp: 2026-12-22T19:29:00Z
  checked: Whether the local bar would have caught (A); plan summaries
  found: |
    `make doc-check` (Makefile:512-520, part of `make clean-code`) runs the identical all-features
    `-D warnings` command. 69-06-SUMMARY.md and 69-14-SUMMARY.md record no cargo doc / doc-check /
    clean-code run. The same lint class was already hit and fixed in phases 34/36 (ADR-0033),
    50-16 and 51-13/51-14.
  implication: Why not caught - the all-features rustdoc bar was not run before the 69-06 and 69-14 commits; recurring class.

- timestamp: 2026-12-22T19:27:00Z
  checked: Shell behaviour of the ci.yml:74 expression against the exact byte shape from the CI log (scratchpad)
  found: With coloured input the expression exits 0 (step passes); with plain `warning: ...` input it exits 1 (step fails).
  implication: Confirms A3 by experiment.

- timestamp: 2026-12-22T19:35:00Z
  checked: ci.yml docker-integration job (826-881), docker/docker-compose.test.yml, docker/testserver/Dockerfile, .dockerignore
  found: |
    Job builds service `integration-tests` (compose 127-158): build context `..` (repo root),
    dockerfile docker/testserver/Dockerfile, target `test`, NO volumes, command
    `cargo test --features integration-tests -- --test-threads=1 --nocapture`.
    Test stage (Dockerfile 73-99), WORKDIR /app, copies an allowlist only:
      COPY Cargo.toml Cargo.lock ./ ; COPY src ; COPY crates ; COPY benches ; COPY tests ;
      COPY config.test.yml config.example.yml ./
    Neither `k8s/` nor `scripts/` is copied. .dockerignore:44 is `k8s/`, so that directory is not
    even in the build context. No .dockerignore rule touches `scripts/` or `tests/fixtures/`.
    Phase 69 changed none of these three files.
  implication: The container sees a partial tree by design; anything outside the allowlist is absent at /app.

- timestamp: 2026-12-22T19:38:00Z
  checked: Every path tests/shipped_config_boot_test.rs reads (rows at lines 94, 99, 104, 109, 114; anchored at env!("CARGO_MANIFEST_DIR") = /app in the image)
  found: |
    config.example.yml                                   present (Dockerfile:94)
    k8s/server/secret.yaml.example                       ABSENT  (.dockerignore:44 + not in COPY list)  <- observed panic
    k8s/server/worker-secret.yaml.example                ABSENT  (same)                                 <- masked
    scripts/sdk-smoke/smoke-config.yml                   ABSENT  (not in COPY list)                     <- masked
    tests/fixtures/config/config.example.full.yml        present (COPY tests)
    All five are tracked in git. `shipped_configs()` builds the table eagerly and `read()` panics
    (line 75), and all 7 tests call it first, so all 7 die on the first absent row. The test has no
    `[[test]]` entry and no required-features (auto-discovered), so the container's plain
    `cargo test` runs it.
  implication: Three files are missing, not one; fixing only the reported file moves the panic to the next row.

- timestamp: 2026-12-22T19:40:00Z
  checked: Docker job log of 50213155349 and the same test on host-runner jobs
  found: |
    Container: `Running tests/shipped_config_boot_test.rs` -> 0 passed; 7 failed, every panic
    `k8s/server/secret.yaml.example should be readable: No such file or directory (os error 2)` at
    tests/shipped_config_boot_test.rs:75:29; `error: test failed, to rerun pass --test
    shipped_config_boot_test`; exit 101. Same container run, tests/entity_rename_guard.rs prints
    `rule 5: schema check skipped, no ["docs", "notes", "k8s", ".github"] directory in this build
    context (the Docker test image)`. Coverage job (full checkout) of the same run:
    `Running tests/shipped_config_boot_test.rs ... test result: ok. 7 passed`.
  implication: The test is correct on a full checkout; it fails only where the tree is the Docker image. Direct in-container proof that /app has no k8s/.

- timestamp: 2026-12-22T19:44:00Z
  checked: What the fail-fast hid in the container; existing precedent for this class
  found: |
    cargo test stops at the first failing test binary. Not run in the container since 69-15:
    subgraph_formation_in_campaign, system_log_integration, treasurer_vocabulary_guard, unit,
    war_engine_tracer, waypoint_retention_fault_injection, web_server_e2e, the doctests, and the
    following workflow step "Run file storage contract suite in Docker" (skipped). Phase-69 diffs of
    those targets add no repo-file reads.
    Precedent: tests/entity_rename_guard.rs:188-190, 642-666 (`DOCKER_EXCLUDED_DIRS =
    ["docs","notes","k8s",".github"]`, `is_docker_build_context`, skip with a printed notice only
    when NONE of those directories exist) and crates/paladin-llm/src/registry/mod.rs:2941, 3505.
    Plan 69-15 (PLAN and SUMMARY) never mentions the Docker test image.
  implication: |
    Recurring class with an established in-repo answer. Coupling to note for the fix: if the image
    gains a `k8s/` directory, entity_rename_guard's `is_docker_build_context` turns false and its
    rule 5 then demands docs/schemas/wargraph-doc.schema.json, which the image lacks - that guard
    would start failing in the container.

## Resolution
<!-- OVERWRITE as understanding evolves -->

root_cause: |
  (A1) src/application/cli/commands/graph.rs:99 and src/application/cli/commands/run.rs:191 link
       [`process_env`](crate::config::env_utils::process_env) from the docs of public functions in
       modules that import `process_env` (graph.rs:25, run.rs:40). The bare label resolves to the
       same item, so rustdoc raises rustdoc::redundant_explicit_links, an error under
       RUSTDOCFLAGS="-D warnings". Introduced by e6c0a072 (plan 69-14). Seen only by the
       all-features step because `application::cli` is behind the non-default `cli` feature.;
  (A2) src/bin/paladin-server.rs:633 and :694 carry [`build_run_api_with_cadence`] intra-doc links,
       but 2d6f87a7 (plan 69-06) replaced that import and call with `build_run_api_for_role`. The
       name is no longer in scope: rustdoc::broken_intra_doc_links, an error under -D warnings.
       Masked in the current log because the bin doc unit does not run after the lib doc unit of the
       same package fails; it failed the same step on its own in runs 49871045727 and 49887468787.;
  (B)  tests/shipped_config_boot_test.rs (2b3aa3e8, plan 69-15) reads five repo files through
       CARGO_MANIFEST_DIR with a panicking read. The Docker test image (docker/testserver/Dockerfile
       test stage, COPY allowlist at 84-94; .dockerignore:44 `k8s/`; no volumes in
       docker/docker-compose.test.yml) carries two of them. k8s/server/secret.yaml.example,
       k8s/server/worker-secret.yaml.example and scripts/sdk-smoke/smoke-config.yml are absent, so
       all 7 tests panic on the first absent row.
  Not a cause: the two phase-69 gate steps ran and passed (License & Dependency Policy #17, #18).
  Contributing gate hole, pre-existing (A3): ci.yml:74 greps for a contiguous `warning:` that
  CARGO_TERM_COLOR=always (ci.yml:47) never produces, so the default-features doc step cannot fail.
fix: |
  NOT APPLIED (find_root_cause_only). Directions:
  (A) graph.rs:99, run.rs:191 -> plain [`process_env`]. paladin-server.rs:633, :694 -> point at the
      function now used ([`build_run_api_for_role`], imported at line 42) or de-link to backticks.
      Optional: run_api_wiring.rs:1771 same redundant shape on a private fn (not linted today).
      Owner decision: make ci.yml:74 effective (A3) - only after A2 is fixed, or it goes red.
  (B) Option 1, test side (precedent entity_rename_guard): tolerate the Docker-image tree shape in
      tests/shipped_config_boot_test.rs with a printed notice; a full checkout missing a file must
      still fail. Option 2, image side: .dockerignore exceptions for the two k8s example files,
      COPY the three files in the Dockerfile test stage, AND drop "k8s" from DOCKER_EXCLUDED_DIRS in
      tests/entity_rename_guard.rs (with its docs and control test), or that guard breaks.
verification: Not applicable (diagnose only). Verify (A) with `make doc-check`; (B) only by the Docker Integration Tests job (no daemon here).
files_changed: []
