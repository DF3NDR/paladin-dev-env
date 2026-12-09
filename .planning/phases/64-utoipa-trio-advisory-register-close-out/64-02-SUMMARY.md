---
phase: 64-utoipa-trio-advisory-register-close-out
plan: 02
subsystem: infra
tags: [utoipa, utoipa-axum, utoipa-swagger-ui, zip, openapi, cargo-audit, cargo-deny, advisory-register]

requires:
  - phase: 59-security-register-governance
    provides: the machine-readable register, GATE-06 clause 4 and the six zip rows this plan retires
provides:
  - paladin-web on utoipa 6.0.0, utoipa-axum 0.3.0, utoipa-swagger-ui 10.0.2 in one commit (D05_SHA 44193313a2cdf4af80628c743222de3c1db893f1)
  - zip 9.4.1 locked; the six zip exception rows deleted from the register, deny.toml and .cargo/audit.toml
  - a hunk-by-hunk reviewed openapi.json diff (9 hunks, all reorder-only)
  - corrected provenance for the paste row (RUSTSEC-2024-0436)
affects: [64-06 MIGRATION.md, Phase 68 fastembed/tokenizers, make security, scripts/check-advisory-register.sh]

tech-stack:
  added: [utoipa 6.0.0, utoipa-gen 6.0.1, utoipa-axum 0.3.0, utoipa-swagger-ui 10.0.2, utoipa-swagger-ui-vendored 0.2.0, zip 9.4.1, nix 0.31.4, typed-path 0.13.0]
  patterns: [measure in the working tree, record a re-appliable patch plus reviewed hashes, restore, then land the reviewed patch in one commit (nothing red is ever committed)]

key-files:
  created:
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-compare-spec.py
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-SPEC-DIFF.md
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-trio.patch
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-NEGATIVE-RUNS.md
  modified:
    - crates/paladin-web/Cargo.toml
    - Cargo.lock
    - crates/paladin-web/openapi.json
    - SECURITY-EXCEPTIONS.md
    - deny.toml
    - .cargo/audit.toml

key-decisions:
  - "D-02 checkpoint not triggered: 0 of 9 hunks wire-visible"
  - "paste row kept (still locked through tokenizers/fastembed under paladin-llm local-embeddings); provenance corrected, review_date left at 2027-03-01, no Phase 68 note added"
  - "No Rust source edits were needed (D-06)"

patterns-established:
  - "Order-insensitive OpenAPI comparison (64-compare-spec.py) proven red on a planted type change before it is trusted green"

requirements-completed: [SEC-13, SEC-14]

coverage:
  - id: D1
    description: "utoipa 6 trio lands in one commit with the regenerated, reviewed openapi.json; frozen v0.9 golden byte-identical"
    requirement: "SEC-13"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-web (incl. --test openapi_golden_v0_9, --lib openapi_matches_committed_baseline)"
        status: pass
      - kind: other
        ref: "git diff --exit-code BASE_SHA D05_SHA -- crates/paladin-web/tests/fixtures/openapi-v0.9.0.json (exit 0)"
        status: pass
    human_judgment: false
  - id: D2
    description: "zip >= 9.0.5 locked and the six zip rows gone from the register, deny.toml and .cargo/audit.toml; guard green at 13/13/4"
    requirement: "SEC-14"
    verification:
      - kind: integration
        ref: "scripts/check-advisory-register.sh; tests/scripts/check-advisory-register_test.sh (27 assertions); make security"
        status: pass
    human_judgment: false

duration: ~1h
completed: 2026-12-08
status: complete
---

# Phase 64 Plan 02: utoipa 6 trio and zip exception retirement Summary

**paladin-web moved to utoipa 6 / utoipa-axum 0.3 / utoipa-swagger-ui 10 in one commit with a 9-hunk, all-reorder-only openapi.json diff, which moves zip to 9.4.1 and retires all six zip register rows (register now 13 / 13 / 4).**

## Performance

- **Duration:** about 1h
- **Completed:** 2026-12-08
- **Tasks:** 3 of 3 (Task 2 checkpoint not triggered)
- **Files modified:** 6 in the D-05 commit, 4 evidence files in the phase directory

## Accomplishments

- Task 1 (tracer) measured the whole change in the working tree: locked versions, zero Rust edits, regenerated spec, comparison output, raw diff, hunk table, `64-trio.patch` and three reviewed sha256 hashes, then restored the tree and committed only phase-directory evidence (`dd0cfea`).
- Task 3 re-applied the patch (all three hashes matched the reviewed ones), recorded the guard red run, deleted the six zip rows from all three files, corrected the paste row, fixed the register prose, ran every gate and landed the single D-05 commit (`4419331...`, full SHA `44193313a2cdf4af80628c743222de3c1db893f1`).
- `64-SPEC-DIFF.md` After-commit line now names D05_SHA (`226b46f`).

## Task Commits

| Task | Name | Commit |
|------|------|--------|
| 1 | Measure and classify the utoipa 6 openapi.json diff (tracer) | `dd0cfea` |
| 2 | D-02 owner checkpoint | not triggered, no commit |
| 3 | Land the trio, zip and register edits (D-05) | `44193313a2cdf4af80628c743222de3c1db893f1` |
| 3 | Record D05_SHA and the guard red run | `226b46f` |

BASE_SHA: `18bc815f1b15e0cbee755f0d9496ffb50e1389aa`.

## Locked versions

utoipa 5.5.0 to 6.0.0, utoipa-gen 5.5.0 to 6.0.1, utoipa-axum 0.2.0 to 0.3.0, utoipa-swagger-ui 9.0.2 to 10.0.2, utoipa-swagger-ui-vendored 0.1.2 to 0.2.0, zip 3.0.0 to 9.4.1 (one `zip` package). Added nix 0.31.4 and typed-path 0.13.0; removed arbitrary, derive_arbitrary, rust-embed, rust-embed-impl, rust-embed-utils. `cargo update` was run only for the three named crates. zip 9.9.0 exists but is outside this lock move.

## Items for the owner

1. **paste row (D-19).** `cargo tree --locked --workspace --all-features -e normal,build,dev -i paste` still shows `paste 1.0.15 (proc-macro)` via `tokenizers 0.23.2` via `fastembed 7.1.0` under `paladin-llm` (optional `local-embeddings`), so the row stays. The row's old text claimed utoipa-axum was the only parent and that Phase 64 deletes the row; both were false. I read D-19's "nothing is noted" as forbidding a Phase 68 scope note (ROADMAP Phase 68 criterion 5 already says the paste row is kept with tokenizers provenance) but not forbidding a factual correction of provenance that is wrong, so `path`, `why_present`, `why_not_fixable`, `scope`, `revisit_condition` and the deny.toml comment were corrected in the D-05 commit. No Phase 68 note and no ROADMAP.md edit were made.
2. **Hunk count against the research.** Measured 9 hunks, 27 insertions and 27 deletions, equal to the research's 9 / 54. Each moves `{"type": "null"}` from first to last inside a nullable `oneOf`: CreateScheduleRequest.webhook, ExecuteResponse.cost, ForkThreadRequest.webhook, PatchScheduleRequest.webhook, RunResponse.cost / submitted_by / webhook, ScheduleResponse.webhook, SubmitRunRequest.webhook. All 9 classed reorder-only.
3. **D-02 checkpoint.** Not fired. Literal line from 64-SPEC-DIFF.md: `Wire-visible hunks: 0 of 9`. D-02 checkpoint not triggered: 0 of 9 hunks wire-visible. No `D-02 owner decision:` line exists or was needed. The comparison printed `equal ignoring oneOf/anyOf order: True` (strict equality False), so every hunk is reorder-only by proof.
4. **paste review date.** The paste row keeps `review_date = "2027-03-01"`, a date chosen when the row was expected to be deleted in this phase. Re-examine it when Phase 68 lands fastembed / tokenizers; this plan left the date unchanged.

## Deviations from Plan

### Auto-fixed Issues

None - plan executed as written, with one interpretation to note.

**Tracer gate interpreted, not stopped on.** Auto mode is off in `.planning/config.json`, and the executor guide says an interactive run returns a `checkpoint:human-verify` right after a tracer. The orchestrator's instruction for this run was to follow the plan's own trigger rule, which says to continue to Task 3 without waiting when N is 0. I re-ran the tracer's `<verify>` after the commit (`git apply --check`, the comparison line, a clean code tree: all passed) and treated Task 2's `Wire-visible hunks: 0 of 9` evaluation as the early integration checkpoint. Flagging it so the owner can say if they wanted a stop after the tracer too.

## Verification (all on the D-05 tree)

- `./scripts/check-advisory-register.sh`: exit 0, `13 register row(s) checked against 13 deny.toml and 4 .cargo/audit.toml ignore entries`.
- `bash tests/scripts/check-advisory-register_test.sh`: 27 assertions passed.
- `make security`: `advisories ok, bans ok, licenses ok, sources ok` (with `advisory-not-detected` warnings for unrelated unmaintained-class ignores, which are not errors).
- `cargo test -p paladin-web`, `--test openapi_golden_v0_9` (9 passed) and `--lib openapi_matches_committed_baseline` pass; frozen v0.9 fixture identical between BASE_SHA and D05_SHA.
- `cargo check --locked --workspace --all-targets`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `make api-surface` (unchanged, 4331 items), `make check-workflow-suppressions`: all exit 0.
- D05_SHA lists exactly the six planned files; its parent still locks zip 3.0.0. No file deletions in the commit.
- Guard red run (b): six `CLAUSE4_PATCHED` lines, exit 1, recorded in `64-NEGATIVE-RUNS.md`. Comparison red run (a): `equal ignoring oneOf/anyOf order: False` plus a `DIFF value` line on a planted type change; green on identical copies.

## Known Stubs

None.

## Threat Flags

None. No new endpoints, auth paths or trust-boundary schema changes beyond the dependency moves already in the plan's threat model. Assumption A4 (CI openapi-generator-cli accepting the reordered `oneOf`) is not checked here and remains a CI-only item for the D-05 commit's CI run, as the plan states. SEC-13's edge-probe item stays an unresolved flagged assumption for the verifier.

## Notes

- `64-compare-spec.py` reports and exits 0 in every case; it is evidence, not a gate (D-04), so the red run is shown by its output lines.
- Disk was sufficient; no build artifacts were deleted.

## Self-Check: PASSED

All four phase-directory evidence files, the six code-tree files, `dd0cfea`, `44193313a2cdf4af80628c743222de3c1db893f1` and `226b46f` verified present.
