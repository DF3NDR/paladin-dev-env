---
phase: 68-local-embeddings-pr-68
plan: 09
subsystem: release-closeout
tags: [embedding, local-embeddings, evidence, changelog, phase-gate, runbook, human-gate]
status: complete

requires:
  - phase: 68-local-embeddings-pr-68
    provides: "68-01..68-08 (Embedding::new, feature scope, typed errors, coverage tripwire, truncated flag, runtime re-pin, token count, setup recipe)"
provides:
  - "68-EMBED01-EVIDENCE.md: six dated re-run checks closing EMBED-01 on the merged tree (D-11)"
  - "EMBED-01 / ROADMAP Phase 68 criterion 1 / 68-CONTEXT domain reworded to the merged reality"
  - "Finished local-embeddings bullets in CHANGELOG.md and crates/paladin-llm/CHANGELOG.md"
  - "Whole-phase automated gate recorded green on the final tree"
  - "68-HUMAN-RUNBOOK.md: the EMBED-10 procedure and the 68-HUMAN-EVIDENCE.md field list"
affects: [phase-68-verification]

key-files:
  created:
    - .planning/phases/68-local-embeddings-pr-68/68-EMBED01-EVIDENCE.md
    - .planning/phases/68-local-embeddings-pr-68/68-HUMAN-RUNBOOK.md
  modified:
    - .planning/REQUIREMENTS.md
    - .planning/ROADMAP.md
    - .planning/phases/68-local-embeddings-pr-68/68-CONTEXT.md
    - CHANGELOG.md
    - crates/paladin-llm/CHANGELOG.md
    - crates/paladin-ports/src/output/spend_scope.rs

key-decisions:
  - "EMBED-01 is settled by recorded re-run checks, not by a rebase; how the lock was resolved at merge time is labelled inference, the present consistency is measured"
  - "The path-dependency scan exempts version-less dev-dependency path entries (three, deliberate, predate Phase 68, gated by check-publish-order) and reports them separately"
  - "EMBED-04, EMBED-05, EMBED-10 and EMBED-02 stay Pending: they rest on the real-weights run, which only a person can do"

requirements-completed: [EMBED-01, EMBED-08, EMBED-09]

duration: 25min
completed: 2026-12-15
---

# Phase 68 Plan 09: Phase close, EMBED-01 evidence, changelogs, gate and human runbook Summary

EMBED-01 is closed on six dated re-run checks of the merged tree (`b5e7eb8` is an ancestor of HEAD, `cargo metadata --locked` is clean, 45 versioned path dependencies equal 0.11.1), the CHANGELOG bullets describe the finished feature, the whole automated phase gate is green, and a twelve-section runbook tells a person exactly how to produce `68-HUMAN-EVIDENCE.md` for EMBED-10.

Tracer gate pre-approved by user (Task 1 is the tracer; execution continued straight into Tasks 2 and 3 without a checkpoint).

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | EMBED-01 closed on re-run evidence; requirement, roadmap criterion and phase context reworded (D-11) | 5a3bb78 |
| 2a | Resolve six broken intra-doc links in the `spend_scope` module doc (gate fix, see Deviations) | dd945a7 |
| 2 | CHANGELOG entries describe the finished feature | 88d5abb |
| 3 | EMBED-10 real-weights runbook | 0eab921 |

## Phase gate

Run on the final tree (last code-affecting commit `dd945a7`, a documentation-only change; the cheap gates were re-run after it, see the second column).

| Command | Exit | Result |
|---------|------|--------|
| `cargo fmt --all --check` | 0 | clean (re-run after `dd945a7`: 0) |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | 0 | clean (re-run after `dd945a7`: 0) |
| `make doc-check` | 2, then 0 | first run failed on six pre-existing doc warnings (Deviations); after `dd945a7`: default-features zero warnings, all-features `-D warnings`, workspace doc tests all pass, "doc-check passed (ADR-0033)" |
| `cargo test --workspace --locked` | 0 | 67 `test result: ok` lines, 0 failed lines, 8405 passed, 232 ignored in total |
| `cargo test -p paladin-llm --features local-embeddings --locked` | 0 | lib `854 passed; 0 failed`; `local_embedding_deps` `1 passed`; `local_embedding_real` `0 passed; 0 failed; 5 ignored` (the real-weights tests) |
| `cargo test --test local_embeddings_feature_guard --locked` | 0 | `4 passed; 0 failed` |
| `make api-surface` | 0 | "API surface unchanged" (4346 items; re-run after `dd945a7`: 0) |
| `make security` | 0 | cargo-audit and cargo-deny: "advisories ok, bans ok, licenses ok, sources ok". The advisory database fetch worked, so the offline-equivalent rule was not needed. Warnings only (see below) |
| `make check-gates` | 0 | all gate scripts OK (re-run after `dd945a7`: 0) |
| `./scripts/check-semver.sh --package paladin-ports` | 0 | `219 checks: 219 pass, 35 skip`; 0 failures against 0.11.1 (re-run after `dd945a7`: 0) |
| `grep -rn 'refused by another' docs crates --include=*.md --include=*.rs` | 1 (no match) | no output |

`make security` warnings, not failures: cargo-deny printed the six `advisory-not-detected` warnings carried from plan 68-02 (the `deny.toml` ignore entries RUSTSEC-2025-0057, -2025-0119, -2025-0134, -2024-0436, -2026-0249 and -2024-0449, all unmaintained-class). They reproduce on this tree, so they are not a one-off; cargo-audit still lists the same crates (including `paste`) as allowed unmaintained warnings. Cause is not established (possibly cargo-deny 0.22.3 scoping of unmaintained advisories); recorded as an optional runbook re-check on a host with a current database. Also unchanged and pre-existing: `warning[yanked]` for `pin-project-lite 0.2.17` (`Cargo.lock` is untouched by Phase 68) and the usual duplicate/wildcard warnings.

Not run: nothing in the plan's gate list was skipped. Redis, RustFS and `cargo-llvm-cov` are absent here, so no coverage figure was measured; that is a human-gate item (below). `cargo test --workspace` needed no service (FA-68-09-c held).

## EMBED-01 evidence (summary)

Full verbatim output is in `68-EMBED01-EVIDENCE.md`.

- (a) `b5e7eb8` is an ancestor of HEAD, two parents (`6d5d5dc`, `3a06dfe`), merged 2026-12-03. `gh pr view` was refused (GraphQL not available in this session), so PR state rests on git history.
- (b) `cargo metadata --locked --offline --all-features`: exit 0.
- (c) 13 manifests, 48 path-dependency entries: 45 versioned and equal to 0.11.1, 3 version-less dev-dependency path entries (deliberate), 0 mismatches. `check-version-strings.sh` and `check-publish-order.sh` pass.
- (d) No conflict markers in `Cargo.lock`, `CHANGELOG.md`, `crates/paladin-llm/CHANGELOG.md`.
- (e) `fastembed 7.1.0`, `ort 2.0.0-rc.13`, `ort-sys 2.0.0-rc.13`, `tokenizers 0.23.2`, `paste 1.0.15`.
- (f) No commit with `(68-` in its subject touches `Cargo.lock` (the locked package set is unchanged by this phase).

## Human gate

EMBED-10 waits on `68-HUMAN-EVIDENCE.md`, which this plan did not create and the executor must not create (D-09, T-68-20). `68-HUMAN-RUNBOOK.md` gives a person on a networked Linux x86_64 host eleven numbered steps: provisioning by the recipe with recorded sizes and digests, host facts, an empty CI-variable check, the guard refusal with the variable unset, the five ignored tests, token counts against the reference `tokenizers` count, cosine similarity against `sentence-transformers` at revision `5c38ec7c...`, the outbound-connection check over the 150-second hold (plus an optional control), the telemetry strings in the library, the phase PR's `Coverage` `Lines:` figure against the 82 % floor, and the evidence-file layout. Nothing in this repository claims any of it ran. The phase verification should report `human_needed` for EMBED-10 until the file exists.

The runbook also collects the unsettled items carried from earlier plans, so the one human run settles them together:

| Carried from | Item | Where in the runbook |
|--------------|------|----------------------|
| 68-04 | Real coverage figure from the PR's `Coverage` job (cargo-llvm-cov, Redis, RustFS absent here) | step 10 |
| 68-06 | Published GitHub release digest of the ONNX Runtime tarball could not be compared | step 1 |
| 68-07 | FA-68-07-b (512-token effective window) and FA-68-07-c (`a` is one bge-small token) | steps 5 and 6 |
| 68-08 | Hugging Face URL form and the five model-file size/sha256 pins unverified from the sandbox | step 1 |
| 68-02 | Six `advisory-not-detected` warnings under cargo-deny 0.22.3 | optional note |

Requirements left Pending on purpose: EMBED-02 (offline embedding on real weights), EMBED-04 (recipe confirmed by the real run), EMBED-05 (real token counts), EMBED-10 (the human run). Marked complete by this plan's evidence: EMBED-01 (evidence file), EMBED-08 (`make security` green, `paste` row and pin comment from 68-02), EMBED-09 (clippy `--all-features` and `cargo doc -D warnings` green; `feature-flags.md`, `installation.md`, the `paladin-llm` feature table, the crate README and the crate map list the feature, from 68-03).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Six unresolved intra-doc links failed `make doc-check`**
- **Found during:** Task 2 (phase gate)
- **Issue:** The default-features zero-warning bar failed with six `unresolved link` warnings in the `//!` module doc of `crates/paladin-ports/src/output/spend_scope.rs` (`mark_send_in_flight`, `SendInFlight`, `SpendScope::sends_cut_in_flight`, `Transience::Permanent`, `cut_in_flight_failure`, `SpendScope::child_with_own_sends`). Not caused by Phase 68: the same six warnings reproduce on the commit before Phase 68 (`faa8b38`, extracted with `git archive` and built in a separate target directory), and the text was added by Phase 66 plan 66-19. The module doc is combined with the `///` on `pub mod spend_scope;`, which resolves bare names against the parent module.
- **Fix:** The links now carry their full `crate::output::spend_scope::...` path, as the crate's own lint comment prescribes; `Transience::Permanent` (a type of a higher layer) became a plain code span. Documentation only; `make api-surface` and `check-semver.sh` unchanged.
- **Files modified:** `crates/paladin-ports/src/output/spend_scope.rs`
- **Commit:** dd945a7
- **Why in scope:** the plan's gate may not be skipped and a red step blocks the done criterion; the owning phase (66) is closed.

**2. [Rule 1 - Bug in the plan's check] The path-dependency scan rejected three legitimate entries**
- **Found during:** Task 1
- **Issue:** The plan's scan treats a missing `version` as a mismatch. Three dev-dependency path entries (`paladin-battalion` to `paladin-storage` and `paladin-llm`, `paladin-llm` to `paladin-storage`) deliberately have no `version =` (plan 37.1-04: a versioned dev-dependency pointing forward in the publish order broke the v0.10.0 release); they predate Phase 68 and are gated by `check-publish-order.sh`.
- **Fix:** The scan exempts version-less `dev-dependencies` path entries and reports them on their own line; every entry that carries a version equals 0.11.1. The evidence file states the rule change and why.
- **Commit:** 5a3bb78

**3. [Environment] Disk full during the final re-runs**
- The volume reached 0 MB free during the post-fix re-run. Removed my own scratch `pre68` extraction and target and then `target/debug/incremental` (the permitted cleanup, 13 GB); no `cargo clean`. Re-ran clippy, `make api-surface`, `check-semver.sh`, `make check-gates` and `cargo fmt --check` afterwards, all exit 0.

### Plan wording kept as written
- The runbook has eleven numbered steps; the plan's optional `make deny` re-check is an unnumbered closing note, so the count matches the acceptance criterion.
- The `local-embeddings` bullets drop the old minimum-Rust-version reason for the pins and give the real one.

## Known Stubs

None.

## Threat Flags

None. T-68-20 mitigated: `68-HUMAN-EVIDENCE.md` does not exist (verified after Task 3). T-68-21 mitigated: the EMBED-01 evidence is verbatim re-run output and labels the merge-time resolution method as inference. T-68-22 mitigated: the runbook provisions only through the recipe's `sha256sum -c` manifest.

## Items for the orchestrator

- Phase not marked complete in ROADMAP or STATE, as instructed.
- Several helper commits (`gsd-tools query commit`) lack attribution trailers; cosmetic, no rewrite.
- `state.add-decision` entries recorded as "[Phase ?]" in STATE.md were fixed to "[Phase 68]" where present (see the state step).
- No push was performed.

## Self-Check: PASSED

- 68-EMBED01-EVIDENCE.md, 68-HUMAN-RUNBOOK.md present; 68-HUMAN-EVIDENCE.md absent
- Commits 5a3bb78, dd945a7, 88d5abb and 0eab921 exist
- Task verify commands for Tasks 1 and 3 pass; Task 2's `make doc-check`, clippy, feature tests, api-surface, check-gates and semver pass on the final tree
