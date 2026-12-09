# Phase 64: utoipa Trio & Advisory Register Close-Out - Research

**Researched:** 2026-12-08
**Domain:** Rust dependency-major migration (`utoipa` 5 -> 6 family), RustSec / cargo-deny / cargo-audit advisory governance, `croner` + `jiff` cron replacement spike
**Confidence:** HIGH for the utoipa trio, `zip`, the lockfile bumps, the gate wiring and the `paste` re-measurement (all reproduced in a throwaway `git worktree`). MEDIUM-HIGH for the SEC-16 prediction (DST differences measured; the D-09 verdict rests on a live GitHub issue that can change). LOW for OSV alert 23 (not identifiable from this sandbox).

**Evidence convention.** Every figure below is tagged `[MEASURED]` (a command was run in the throwaway worktree or a scratch crate under `/tmp/claude-0/s/636508510412/scratchpad/`; the project tree was never modified), `[CITED: url]` (read from a named source) or `[ASSUMED]` (not verified here). The repo was left unmodified: `git worktree remove` was run and `git status --short` shows only this file. The trial patch, the raw OpenAPI before/after, the order-insensitive comparison script and the DST probe (source and full output) are kept at `/tmp/claude-0/s/636508510412/scratchpad/evidence/` for the planner to copy into `64-SPEC-DIFF.md` and the spike evidence (they are in the scratchpad, which a reboot can clear).

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

The IDs below are Phase 64's own. Phase 59 decisions are cited as "59 D-NN" and ADR-0065 decisions
as "ADR-0065 decision N".

#### Carried forward (locked earlier, not re-decided)
- `chrono` stays on 0.4.x under a governed unmaintained-crate exception with three event triggers
  and a dated review (59 D-02, 59 D-20, ADR-0065 decisions 1 and 2).
- The `croner` 5 + `jiff` spike is one plan, one session, hard stop, with no second attempt in
  v0.12.0. Falling back to the governed exception is a valid outcome (59 D-21, ADR-0065 decision 3).
- The spike's pass bar is ADR-0065 decision 4: `chrono-tz` leaves `Cargo.lock`, `clippy -D warnings`
  is clean, the existing `cron.rs` tests pass unchanged, DST and unknown-timezone cases map to the
  same typed `CronParseError` variants, and no public signature changes.
- House rules: every guard change is proven red on a planted defect before it is shown green, and
  guards are offline (59 D-04). `review_date` is a plain ISO date and nothing else (59 D-13).
- A register row is deleted by the commit that moves the lock (59 D-12).
- The `rmcp` `MIGRATION.md` row was written in Phase 60 and the `from_pool` row in Phase 63. This
  phase writes the `utoipa` rows and checks completeness.
- Research disagreements on `paste` and `event-listener` are settled by re-measuring in this tree;
  the compile trial outranks the changelog reading.

#### Spec-diff verdict rules (SEC-13)
- **D-01:** Every hunk of the measured `openapi.json` diff gets exactly one of three classes:
  `reorder-only` (array or key order changed, same members), `schema-shape-equivalent` (different
  JSON, same accepted and produced documents), or `wire-visible` (a consumer could observe it: a
  changed type, a renamed or dropped schema or field, a changed required list, a changed path,
  parameter or status code).
- **D-02:** `reorder-only` and `schema-shape-equivalent` hunks are accepted. Any `wire-visible` hunk
  stops the plan for the owner's decision before the regenerated baseline is committed. The planner
  writes this as a blocking checkpoint, not as a note in a summary.
- **D-03:** The review lives in `64-SPEC-DIFF.md` in the phase directory: the raw diff, one table
  row per hunk with its class and a one-line reason, and the before and after commit hashes. This
  follows the `63-CI-EVIDENCE.md` / `62-SEMVER-MEASUREMENT.md` evidence-file pattern.
- **D-04:** The classification is backed by a mechanical check. A one-off order-insensitive
  comparison of the old and new `openapi.json` (ignoring array order inside `oneOf` / `anyOf`) is
  run and its result recorded in `64-SPEC-DIFF.md`. If it reports no difference, every hunk is
  `reorder-only` by proof. If it reports a difference, those hunks are the ones to classify by
  hand. The comparison is evidence for this phase, not a standing gate.
- **D-05:** "In one change" means one commit: the `paladin-web` manifest, `Cargo.lock`, the
  regenerated `crates/paladin-web/openapi.json` and the six `zip` row deletions in all three
  mirrored files. No intermediate commit leaves the baseline test or the register guard red.
- **D-06:** The research figure (zero Rust source edits, 72 drifted lines) is a prediction. The
  diff measured in this tree is the evidence, and a different line count is not by itself a
  finding; only the class of each hunk matters.

#### chrono-tz spike proof bar (SEC-16)
- **D-07:** DST behaviour is pinned first. Before any dependency moves, a separate change adds
  tests to `cron.rs` on the current `croner` 2.2 + `chrono-tz` code recording what happens at a
  spring-forward gap, a fall-back overlap and in at least two zones, and commits them. The spike
  must then pass them unchanged. These tests stay in the tree whichever way the spike ends. Today
  `cron.rs` has 11 tests and none covers a DST gap or overlap.
- **D-08:** If the pinned DST tests show `croner` 5 + `jiff` giving a different answer from today,
  the spike pauses and the differing cases are shown to the owner, who chooses between accepting
  the new behaviour (with a `MIGRATION.md` §12.1 behavioural-change row) and falling back. This
  amends ADR-0065 decision 4, which would fall back without asking. The phase adds a dated
  amendment note to `.planning/decisions/0065-chrono-chrono-tz-disposition.md` recording the
  change and that the owner made it on 2026-12-08. Every other clause of decision 4 still falls
  back without asking, and the one-plan, one-session timebox is unchanged.
  — **Reversibility:** costly — accepting changed DST behaviour alters when persisted cron triggers
  fire for existing deployments; undoing it means reverting the dependency and re-adding
  `chrono-tz`.
- **D-09:** A passing spike is taken only if the locked `croner` is 5.0.1 or later and no open
  upstream issue touches timezone or next-occurrence logic. The planner checks the issue tracker
  and records what it found. If either condition fails, the phase falls back to the governed
  exception.
- **D-10:** Two `croner` majors in the lockfile after a successful spike are acceptable.
  `tokio-cron-scheduler` still pulls `croner` 2.2 and `chrono`. The condition is that `chrono-tz`
  itself leaves `Cargo.lock` and `cargo deny check bans` passes. The duplicate is recorded in the
  spike's summary.
- **D-11:** On fallback, the RUSTSEC-2026-0555 row is rewritten as a long-term governed exception
  with a stale-tzdata note (the bundled IANA database ages with no maintainer to refresh it), and
  the spike branch is dropped (ADR-0065 decision 4).

#### Unsound warnings and OSV alerts (SEC-17)
- **D-12:** Lockfile bumps are tried first for `event-listener` (RUSTSEC-2026-0221), `rustix`
  (RUSTSEC-2026-0486) and `scc` (RUSTSEC-2026-0205). A warning that a bump cannot clear gets a full
  `SECURITY-EXCEPTIONS.md` row (owner, `review_date`, compensating control, revisit condition)
  mirrored in `.cargo/audit.toml` and `deny.toml`, so the existing guard covers it. There is no
  lighter "known warnings" section.
- **D-13:** After the three are cleared or governed, the unsound class starts failing
  `make security`. The gate covers the unsound class only; yanked and notice-class warnings stay
  warnings. It is proven red on a planted case before it is shown green (59 D-04), and it lands
  after D-12 so it does not turn `main` red on a known warning. The owner chose this knowing it is
  a new gate beyond the letter of SEC-17. How it is wired (`cargo audit --deny unsound`, a
  `deny.toml` setting, or both, and the matching CI step) is the planner's choice, subject to
  `make check-workflow-suppressions` still passing.
- **D-14:** OSV alerts 23-25 are identified offline. The plan runs `osv-scanner` locally against
  `Cargo.lock` to map each id to a crate, including alert 23 (GHSA-7gcf-g7xr-8hxj), which has never
  been tied to a crate. Each is then fixed or governed in the repo.
- **D-15:** The owner closes the alerts on GitHub. The plan ends with a checklist of alert numbers
  for the owner to confirm closed or dismiss in the GitHub UI, and the owner's confirmation is
  recorded in the phase evidence. The agent token cannot read code-scanning alerts (HTTP 403,
  measured 2026-12-08), so this is a human-verify checkpoint.
- **D-16:** The `SECURITY-EXCEPTIONS.md` row is the governing record for an OSV alert that cannot
  be fixed by a bump. The GitHub dismissal comment points to that row. No `osv-scanner.toml` ignore
  file is added.

#### Close-out proof (SEC-19, SEC-20)
- **D-17:** SEC-19 completeness is shown by a one-off checked table in the phase evidence. It lists
  each of the four known cases (`from_pool` pools, `OpenApiRouter`, `utoipa::openapi::OpenApi`, the
  `rmcp` types on `MCPClient`) with the `MIGRATION.md` line that covers it, plus a fresh search of
  the public API for any other third-party type whose major moved in v0.12.0. No standing guard is
  written.
- **D-18:** "None of the seven interim exceptions remaining" is read per row: each of the seven ids
  added 2026-11-20 (`rmcp` -0457 and -0462, `libsqlite3-sys` -0459, `zip` -0545 and -0548, `chrono`
  -0543, `chrono-tz` -0555) is shown as either deleted or converted to a long-term governed
  exception, with the commit that did it. The `chrono` row counts as retired from interim status
  once it carries ADR-0065's event triggers and dated review. The same reading applies to
  `chrono-tz` if the spike falls back. No extra marker field is added to the rows.
- **D-19:** If re-measurement shows `paste` (RUSTSEC-2024-0436) has left `Cargo.lock`, its row is
  deleted in the same commit that removes the crate, and a note is added to the Phase 68 scope
  saying to restore it with `tokenizers` provenance. If `paste` is still locked, the row stays and
  nothing is noted.

### Claude's Discretion
- Plan count, wave layout and ordering, subject to: D-07's DST tests land before the spike; D-13's
  gate lands after D-12; the close-out evidence (D-17, D-18) is taken on the final lockfile.
- The tool used for D-04's order-insensitive comparison.
- The exact DST instants and zones pinned in D-07, beyond the stated minimum.
- The wiring of D-13's gate.
- Whether the `serial_test` lockfile bump named by the research rides with the D-12 bumps.

### Deferred Ideas (OUT OF SCOPE)
- A standing guard that fails when a public signature names a third-party crate whose major changed
  without a `MIGRATION.md` row. Not taken (D-17); it would be a new gate and is hard to make
  precise.
- Failing `make security` on yanked or notice-class `cargo-audit` warnings. Not taken (D-13 covers
  the unsound class only).
- An `osv-scanner.toml` ignore file as a fourth mirrored suppression surface. Not taken (D-16).
- A consumer-facing `MIGRATION.md` §12.6 note for a reorder-only spec change, and a before / after
  diff of the generated Python client. Not taken (D-03, D-04).
- Making the `osv-scanner` CI job blocking.

Out of scope (Phase boundary): moving the workspace off `chrono` (ADR-0065), the PR #68 `fastembed` / `ort` pins and the `tokenizers`-driven return of the `paste` row (Phase 68), and any new register guard beyond the unsound-warning gate decided in D-13.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| SEC-13 | `utoipa` 6, `utoipa-axum` 0.3, `utoipa-swagger-ui` 10 land together; `openapi.json` diff measured, classified hunk by hunk, committed reviewed; frozen v0.9 golden untouched | Measured: three manifest edits, zero Rust edits, 9 hunks / 54 diff lines, all `reorder-only` by the D-04 comparison; golden test green and fixture untouched (Findings 1) |
| SEC-14 | Locked `zip` >= 9.0.5 and all six `zip` rows deleted | `zip` locks at 9.4.1; guard clause 4 is red on exactly the six rows until they go, so deletion and lock move are one commit (Findings 2) |
| SEC-15 | `chrono` carried under a governed unmaintained exception mirrored in `deny.toml` | The row already carries the three ADR-0065 triggers and `review_date` 2027-06-30 and is mirrored in `deny.toml`; the phase supplies the evidence and the "no longer interim" reading (Findings 7) |
| SEC-16 | `chrono-tz` replaced via the timeboxed `croner` 5 + `jiff` spike, or carried under a governed exception with a stale-tzdata note | Probe: 12 of 33 cases differ; D-09 gate fails today (open upstream issue #70); predicted outcome is fallback (Findings 4) |
| SEC-17 | Unsound warnings cleared or governed; OSV alerts 23-25 each fixed or governed | Three bumps clear all three; two gate wirings measured; alert 23 is not identifiable from this sandbox (Findings 3, 5) |
| SEC-19 | Every dependency major in a public signature has a manual `MIGRATION.md` row | `from_pool` (2 rows) and the `rmcp` row exist; `OpenApiRouter` and `OpenApi` rows are missing and are written here; fresh sweep found no further case (Findings 6) |
| SEC-20 | `make security` and `check-advisory-register.sh` pass with none of the seven interim exceptions remaining | Measured green on the combined trial lock with 13 register rows; per-row disposition table drafted (Findings 7) |
</phase_requirements>

## Summary

The phase is mostly mechanical on the dependency side and genuinely uncertain on the cron side. Everything on the `utoipa` / `zip` / unsound-warning side was reproduced end to end in a throwaway worktree: the three manifest edits compile with **zero Rust source edits** (`cargo check --locked --workspace --all-targets` exit 0; `cargo clippy -p paladin-web --all-targets -- -D warnings` clean; 334 + 5 + 9 + 3 `paladin-web` tests green after regeneration), `zip` locks at 9.4.1, the regenerated `openapi.json` differs by **9 hunks / 54 lines**, and the order-insensitive comparison proves all nine are array-order-only. The register guard is red on exactly the six `zip` rows the moment the lock moves, which is why D-05's single commit is not optional.

Four predictions were corrected by measurement. (1) The spec diff is 54 lines, not 72 (D-06: only the class matters). (2) **`paste` stays locked**: `tokenizers 0.23.2` (via `fastembed 7.1.0`, the `local-embeddings` feature that is already in this tree's manifest and lock) keeps it, so D-19 resolves to "row stays", but the row's prose (path, why_present, why_not_fixable, review_date, revisit_condition all name `utoipa-axum` and "Phase 64 deletes this row") becomes false and must be rewritten in the D-05 commit. (3) `event-listener` does stay at 5.4.1 after the `sqlx` move (the trial was right) but `cargo update -p event-listener` takes it to 5.4.2; with `rustix` 1.1.6 and `serial_test` 3.5.0 (which drops `scc`, `sdd` and `concurrent-queue`) **all three unsound warnings clear by lockfile bump alone, so D-12 needs no new register rows**. (4) The SEC-16 spike is **very likely to end in the fallback**: the D-09 gate fails today because `croner-rust` issue #70, "Opt-in 2.x DST behaviour for interval jobs (for migrating from 2.2)", is open and is exactly this migration's problem, and the probe shows `croner` 5.0.1 + `jiff` differs from today's behaviour in 12 of 33 cases (DST overlap for wildcard and list schedules, long-gap zones, and stricter parsing of stored expressions). The fix for the DST part exists on upstream `HEAD` (`FixedTimeRule::All`, unreleased, targeted for 5.0.2) and was shown to restore the three overlap cases; it is the right revisit trigger for the fallback row.

One D-14 premise does not hold in this environment: `osv-scanner` is not installed and `api.osv.dev` is blocked by the egress proxy (403), GHSA-7gcf-g7xr-8hxj is not in the RustSec advisory database, the GitHub advisory API is closed to this session and the CI job log prints only "Scanned 719 packages ... Exit code: 1" (SARIF goes to a file that is not kept as an artifact). Alert 23 therefore cannot be mapped to a crate by the agent here. The plan needs a fallback for that one id: run `osv-scanner` on a machine with network, or have the owner read the package name off alert 23 in the GitHub UI as part of the D-15 human-verify step.

**Primary recommendation:** Land the utoipa trio + `zip` + six row deletions + regenerated `openapi.json` in one commit (the measured diff is reorder-only, so no D-02 stop is expected); do the three-crate lockfile bump and then the `[output] deny = ["unsound"]` gate as separate later commits; commit the D-07 DST pin tests first on the current `croner` 2.2 code; run the spike as a short, gated plan that checks D-09 first and, on the evidence above, writes the governed `chrono-tz` fallback row with `FixedTimeRule::All` / `croner` >= 5.0.2 as its revisit trigger.

## Architectural Responsibility Map

This phase has no request-path tiers; the "tiers" are the artefacts that must stay in agreement.

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| OpenAPI spec generation (`utoipa` derive + `OpenApiRouter`) | API / Backend (`paladin-web`) | CI (client generation job) | The spec is derived from handlers; the committed `openapi.json` is a published contract checked by the baseline test and the frozen v0.9 golden |
| Swagger UI bundle (`utoipa-swagger-ui` `vendored`) | API / Backend (`paladin-web`, build script) | — | `zip` is a build-dependency only; no shipped binary links it |
| Advisory suppression governance | Repo governance files (`SECURITY-EXCEPTIONS.md` + `deny.toml` + `.cargo/audit.toml`) | `scripts/check-advisory-register.sh` + `Cargo.lock` | The register is authoritative; the two TOMLs are mechanical mirrors; the guard asserts agreement and lock liveness |
| Unsound-warning gate | Tool config (`.cargo/audit.toml` / `deny.toml`) | CI jobs `Security Audit` and `License & Dependency Policy` | Required checks read these files; no workflow edit is needed for either wiring |
| Cron schedule evaluation (`RunCron::next_after`) | Database / Storage crate (`paladin-storage`, one file) | Application layer (`schedule/service.rs`, `admin.rs`) | The spike's blast radius is `cron.rs`; callers see only `CronParseError` |
| Consumer-facing migration record | Docs (`MIGRATION.md` §12.2 / §12.3, `CHANGELOG.md`) | `scripts/check-migration-allowlist.sh` (reads `Y` rows only) | Dependency majors in public signatures are invisible to semver tooling, so the rows are manual |

## Standard Stack

### Core (versions measured in the trial lock, 2026-12-08)

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `utoipa` | 5.5.0 -> **6.0.0** (`utoipa-gen` 6.0.1) | OpenAPI derive + `openapi::OpenApi` | Required by the other two; feature set `axum_extras`, `chrono`, `uuid` unchanged [MEASURED: compiled, 0 source edits] |
| `utoipa-axum` | 0.2.0 -> **0.3.0** | `OpenApiRouter`, `routes!` | 0.2.0 requires `utoipa ^5`; 0.3.0 uses `pastey` instead of `paste` [MEASURED: lock] |
| `utoipa-swagger-ui` | 9.0.2 -> **10.0.2** (`utoipa-swagger-ui-vendored` 0.1.2 -> 0.2.0) | Swagger UI, `axum` + `vendored` features | 10.0.2 build-depends `zip = "9.0"` [MEASURED: registry Cargo.toml + lock] |
| `zip` | 3.0.0 -> **9.4.1** (new transitive `nix 0.31.4`, `typed-path 0.13.0`) | build-dependency of swagger-ui only | >= 9.0.5 retires all six rows [MEASURED: guard] |
| `event-listener` | 5.4.1 -> **5.4.2** | transitive of `sqlx-core` | patched for RUSTSEC-2026-0221 [MEASURED] |
| `rustix` | 1.1.4 -> **1.1.6** | transitive of `tempfile`, `crossterm` | patched for RUSTSEC-2026-0486 [MEASURED] |
| `serial_test` | 3.4.0 -> **3.5.0** (drops `scc`, `sdd`, `concurrent-queue`) | dev-dependency | manifest `"3.2.0"` already admits 3.5.0; no manifest edit [MEASURED] |

### Supporting / only if the SEC-16 spike is taken (predicted: it will not be)

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `croner` | 5.0.1 (latest on the sparse index 2026-12-08; 5.0.2 not published) | cron evaluation with `jiff` | Only if D-09 passes. Features `["std", "jiff"]`, `default-features = false` |
| `jiff` | 1.1.0 (already locked, via `rmcp` 3.12) | `ZonedDateTime` / IANA zones | Add `tzdb-bundle-always` (see Pitfall 5) |
| `jiff-tzdb` | 1.0.0 (new transitive) | bundled IANA database | Needed so Linux does not depend on `/usr/share/zoneinfo` |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `[output] deny = ["unsound"]` in `.cargo/audit.toml` | `cargo audit --deny unsound` in `Makefile` + `ci.yml` | CLI form needs two edits and one more `cargo audit` token on a line the workflow guard counts; the config form needs none and is read by both `make audit` and CI |
| `unsound = "all"` in `deny.toml` `[advisories]` | audit-side gate only | cargo-deny's default scope for the unsound class is the workspace only (measured: the three transitive warnings were not failing), so `deny.toml` needs the explicit `"all"` to cover transitive crates |
| `croner` 5.0.1 + `jiff` today | wait for `croner` >= 5.0.2 (`FixedTimeRule::All`) | The unreleased fix restores today's DST-overlap behaviour; taking 5.0.1 now would change when persisted schedules fire |

**Installation / lock moves (reproduced exactly):**
```bash
# crates/paladin-web/Cargo.toml: utoipa "5"->"6", utoipa-axum "0.2"->"0.3", utoipa-swagger-ui "9"->"10"
cargo update -p utoipa -p utoipa-axum -p utoipa-swagger-ui        # D-05 commit
cargo update -p rustix -p event-listener -p serial_test           # D-12 commit
UPDATE_OPENAPI=1 cargo test -p paladin-web --lib openapi_matches_committed_baseline -- --quiet   # = make openapi
```
**Version verification:** [MEASURED: crates.io sparse index, 2026-12-08] `utoipa` 6.0.0 (rust-version 1.88), `utoipa-axum` 0.3.0 (1.88), `utoipa-swagger-ui` 10.0.2 (1.88), `croner` 5.0.1 (1.85), `jiff` 1.1.0 (1.85), `event-listener` 5.4.2, `rustix` 1.1.6, `serial_test` 3.5.0, `pastey` 0.2.3, `chrono` 0.4.45 exists (optional bump, not required). The workspace MSRV is 1.94 so every new MSRV is below the floor. The resolver chose `zip` 9.4.1 although 9.9.0 exists (the `cargo update` note says "available: v9.9.0"); the requirement `^9.0` is satisfied either way and 9.4.1 is >= 9.0.5.

**Lock delta of the combined change** [MEASURED, 711 -> 705 packages]: removed `arbitrary`, `derive_arbitrary`, `concurrent-queue`, `rust-embed` (+ `-impl`, `-utils`), `scc`, `sdd`, `zip 3.0.0`, the old `utoipa*` and `serial_test*` versions, `event-listener 5.4.1`, `rustix 1.1.4`; added `nix 0.31.4`, `typed-path 0.13.0`, the new versions above. `cargo update -p rustix ...` also re-picked `windows-sys` edges in a few packages (0.61.2 -> 0.52.0/0.59.0 in dependency lists): cosmetic on Linux, but read `git diff Cargo.lock` before committing.

## Package Legitimacy Audit

Run with `node /workspace/.claude/gsd-core/bin/gsd-tools.cjs query package-legitimacy check --ecosystem crates ...` [MEASURED]. All crates here are known, multi-year, high-download packages; every one returned `OK`. No new top-level dependency is introduced by the predicted outcome; the table covers the packages that newly enter the lock.

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| utoipa | crates.io | 4 yrs | ~2.2M/wk | github.com/juhaku/utoipa | OK | Approved |
| utoipa-axum | crates.io | 2 yrs | ~0.5M/wk | github.com/juhaku/utoipa | OK | Approved |
| utoipa-swagger-ui | crates.io | 4 yrs | ~0.6M/wk | github.com/juhaku/utoipa | OK | Approved |
| zip | crates.io | 12 yrs | ~9.6M/wk | github.com/zip-rs/zip2 | OK | Approved (build-dependency only) |
| typed-path | crates.io | 4 yrs | ~5.3M/wk | github.com/chipsenkbeil/typed-path | OK | Approved (new transitive of zip) |
| pastey | crates.io | 1.7 yrs | ~7.4M/wk | github.com/as1100k/pastey | OK | Approved (already locked) |
| jiff / jiff-tzdb | crates.io | 2.8 / 2.4 yrs | ~12.4M / 4.5M per wk | github.com/BurntSushi/jiff | OK | Approved (spike only) |
| croner | crates.io | 3 yrs | ~0.57M/wk | github.com/hexagon/croner-rust | OK | Approved (spike only) |
| serial_test | crates.io | 8 yrs | ~3.4M/wk | github.com/palfrey/serial_test | OK | Approved (patch bump) |

**Packages removed due to [SLOP] verdict:** none.
**Packages flagged as suspicious [SUS]:** none. `cargo deny check` (licenses, bans, sources) stayed green on the trial lock [MEASURED].

## Architecture Patterns

### System Architecture Diagram (what lands, in what order, and which guard reads what)

```
 baseline HEAD f5d27c0
   |
   |-- (A) cron.rs DST pin tests on croner 2.2 + chrono-tz  ---> commit A (tests only, no dependency move)
   |
   |-- (B) D-05 single commit
   |      crates/paladin-web/Cargo.toml  (utoipa 6, utoipa-axum 0.3, swagger-ui 10)
   |      Cargo.lock                      (cargo update -p x3 : zip 3.0.0 -> 9.4.1)
   |      crates/paladin-web/openapi.json (UPDATE_OPENAPI=1, 9 reorder-only hunks)
   |      SECURITY-EXCEPTIONS.md / deny.toml / .cargo/audit.toml : delete 6 zip rows, rewrite paste row
   |           |
   |           +--> openapi_matches_committed_baseline (test)   must be green in this commit
   |           +--> openapi_golden_v0_9 (test, fixture frozen)  must be green, fixture byte-identical
   |           +--> check-advisory-register.sh clause 4         red if any zip row is left behind
   |           +--> 64-SPEC-DIFF.md (D-03) + order-insensitive comparison (D-04)
   |
   |-- (C) D-12 bumps : cargo update -p rustix -p event-listener -p serial_test   --> commit C
   |
   |-- (D) D-13 gate  : [output] deny=["unsound"] (+ unsound="all" in deny.toml)  --> commit D
   |        (proved red on the pre-bump lock BEFORE shown green; lands after C)
   |
   |-- (E) SEC-16 spike plan : D-09 gate -> (pass: probe vs pinned tests -> D-08 owner checkpoint)
   |                                     -> (fail, predicted: chrono-tz fallback row + ADR-0065 amendment)
   |
   `-- (F) close-out : MIGRATION.md rows (OpenApiRouter, OpenApi, 12.3 bullet), CHANGELOG,
          64-CLOSEOUT evidence on the FINAL lock (D-17 table, D-18 per-row table, make security),
          OSV alert checklist for the owner (D-15), close the two folded todos
```

### Recommended wave layout (planner's discretion; this satisfies the three ordering constraints)

```
Wave 1:  64-01 DST pin tests (cron.rs only)          ||  64-02 utoipa trio + zip + register (D-05; touches Cargo.lock)
Wave 2:  64-03 unsound bumps (Cargo.lock) then gate (audit.toml/deny.toml)    [serial after 64-02: same Cargo.lock]
Wave 3:  64-04 SEC-16 spike-or-fallback (needs 64-01; touches cron.rs / Cargo.lock / register)
Wave 4:  64-05 close-out: MIGRATION/CHANGELOG, OSV mapping, evidence on final lock, owner checklist, todos
```
64-01 and 64-02 touch disjoint files, so they can run in parallel. Everything that edits `Cargo.lock` or the register must be serial. The close-out evidence must be taken last (D-17/D-18).

### Pattern 1: Single-commit lock move + row deletion (GATE-06 / 59 D-12)
**What:** the commit that moves `zip` to 9.x deletes the six `zip` rows from all three files, because clause 4 of `check-advisory-register.sh` fails on any row whose crate versions are all inside `patched`/`unaffected`.
**When:** D-05.
**Measured red-then-green:** with only the manifest and lock moved, the guard prints six `CLAUSE4_PATCHED: row RUSTSEC-2026-0367 ... zip locked ['9.4.1'] ... delete the row in the commit that moves the lock` lines (one per row); after deleting the six rows the guard prints `13 register row(s) checked against 13 deny.toml and 4 .cargo/audit.toml ignore entries; all clauses satisfied.` `cargo audit` and `cargo deny check` exit 0 [MEASURED].

### Pattern 2: Order-insensitive spec comparison as evidence (D-04)
**What:** a one-off script that loads both JSON files, sorts the members of every `oneOf` / `anyOf` array by canonical JSON, and compares. Not a standing gate.
**Measured result:** `strict-equal: False`, `equal ignoring oneOf/anyOf order: True` (script: `/tmp/claude-0/s/636508510412/scratchpad/evidence/cmp_spec.py`, run with `python3 -I`). Under D-04 this means every hunk is `reorder-only` by proof; `64-SPEC-DIFF.md` still carries one table row per hunk.

### Pattern 3: Unsound gate wiring (D-13), both forms measured on cargo-audit 0.23.0 / cargo-deny 0.22.3
```toml
# .cargo/audit.toml  (the field `quiet` is REQUIRED once an [output] table exists)
[output]
deny = ["unsound"]
quiet = false
```
```toml
# deny.toml, inside [advisories]
unsound = "all"
```
**Measured:** on the pre-bump lock `cargo audit -n` exits 1 with `error: 3 denied warnings found!` (and `cargo audit -n -f <pre-bump lock>` reproduces the red without touching the real lock); `deny.toml` `unsound = "all"` yields three `error[unsound]` diagnostics and exit 1 on the pre-bump lock. On the post-bump lock both exit 0, `check-advisory-register.sh` stays green and `check-workflow-suppressions.sh` reports `1 cargo audit invocation(s) found; no inline advisory-ignore suppression detected`. Without `unsound = "all"` cargo-deny exited 0 on the three transitive warnings (default scope is not "all"), so `.cargo/audit.toml` alone is enough to gate `Security Audit`, and `deny.toml` is needed only if the owner wants `License & Dependency Policy` to gate it too. Yanked and notice-class warnings are untouched: `pin-project-lite` 0.2.17 (yanked) and the unmaintained rows stay warnings [MEASURED].

### Anti-Patterns to Avoid
- **Regenerating `openapi.json` in one commit and the rows in another.** The baseline test or the guard is red in between (D-05).
- **Classifying hunks from the changelog instead of the diff.** The class table must come from the measured diff and the comparison script (D-04/D-06).
- **Adding an `unsound`-class row to `.cargo/audit.toml`'s ignore array.** Clause 1 requires one register class partition to equal the audit ignore set exactly, so an `unsound`-class row mirrored into `audit.toml` makes `CLAUSE1_AUDIT_MISMATCH` fire. Not needed now (the bumps clear all three); if a future bump cannot clear one, either label the row with the same class value as the other audit-mirrored rows or change the guard, and say which in the plan.
- **Pinning DST tests after the dependency moves.** They would record the new behaviour, not today's (D-07).

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Spec regeneration | A script that rewrites `openapi.json` | `make openapi` (`UPDATE_OPENAPI=1 cargo test -p paladin-web --lib openapi_matches_committed_baseline`) | It is the committed regeneration path; the baseline test then proves it round-trips |
| Register / lock agreement | A new "is this crate still locked" check | `scripts/check-advisory-register.sh` clauses 1-5 | Already fails on a stale row, an unmatched suppression and a lapsed date |
| Unsound-warning failure | A grep over `cargo audit` output | `[output] deny = ["unsound"]` (cargo-audit) / `unsound = "all"` (cargo-deny) | First-class options; measured |
| IANA zone data on Linux | Reading `/usr/share/zoneinfo` or vendoring tzdata | `jiff` with `tzdb-bundle-always`, or stay on `chrono-tz` | Runtime images may lack tzdata (Pitfall 5) |
| DST gap/overlap rules | Custom resolution of ambiguous local times | `croner`'s `FixedTimeRule` (5.0.1: `SingleValue`, `NoWildcard`; `All` unreleased) | Edge cases are exactly where 2.2 and 5 differ (Findings 4) |
| Identifying an OSV id | Guessing the crate | `osv-scanner` on a networked machine, or the alert page in the GitHub UI | No offline mapping exists for a GHSA that RustSec does not carry |

**Key insight:** every guard this phase needs already exists. The work is feeding them the right inputs in the right commit order and proving the one new gate red before green.

## Runtime State Inventory

Dependency migration plus one conditional behaviour change; not a rename. Categories answered explicitly:

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | Persisted run schedules (`RunSchedule.cron`, `.timezone`, `.next_tick`) are re-parsed on every tick: `schedule/service.rs:293` calls `parse_run_cron`; on `Err` it only `log::warn!`s and `continue`s. A stored expression that `croner` 5 rejects (probe: `0 0 * * jan`, `0 0 * mon *`, bare `L` in day-of-week, `5/10` without `sloppy_ranges(true)`) would silently stop firing | Only relevant if the spike is taken; this is the strongest argument for the D-08 owner checkpoint. Code edit (`sloppy_ranges(true)`) can cover `5/10` only; the others need the owner's decision. No data migration on the predicted fallback |
| Live service config | None. OpenAPI client generation in CI (`openapi-generator-cli` v7.25.0) reads the committed spec; no external service stores the utoipa version | None. Could not run the generator here (Docker/npm fallback unavailable); spec change is order-only inside `oneOf` |
| OS-registered state | None | None |
| Secrets / env vars | None | None |
| Build artifacts / installed packages | `crates/paladin-web/openapi.json` is itself a committed artefact (regenerated). `fixtures/codeql-probe/Cargo.lock` is an independent workspace [ASSUMED unchanged, per the 63 research] | Regenerate openapi.json in the D-05 commit; leave the probe |

## Common Pitfalls

### Pitfall 1: The guard goes red in the middle of the work
**What goes wrong:** moving the lock before deleting the rows (or deleting rows before the lock moves) leaves `check-advisory-register.sh` red (`CLAUSE4_PATCHED` or `CLAUSE2_STALE_ROW`).
**How to avoid:** do the manifest, lock, regenerated spec and six deletions in one commit; run the guard and `bash tests/scripts/check-advisory-register_test.sh` before committing. The test harness passed 27/27 on the trial tree with the six rows deleted [MEASURED], so it has no hidden dependency on a `zip` row.
**Warning signs:** `CLAUSE4_PATCHED` naming a `zip` id.

### Pitfall 2: Prose in the three files outlives the rows
**What goes wrong:** deleting the TOML rows leaves `SECURITY-EXCEPTIONS.md` preamble counts ("ten vulnerability-class", "The nineteen live suppressions", "`.cargo/audit.toml` ... exactly the ten") and the long `.cargo/audit.toml` comment blocks about the `zip` rows and `deny.toml` comments naming `zip` stale. No script reads them, so nothing turns red.
**How to avoid:** edit them by hand in the same commit. Counts after the predicted outcome [MEASURED on the trial]: 13 register rows, 13 `deny.toml` entries, 4 `.cargo/audit.toml` entries (4 vulnerability: `tokio-tar`, `lopdf`, 2x `quick-xml`; 9 unmaintained: `smartstring`, `dotenv`, `fxhash`, `number_prefix`, `rustls-pemfile`, `paste`, `unsafe-libyaml`, `chrono`, `chrono-tz`). If the spike were taken the count is 12. Add the retirement paragraph in the register's dated-note style.

### Pitfall 3: The `paste` row becomes untrue, not stale
**What goes wrong:** D-19 says "if `paste` is still locked, the row stays and nothing is noted". That is the measured outcome (`cargo tree --locked --workspace --all-features -e normal,build,dev -i paste` after the trio: `paste v1.0.15 (proc-macro) -> tokenizers v0.23.2 -> fastembed v7.1.0`; before the trio the second parent was `utoipa-axum 0.2.0`). But the row's `path`, `why_present`, `why_not_fixable`, `scope`, `review_date` (2027-03-01) and `revisit_condition` all say the row is deleted by Phase 64 and that `utoipa-axum` owns it. The guard does not read prose, so it stays green while the governance record lies, and the date lapses 2027-03-01 on an unrelated schedule.
**How to avoid:** in the D-05 commit rewrite the row's provenance to `tokenizers` via `fastembed` (`paladin-llm` optional `local-embeddings`), re-date it, and point its revisit condition at the owner of `fastembed` (Phase 68). No Phase 68 scope note is required by D-19, but the planner should flag this reading to the owner because D-19 says "nothing is noted" while the row text changes. Note also that `cargo deny` does not currently report `paste` at all (`advisory-not-detected`, because its default `unmaintained` scope is the workspace only [MEASURED]); only `cargo audit` warns on it.

### Pitfall 4: A `utoipa` 6 spec change that is not order-only
**What goes wrong:** here it is order-only, but the planner must still honour D-02. The classification is by comparison, so a re-run at execution time on a newer patch release (`utoipa-gen` 6.0.2, `utoipa-swagger-ui` 10.0.3) could change the answer.
**How to avoid:** the plan runs the comparison script on the actual regenerated file, not on this research's copy; a non-empty difference list becomes the blocking checkpoint.

### Pitfall 5: `jiff` on Linux reads the system tz database unless told otherwise
**What goes wrong:** `jiff` defaults to `tzdb-bundle-platform` (bundles only where there is no system copy, i.e. Windows) and `tzdb-zoneinfo` (reads `/usr/share/zoneinfo`). `chrono-tz` compiles its IANA data in. A `distroless` or `slim` runtime image without tzdata would turn every IANA name into `UnknownTimezone` [CITED: `jiff-tzdb` README in the registry source: "On macOS and Linux, one must explicitly opt into using `jiff-tzdb`"]. The repo has three runtime bases (`debian:12-slim` in `Dockerfile` and `Dockerfile.server`, `gcr.io/distroless/cc-debian12` in `Dockerfile.chef`); whether each ships tzdata was not checked [ASSUMED].
**How to avoid:** if the spike is ever taken, enable `jiff`'s `tzdb-bundle-always`. Measured: with it, every one of chrono-tz's 597 names resolves in jiff and jiff's 598 names include one chrono-tz lacks (`Factory`).

### Pitfall 6: `chrono-tz` and `jiff` accept different spellings
**What goes wrong:** `chrono_tz::Tz::from_str` is case-sensitive; `jiff::tz::TimeZone::get` is not. Measured: `utc`, `Utc`, `europe/berlin`, `EUROPE/BERLIN` are rejected by chrono-tz (today: `UnknownTimezone`) and accepted by jiff, and `Factory` is accepted by jiff only. So a spike widens the accepted set: no stored value breaks, but `admin.rs` would start accepting names it rejects with the `unknown_timezone` code today.

### Pitfall 7: `croner` 5 is stricter at parse time, and a stored expression that fails to parse is skipped silently
**What goes wrong:** see the Runtime State Inventory row. The 5.0 migration guide states the stricter rules [CITED: `croner-5.0.1/MIGRATION.md` section 4]; the probe measured them against the real 2.2 behaviour.
**How to avoid:** only relevant if the spike is taken; it is part of what D-08 must show the owner.

### Pitfall 8: `cargo deny`'s `advisory-not-detected` count grows
**What goes wrong:** after the six `zip` rows are deleted nothing new appears, but `cargo deny check` already prints six `advisory-not-detected` warnings (the transitive unmaintained rows: `paste`, `unsafe-libyaml`, `fxhash`, `number_prefix`, `rustls-pemfile`, `smartstring`) because cargo-deny 0.22.3's default `unmaintained` scope is workspace [MEASURED]. These are warnings, not failures; do not "fix" them in this phase.

### Pitfall 9: OSV alerts do not close on a repo edit alone
**What goes wrong:** the `osv-scanner` job is `continue-on-error` and uploads SARIF on push; an alert closes only after a later scan of the default branch no longer reports it, or when dismissed in the UI (D-15). The two RUSTSEC-backed alerts should close on their own once `event-listener` 5.4.2 and `serial_test` 3.5.0 (no `scc`) reach `main` [ASSUMED: standard code-scanning behaviour]; alert 23 is unidentified.

## Code Examples

### Reproduce the D-04 comparison (run with `python3 -I`, keep out of the repo tree)
```python
# Source: scratchpad/evidence/cmp_spec.py (measured). Sort members of oneOf/anyOf, compare.
def norm(x):
    if isinstance(x, dict):
        r = {}
        for k, v in x.items():
            nv = norm(v)
            if k in ("oneOf", "anyOf") and isinstance(nv, list):
                nv = sorted(nv, key=lambda e: json.dumps(e, sort_keys=True))
            r[k] = nv
        return r
    if isinstance(x, list):
        return [norm(v) for v in x]
    return x
# result on this tree: strict-equal False; equal ignoring oneOf/anyOf order True
```

### The nine measured hunks (all identical in shape; `before` commit f5d27c0, after = the D-05 commit)
Each hunk moves `{"type":"null"}` from first to last inside a nullable `oneOf` whose other member is a `$ref` carrying a `description`. The nine hunks start at these lines of the old file and name these properties with the `$ref` of the non-null member (read from `git diff -U2`, so the property owner schema is not named here): ~3429 `webhook` -> `WebhookRequestDto`; ~3513 `cost` -> `CostDto`; ~3572 `webhook` -> `RunWebhookRequestDto`; ~3837 `webhook` -> `WebhookRequestDto`; ~3946 `cost` -> `CostDto`; ~4012 `submitted_by` -> `RunAttributionDto`; ~4033 `webhook` -> `RunWebhookDto`; ~4214 `webhook` -> `WebhookResponseDto`; ~4258 `webhook` -> `RunWebhookRequestDto`. The diff is `git diff -U2 -- crates/paladin-web/openapi.json` = 27 insertions + 27 deletions in 9 hunks [MEASURED]. The planner must regenerate and list real line numbers and owning schemas in `64-SPEC-DIFF.md` rather than copy these. In the diff no path, parameter, status code, `required` list, schema name or `type` changed; `info.version` is unchanged [the comparison script reports no difference once `oneOf` order is ignored, which is the proof; the hunk-by-hunk read confirms it].

### Spec-affecting test results on the trial tree [MEASURED]
```
cargo test -p paladin-web --lib openapi        -> 11 passed, 1 failed (openapi_matches_committed_baseline) BEFORE regeneration
UPDATE_OPENAPI=1 cargo test ... baseline       -> writes the file; then cargo test -p paladin-web: 334 + 5 + 9 + 3 passed, 0 failed
cargo test -p paladin-web --test openapi_golden_v0_9 -> 9 passed; git diff -- tests/fixtures/openapi-v0.9.0.json empty
```

### `croner` 5 call shapes if the spike is ever taken (compiled and run in the scratch crate)
```rust
// Source: croner-5.0.1 examples/simple_demo_jiff.rs + MIGRATION.md; compiled in scratch crate (measured)
use croner::parser::{CronParser, Seconds};
let parser = CronParser::builder().seconds(Seconds::Optional).build();   // replaces Cron::new(e).with_seconds_optional()
let cron = parser.parse(expr)?;
let tz = jiff::tz::TimeZone::get(name)?;                                  // case-insensitive; needs tzdb-bundle-always on Linux
let ts = jiff::Timestamp::new(after.timestamp(), after.timestamp_subsec_nanos() as i32)?;
let next = cron.find_next_occurrence(&ts.to_zoned_datetime(tz), false);   // jiff 1.0: to_zoned_datetime, not to_zoned
// Err(croner::errors::CronError::TimeSearchLimitExceeded) still exists and still maps to NoNextOccurrence.
```
`TimeSearchLimitExceeded` mapping: `0 0 31 2 *` and `0 0 30 2 *` (Europe/Berlin) both returned the "no next occurrence" branch under 2.2 and 5.0.1 [MEASURED], so the one mapping the research could not verify is verified.

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `utoipa` 5 emits `{"type":"null"}` first in nullable `oneOf` | `utoipa` 6 emits it last | utoipa 6.0.0, 2026-09-23 | Order-only spec diff (measured) |
| `zip` 3 build-dep of swagger-ui 9 | `zip` 9 build-dep of swagger-ui 10 | utoipa-swagger-ui 10.0.2 | Retires all six rows |
| `paste` via `utoipa-axum` | `pastey` via `utoipa-axum` 0.3; `paste` now only via `tokenizers` | utoipa-axum 0.3.0 | Row stays, different owner |
| `croner` 2.x treats every job as fixed-time at DST transitions | `croner` 4.0.3+/5 treat only single-value schedules as fixed-time; `FixedTimeRule::All` (unreleased) restores 2.x | croner 4.0.3 / 5.0.0 / upstream HEAD | The reason the spike is not behaviour-identical today |
| cargo-deny `unmaintained` / `unsound` default scope | workspace-only by default; `"all"` is opt-in | cargo-deny 0.18+ [ASSUMED version boundary; behaviour MEASURED on 0.22.3] | Transitive unmaintained rows are `advisory-not-detected`; unsound needs `"all"` |

**Deprecated / outdated:** the research files' "72 diff lines" (measured 54); the research files' reading that `event-listener` leaves with `sqlx` (it does not; a direct bump clears it).

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Alert 24 and 25 are RUSTSEC-2026-0221 and -0205, alert 23 is GHSA-7gcf-g7xr-8hxj (order and numbering from the todo, not read from GitHub) | Findings 5 | Wrong alert-to-id table in the owner checklist |
| A2 | The two RUSTSEC-backed OSV alerts close automatically on the next `main` scan after the bumps | Pitfall 9 | Owner must dismiss them by hand; D-15 checklist covers it either way |
| A3 | `debian:12-slim` and `gcr.io/distroless/cc-debian12` tzdata presence was not checked | Pitfall 5 | Only matters if the spike is taken without `tzdb-bundle-always` |
| A4 | CI's `openapi-generator-cli` v7.25.0 Python client generation accepts the reordered `oneOf` | Runtime State Inventory | CI job fails independently of the baseline test; low risk because both orders are valid JSON Schema and the old spec already used `{"type":"null"}` members |
| A5 | cargo-deny's `unmaintained`/`unsound` workspace-scope default arrived around 0.18 | State of the Art | None for this phase (behaviour measured on 0.22.3); CI installs the latest `cargo-deny --locked`, so it follows the same default |
| A6 | `cargo test -p paladin-storage --lib cron::` is the right quick command for the cron tests (not run: the scratch build was not extended to `paladin-storage`) | Validation Architecture | Planner adjusts the filter; the module path `cron::tests` is read from the source |
| A7 | `fixtures/codeql-probe/Cargo.lock` is untouched by this phase | Runtime State Inventory | None expected |
| A8 | The review date to put on a fallback `chrono-tz` row is a planner/owner choice (suggest not earlier than the first release of `croner` >= 5.0.2) | Findings 4 | Date guard lapses early or late |

## Open Questions

1. **What crate is alert 23 (GHSA-7gcf-g7xr-8hxj)?**
   - What we know: not in the RustSec advisory database (searched the local clone, 1629 advisories); `api.osv.dev` returns 403 through the proxy; the GitHub advisory endpoint is closed to this session; `osv-scanner` is not installed; the CI job log has no findings table and no SARIF artefact; a web search returned nothing for the id. The last main-branch OSV job scanned 719 packages and exited 1 (findings exist) [MEASURED: job 144587613888 log, run 47199706862].
   - What's unclear: the crate and whether a bump fixes it.
   - Recommendation: make the identification step of the plan "run `osv-scanner --lockfile Cargo.lock` on a networked machine, or read the package off alert 23 in the GitHub UI", and make D-15's owner checkpoint carry the answer back. Do not let the plan claim D-14 is satisfied offline. If it turns out to be a crate with no fix, the register row is the governing record (D-16) and must carry the full 13 fields; note the clause-1 class-partition constraint in the Anti-Patterns.

2. **Does the owner still want the SEC-16 spike run if D-09 fails on day one?**
   - What we know: D-09 says an open upstream issue touching timezone or next-occurrence logic means fall back. Issue #70 is open, was closed by PR #93 then reopened "until released", and the fix targets 5.0.2.
   - Recommendation: the spike plan's first task is the D-09 check and its recorded result; on the evidence above it ends in the fallback without touching dependencies. Re-check `croner` on the sparse index and issue #70 at execution time, because a 5.0.2 release would change the answer.

3. **How should the `paste` row be reworded given D-19's "nothing is noted"?**
   - What we know: the row stays (measured) and its text becomes wrong.
   - Recommendation: planner rewrites the provenance in the D-05 commit and tells the owner; no Phase 68 note.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| cargo / rustc | all builds | yes | 1.97.1 (toolchain pin), workspace MSRV 1.94 | — |
| cargo-audit | `make audit`, gate | yes | 0.23.0 | — |
| cargo-deny | `make deny`, gate | yes | 0.22.3 | — |
| python3 (`tomllib`) | guard script, D-04 comparison | yes | 3.13.18 | — |
| node + `gsd-tools` | package legitimacy | yes | node 22.23.5 | — |
| `osv-scanner` | D-14 | **no** | — | networked machine, or owner reads alert 23 in the GitHub UI |
| `api.osv.dev` / OSV bulk DB | D-14 | **no (proxy 403)** | — | as above |
| GitHub code-scanning alerts | D-15 | no (HTTP 403, known) | — | owner confirms in the UI |
| Docker / `openapi-generator-cli` | CI client generation | not exercised | — | CI job only; spec change is order-only |
| crates.io sparse index, github.com git | version and issue checks | yes | — | — |

**Missing dependencies with no fallback:** none block execution. **With fallback:** `osv-scanner` (identification of alert 23 only).

## Validation Architecture

> `workflow.nyquist_validation` is `true` in `.planning/config.json`.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust libtest via `cargo test` (tokio `#[tokio::test]`), plus bash and python shell guards under `tests/scripts/*_test.sh` and `scripts/check-*.sh` |
| Config file | none per crate; coverage floor 82% workspace lines (`cargo llvm-cov --fail-under-lines`, ADR-0006); `deny.toml`, `.cargo/audit.toml` |
| Quick run command | `cargo test -p paladin-web --lib openapi && cargo test -p paladin-web --test openapi_golden_v0_9 && ./scripts/check-advisory-register.sh` |
| Full suite command | `cargo test`, `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `make api-surface`, `make security`, `bash tests/scripts/check-advisory-register_test.sh`, `make check-workflow-suppressions` |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| SEC-13 | Regenerated spec equals the committed baseline | unit | `cargo test -p paladin-web --lib openapi_matches_committed_baseline` | yes |
| SEC-13 | Frozen v0.9 golden unchanged and passing | integration + git | `cargo test -p paladin-web --test openapi_golden_v0_9` and `git diff --exit-code <base> -- crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` | yes |
| SEC-13 | Every hunk is reorder-only (or a wire-visible hunk stops the plan) | one-off script | `python3 -I <phase-dir>/compare_spec.py openapi.before.json crates/paladin-web/openapi.json` -> `equal ignoring oneOf/anyOf order: True` | no, Wave 0 (copy from scratchpad evidence; evidence only, not a gate) |
| SEC-13 | Review file exists with one row per hunk, class, before/after hashes | doc check | `64-SPEC-DIFF.md` present; row count equals `git diff -U2 ... | grep -c '^@@'` (9 measured) | no, Wave 0 |
| SEC-13 | Trio on the expected versions | command | `cargo tree --locked -i utoipa@6.0.0`, `-i utoipa-axum@0.3.0`, `-i utoipa-swagger-ui@10.0.2` | yes |
| SEC-13 | No Rust edits needed; clippy clean | command | `cargo clippy -p paladin-web --all-targets -- -D warnings`; `cargo check --locked --workspace --all-targets` | yes |
| SEC-14 | Locked `zip` >= 9.0.5 | command | `cargo tree --locked --workspace --all-features -e normal,build,dev -i zip` (9.4.1) | yes |
| SEC-14 | Six rows gone from all three files, guard green | script | `./scripts/check-advisory-register.sh` (13/13/4 expected); `grep -c 'RUSTSEC-2026-0\(367\|368\|369\|429\|545\|548\)'` in each file = 0 | yes |
| SEC-14 | Guard still red on a planted defect | negative run | restore one `zip` row's crate to a stale state in a scratch copy (or `ADVISORY_REGISTER_ROOT` seam) -> `CLAUSE4_PATCHED` | yes (existing harness) |
| SEC-15 | `chrono` row carries 3 triggers + review date, mirrored in `deny.toml` | script + grep | guard green; `grep` the row's `revisit_condition` for the three triggers; `RUSTSEC-2026-0543` present in `deny.toml` ignore | yes |
| SEC-16 | DST behaviour pinned on `croner` 2.2 before any dependency moves | unit | `cargo test -p paladin-storage --lib cron::` (module `cron::tests`; filter not run here, A6) | no, Wave 0 |
| SEC-16 | Existing 11 `cron.rs` tests unchanged and green | unit | same command | yes |
| SEC-16 | Spike verdict recorded (D-09 gate: croner version, open-issue check) | evidence | plan summary names issue #70 state and `croner` latest version with date | no, Wave 0 |
| SEC-16 (fallback) | RUSTSEC-2026-0555 row carries stale-tzdata note, owner, review date, compensating control, revisit trigger; mirrored | script | guard green; grep the row for `2025b` and `stale` | no, Wave 0 (row rewrite) |
| SEC-16 (spike taken) | `chrono-tz` not in the lock; deny bans pass | command | `cargo tree -i chrono-tz` -> "did not match"; `cargo deny check bans` | n/a (only if taken) |
| SEC-17 | No unsound warning remains | command | `cargo audit -n` shows no `Warning: unsound`; `cargo audit -n --deny unsound` exit 0 | yes |
| SEC-17 | Gate red on a planted case, then green | negative run | `cargo audit -n -f <pre-bump lock copy>` exit 1 `3 denied warnings found`; `cargo deny check advisories` in a scratch workspace holding the pre-bump lock with `unsound = "all"` -> three `error[unsound]` | no, Wave 0 (record in a `64-NEGATIVE-RUNS.md`) |
| SEC-17 | Workflow suppression guard still green | script | `make check-workflow-suppressions` | yes |
| SEC-17 | OSV alerts 23-25 each fixed or governed; owner confirms closure | human-verify | checklist of alert numbers, owner confirmation recorded in phase evidence | no, manual-only (token cannot read alerts, HTTP 403) |
| SEC-19 | Four known cases each have a `MIGRATION.md` line; fresh sweep found no other | doc check | D-17 table; `grep -n "OpenApiRouter\|openapi::OpenApi\|from_pool\|server_capabilities" MIGRATION.md` returns a 12.2 row for each; `make check-migration-allowlist` still green (N rows add no allowlist entry) | partly (2 of 4 rows exist), new rows Wave 0 |
| SEC-20 | `make security` and the guard green; per-row disposition of the seven ids with commits | command + doc | `make security`; `./scripts/check-advisory-register.sh`; D-18 table (rmcp: 311de5b, libsqlite3-sys: 5484bfc, zip: this phase, chrono: carries triggers, chrono-tz: fallback row or deleted) | yes (commands), table new |

### Sampling Rate
- **Per task commit:** the quick run command, plus `cargo check -p paladin-web -p paladin-storage --all-targets`.
- **Per wave merge:** `cargo test -p paladin-web`, `cargo test -p paladin-storage --lib` (the storage lib suite needs its feature set; confirm in the plan), `./scripts/check-advisory-register.sh`, `bash tests/scripts/check-advisory-register_test.sh`, `make check-workflow-suppressions`, `cargo deny check bans`.
- **Phase gate:** `cargo check --locked --workspace --all-targets` (measured exit 0 on the trial lock, ~1m26s warm), `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `make api-surface`, `make security`, then close-out evidence on the final lock.

### Wave 0 Gaps
- [ ] DST pin tests in `crates/paladin-storage/src/cron.rs` (recommended instants below; assert today's behaviour including the quirks)
- [ ] `64-SPEC-DIFF.md` and a copy of the D-04 comparison script (keep in the phase directory, not under `scripts/`)
- [ ] `64-NEGATIVE-RUNS.md` for the unsound-gate red run (pattern: `63-NEGATIVE-RUNS.md`)
- [ ] A D-17 completeness table and a D-18 per-row disposition table in a close-out evidence file (pattern: `63-CI-EVIDENCE.md`)
- [ ] Framework install: none

**Recommended DST pin cases** (today's answers, `croner` 2.2.0 + `chrono-tz` 0.10.4 [MEASURED in a scratch crate; all instants UTC; "same" = croner 5.0.1 + jiff agrees]):

| Zone / expression | Start | Today's next instants | croner 5 + jiff |
|---|---|---|---|
| Europe/Berlin `30 2 * * *` (spring gap 2026-03-29) | 2026-03-27T12:00Z | 03-28T01:30Z, **03-29T01:00Z** (fires at 03:00 CEST), 03-30T00:30Z | same |
| Europe/Berlin `30 2 * * *` (fall overlap 2026-10-25) | 2026-10-23T12:00Z | 10-24T00:30Z, **10-25T00:30Z once**, 10-26T01:30Z | same |
| Europe/Berlin `0 * * * *` (overlap) | 2026-10-24T23:30Z | 10-25T00:00Z, **02:00Z** (skips 01:00Z), 03:00Z | **differs**: 00:00Z, 01:00Z, 02:00Z |
| Europe/Berlin `*/15 * * * *` (overlap) | 2026-10-25T00:10Z | 00:15, 00:30, 00:45, **02:00**, 02:15 ... | **differs**: runs the whole repeated hour |
| Europe/Berlin `0 1,2 * * *` (overlap) | 2026-10-24T12:00Z | 10-24T23:00Z, 10-25T00:00Z, 10-26T00:00Z | **differs**: adds 10-25T01:00Z |
| America/New_York `30 2 * * *` (gap 2026-03-08) | 2026-03-07T12:00Z | 03-08T07:00Z, 03-09T06:30Z | same |
| America/New_York `30 1 * * *` (overlap 2026-11-01) | 2026-10-30T12:00Z | 10-31T05:30Z, 11-01T05:30Z once, 11-02T06:30Z | same |
| Australia/Lord_Howe `15 2 * * *` (30-minute gap) | 2026-10-02T12:00Z | 10-02T15:45Z, 10-03T15:30Z, 10-04T15:15Z | same |
| Pacific/Apia `0 12 * * *` (whole day skipped 2011-12-30) | 2011-12-28T12:00Z | 12-28T22:00Z, 12-29T22:00Z, then **`CronParseError::Invalid`** ("invalid time") | **differs**: fires 2011-12-30T10:00Z |
| UTC `0 0 31 2 *` (unsatisfiable) | 2026-01-01T00:00Z | `NoNextOccurrence` | same |

## Security Domain

`security_enforcement` is not set to `false` in `.planning/config.json` (absent = enabled).

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V1 Architecture / V14 Configuration (dependency and supply-chain hygiene) | yes | `cargo-audit`, `cargo-deny`, the register guard, `Cargo.lock` committed |
| V2 Authentication | no | no auth code changes |
| V3 Session Management | no | — |
| V4 Access Control | no | the OpenAPI `securitySchemes` block is unchanged in the diff [MEASURED: no hunk touches it] |
| V5 Input Validation | yes, only if the spike is taken | cron expression and IANA name validation stay inside `parse_run_cron`; error mapping to typed `CronParseError` |
| V6 Cryptography | no | no cryptographic change |
| V10 Malicious Code / build integrity | yes | `zip` is a build-dependency of the vendored Swagger UI; the six advisories concern extraction APIs the build script does not call |

### Known Threat Patterns for this stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Vulnerable build-time archive extraction (`zip` 3.0.0, six advisories) | Tampering / DoS | Removed by the lock move to 9.4.1; the register rows are deleted, not re-dated |
| Unsound `unsafe` code in transitive crates (`event-listener`, `rustix`, `scc`) | Elevation / DoS | Lockfile bump to patched versions; gate so a new unsound advisory fails `make security` |
| Silent loss of scheduled runs after a parser change | Denial of service (availability) | D-07 pins and the D-08 owner checkpoint; the schedule service only logs a parse failure |
| Governance record that no longer matches the lock (`paste` row) | Repudiation | Rewrite the row's provenance in the commit that changes the graph |
| Spec drift published to API consumers | Tampering / information disclosure | D-01..D-04 classification, golden fixture frozen, wire-visible hunk blocks |
| Stale IANA data (`chrono-tz` 0.10.4 bundles tzdata 2025b, `tz/NEWS` first release line [MEASURED]; no maintainer refresh) | Correctness (wrong trigger time) | Governed exception with a stale-tzdata note and a revisit trigger |

## Findings by topic (details the planner needs, with measurements)

### 1. SEC-13: the `utoipa` trio
- Manifest edits: `crates/paladin-web/Cargo.toml` lines 38, 39, 44 (`utoipa = { version = "6", features = ["axum_extras", "chrono", "uuid"] }`, `utoipa-axum = "0.3"`, `utoipa-swagger-ui = { version = "10", features = ["axum", "vendored"] }`) [MEASURED]. Only `paladin-web` uses `utoipa` (the facade and `doc-examples` reach it through `paladin-web`).
- `cargo update -p utoipa -p utoipa-axum -p utoipa-swagger-ui` locks `utoipa` 6.0.0, `utoipa-gen` 6.0.1, `utoipa-axum` 0.3.0, `utoipa-swagger-ui` 10.0.2, `utoipa-swagger-ui-vendored` 0.2.0, `zip` 9.4.1 and removes `rust-embed*`, `arbitrary`, `derive_arbitrary` [MEASURED]. The `"Locking 8 packages to latest Rust 1.94 compatible versions"` line is the MSRV-aware resolver.
- Zero Rust edits: `cargo check -p paladin-web --all-targets` (20.7 s) and `cargo clippy -p paladin-web --all-targets -- -D warnings` clean; `cargo check --locked --workspace --all-targets` exit 0 on the combined lock [MEASURED].
- Spec: 9 hunks, 27+/27-, order-only (above). The earlier "72 lines" prediction differs and is not a finding (D-06).
- The golden test passes with the fixture byte-identical.
- Public signatures that carry these majors, all in `paladin-web`: `agent_openapi_router`, `run_openapi_router`, `thread_openapi_router` (return `utoipa_axum::router::OpenApiRouter`), `build_openapi`, `openapi_spec` (return `utoipa::openapi::OpenApi`) and `docs_router(spec: OpenApi)` [MEASURED by grep]. `schedule_routes` and `assistant_routes` are `pub(crate)`.

### 2. SEC-14: `zip`
`zip` 3.0.0 is reachable only as `[build-dependencies]` of `utoipa-swagger-ui` [MEASURED `cargo tree -i zip@3.0.0`]. After the trio it locks 9.4.1. Guard result is Pattern 1. `utoipa-swagger-ui` 10.0.2 requires `zip = "9.0"` with `deflate` only, so `aes-crypto` stays off.

### 3. SEC-17 (warnings)
| Crate | Before | After a direct bump | Parent |
|---|---|---|---|
| `event-listener` | 5.4.1 (RUSTSEC-2026-0221) | **5.4.2** | `sqlx-core` 0.9.1 only [MEASURED] |
| `rustix` | 1.1.4 (RUSTSEC-2026-0486) | **1.1.6** | `crossterm`, `tempfile` (and through them `comfy-table`, `dialoguer`, `insta`, `proptest`, `safetensors`) |
| `scc` | 2.4.0 (RUSTSEC-2026-0205) | **gone** (and `sdd`, `concurrent-queue`) | `serial_test` 3.4.0, dev-dependency of the facade; `serial_test` 3.5.0 drops it |
`cargo audit -n` afterwards lists only the unmaintained notices and the yanked `pin-project-lite` 0.2.17; exit 0. `cargo update -p pin-project-lite` would clear that yank (0.2.19 is current) but it is out of scope (D-13 gates unsound only); say so in the plan if it is bundled. The `serial_test` bump touches only dev-dependencies and compiled in the workspace check. Note `chrono` 0.4.45 exists and is an optional bump the STACK research suggested; it is not required by any D.

### 4. SEC-16: the spike (what the planner needs before writing the plan)
**D-09 gate, measured today.**
- `croner` latest on the crates.io sparse index is 5.0.1 (published 2026-11-25); there is no 5.0.2. The locked `croner` is 2.2.0, so the gate's first leg ("locked `croner` is 5.0.1 or later") is only satisfiable by the spike's own bump.
- Open upstream issue **#70** "Opt-in 2.x DST behaviour for interval jobs (for migrating from 2.2)" (opened 2026-11-05). Reported behaviour: `*/30 * * * *` in New York on 2026-11-01 ran the repeated 01:00 hour once on 2.2.0 and twice on 4.0.3; `*/30 2 * * *` on the 2026-03-08 gap ran once after the gap on 2.2.0 and was skipped on 4.0.3. The maintainer's reply (2026-11-25): add `FixedTimeRule::All` (PR #93, builds on PR #92), default unchanged, targeted for 5.0.2. The issue was closed by PR #93 and reopened the same day "until released" [CITED: github.com/Hexagon/croner-rust/issues/70, fetched 2026-12-08]. That is an open issue touching DST and next-occurrence logic, so D-09 sends the phase to the fallback.
- Upstream `HEAD` (`3d722b4`, version still 5.0.1, CHANGELOG "Unreleased") contains `FixedTimeRule::All` [MEASURED: shallow clone of the repo]. Probed with `fixed_time_rule(All)` + `sloppy_ranges(true)`: the three Berlin overlap cases and `5/10` then match today's answers; Apia, Nuuk, names-in-wrong-field, bare `L`, `SUN-SUN` and the far-year message still differ because those are bug fixes in croner after 2.2.

**Probe summary (33 cases, scratch crate with both `croner` majors side by side; full source and output in the evidence folder).** 12 DIFF, 21 SAME.
- DST overlap, interval schedules (`0 * * * *`, `*/15 * * * *`) and list schedule (`0 1,2 * * *`): new runs the repeated hour twice, 2.2 runs it once. `FixedTimeRule::NoWildcard` (available in 5.0.1) restores the list case only.
- Long gaps: `Pacific/Apia` 2011-12-30 and `America/Nuuk` `30 23 30 * *`: 2.2 returns an error ("invalid time", mapped today to `CronParseError::Invalid`) or fires on an odd day; 5.x follows the documented gap rule.
- Parse strictness: `0 0 * * jan` and `0 0 * mon *` (name in the wrong field, 2.2 ran Mondays / every January day), bare `L` in day-of-week (2.2 never ran), `5/10` (rejected unless `sloppy_ranges(true)`, which restores it), `SUN-SUN` (2.2 matched every day, 5.0.1 matches Sundays), year 2099 (both reject, different message text).
- Same under both: spring-forward and overlap for single-value schedules in Berlin, New York, Lord_Howe (30-minute shift), `NoNextOccurrence` for unsatisfiable dates, 5- vs 6-field forms, `MON-FRI`, `5#2`, `L` in day-of-month, `@daily`, dom+dow OR semantics, `?`, sub-second `after`.
- Timezone names: all 597 `chrono-tz` names resolve in `jiff` with `tzdb-bundle-always`; `jiff` also accepts case variants and `Factory` (Pitfall 6). So the typed `UnknownTimezone` case is unchanged for genuinely unknown names (`Mars/Olympus`).
- Compile: `croner = { version = "5.0.1", default-features = false, features = ["std", "jiff"] }` + `jiff = { version = "1.1", default-features = false, features = ["std", "tzdb-bundle-always"] }` builds next to `croner` 2.2.0 and `chrono-tz`; `cron.rs` needs `CronParser::builder()...build().parse(expr)` in place of `Cron::new(expr).with_seconds_optional().parse()`, a `jiff::Timestamp` conversion in `next_after`, and `RunCron` stores a `jiff::tz::TimeZone`. Public items (`cron_field_count`, `parse_run_cron`, `RunCron::next_after`, `CronParseError`) keep their shapes; `RunCron` derives `Debug` and `jiff::tz::TimeZone` is `Debug`. Not done here: the edit in the real crate and `clippy` on it (the spike's own job).

**Predicted outcome and what the plan should say.** Because D-09's second leg fails today and D-08's difference test would fail on the first overlap pin, the spike is expected to end in the D-11 fallback. The plan should still run: (a) D-07 pins first, (b) the D-09 re-check with its date, (c) only if both pass, the dependency edit and the pinned tests, with the D-08 owner checkpoint on any difference. Do not make the fallback depend on a failed compile; it depends on D-09 and the differences.

**Fallback row (RUSTSEC-2026-0555) drafting facts.** `chrono-tz` 0.10.4 is the newest release and bundles IANA tzdata 2025b (`tz/NEWS`: "Release 2025b - 2025-03-22") [MEASURED]. It is a direct dependency of `paladin-storage` only and nothing else in the lock uses it [MEASURED `cargo tree -i chrono-tz`]. The existing compensating control ("time-zone names reach chrono-tz from operator configuration and stored records, not from an unauthenticated request path") stays true; add that stale rules mis-time a trigger by the size of a DST rule change, not a security effect. Revisit triggers: `croner` >= 5.0.2 is published with `FixedTimeRule::All` and issue #70 is closed (then re-run the D-07 pins against it); or the advisory is upgraded to a vulnerability class; or a zone the project supports changes its DST rules. Suggested `patched = []`, `unaffected = []`. The review date is the planner's/owner's call (A8); it must be a plain ISO date not earlier than the day the guard runs.

**ADR-0065 amendment.** D-08's dated amendment note (owner decision 2026-12-08) is a documentation edit independent of how the spike ends; schedule it in the spike plan or the close-out, not only on the success path.

### 5. SEC-17 (OSV)
See Open Question 1. The three alerts per the folded todo are RUSTSEC-2026-0221, RUSTSEC-2026-0205 and GHSA-7gcf-g7xr-8hxj; the first two are fixed by Finding 3. The GitHub UI step is D-15's human-verify checkpoint and cannot be automated here.

### 6. SEC-19 (completeness sweep, D-17)
| Case | `MIGRATION.md` today | Needed |
|---|---|---|
| `SqliteStore::from_pool`, `MySqlContentRepository::from_pool` | 12.2 rows exist (Phase 63, `SEC-11`, `N`) | none |
| `MCPClient::server_capabilities` (`rmcp::model::ServerPeerInfo`) | 12.2 row exists (Phase 60, `SEC-07`, `N`) | none |
| `agent_openapi_router`, `run_openapi_router`, `thread_openapi_router` (`OpenApiRouter`) | none | new 12.2 row(s), `paladin-web`, `N`, req `SEC-13` |
| `build_openapi`, `openapi_spec`, `docs_router` (`utoipa::openapi::OpenApi`) | none | new 12.2 row(s), `paladin-web`, `N`, req `SEC-13` |
| fresh sweep (grep of public signatures and error enums for `sqlx::`, `rmcp::`, `utoipa`, `jiff`, `croner`, pool types, `pub use`) | — | found only the two `from_pool` functions and the paladin-web signatures above; no `#[from] sqlx::Error`, no `pub use` of a moved crate [MEASURED by grep; single-line grep, so the plan should re-run it with a multi-line pass] |
Also add a 12.3 bullet for the trio, `zip` 9.4.1 and the lock delta, and a CHANGELOG `[Unreleased]` entry. `MIGRATION.md` 12.6 stays "No HTTP API change" because the spec change is reorder-only (D-03 defers a consumer note). `scripts/check-migration-allowlist.sh` reads only `Y` rows, and these are `N`: invisible to cargo-semver-checks, a manual row with no allowlist entry, in the wording of the existing Phase 63 rows. `.project/current-exports.txt` does not name `paladin-web` items, so `make api-surface` should be unchanged [MEASURED by grep; run it anyway].

### 7. SEC-15 / SEC-20 (the seven interim rows, D-18)
| Id | Crate | Disposition | Evidence |
|---|---|---|---|
| RUSTSEC-2026-0457 | rmcp | deleted | commit `311de5b` (Phase 60) [MEASURED `git log -G`] |
| RUSTSEC-2026-0462 | rmcp | deleted | commit `311de5b` |
| RUSTSEC-2026-0459 | libsqlite3-sys | deleted | commit `5484bfc` (Phase 63) |
| RUSTSEC-2026-0545 | zip | deleted | the D-05 commit of this phase |
| RUSTSEC-2026-0548 | zip | deleted | the D-05 commit |
| RUSTSEC-2026-0543 | chrono | converted: already carries the three ADR-0065 triggers and `review_date` 2027-06-30, mirrored in `deny.toml` | commit that re-dated it (Phase 59-02); the phase records the commit hash |
| RUSTSEC-2026-0555 | chrono-tz | predicted: rewritten as the long-term fallback row; otherwise deleted | this phase's spike commit |
The register preamble still says rows "added 2026-11-20 ... owned by the v0.12.0 milestone" (interim framing); add the closing note in the dated-note style.

### 8. Files that carry `zip` / `paste` / count prose to edit by hand in the D-05 commit
`SECURITY-EXCEPTIONS.md` (preamble counts and three dated notes; the six rows; the `paste` row), `.cargo/audit.toml` (the `zip` comment blocks and the "Added 2026-11-20" block, six ids), `deny.toml` (six ignore lines; the `paste` comment "utoipa-axum 0.3 uses pastey, Phase 64"), `CHANGELOG.md` (entry), `MIGRATION.md` (12.2/12.3), `.planning/STATE.md` debt table line about the four `zip` rows (close it), and the two folded todos. `docs/src/deployment/docker.md:131` mentions `curl` for the swagger-ui build script; with `vendored` that sentence is already stale and is out of scope.

## Sources

### Primary (HIGH confidence)
- Trial worktree reproductions, 2026-12-08 [MEASURED]: `cargo update`, `cargo check/clippy/test -p paladin-web`, `cargo check --locked --workspace --all-targets`, `cargo tree -i`, `cargo audit`, `cargo deny check`, `scripts/check-advisory-register.sh`, `tests/scripts/check-advisory-register_test.sh`, `scripts/check-workflow-suppressions.sh`.
- Scratch crate with `croner` 2.2.0 + `chrono-tz` 0.10.4 and `croner` 5.0.1 + `jiff` 1.1.0 side by side (source `evidence/dst-probe-main.rs`, output `evidence/dst-probe-output.txt`).
- Registry source read directly: `croner-5.0.1` (`MIGRATION.md`, `CHANGELOG.md`, `src/parser.rs`, `src/errors.rs`, `src/time/jiff_impl.rs`, `Cargo.toml`), `jiff-1.1.0/Cargo.toml` features, `jiff-tzdb-1.0.0/README.md`, `utoipa-swagger-ui-10.0.2` (`Cargo.toml`, `build.rs`), `chrono-tz-0.10.4/tz/NEWS`.
- crates.io sparse index (`index.crates.io`) for versions and MSRVs; `gsd-tools query package-legitimacy check --ecosystem crates`.
- Repo files: `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml`, `scripts/check-advisory-register.sh`, `scripts/check-workflow-suppressions.sh`, `Makefile`, `.github/workflows/ci.yml`, `crates/paladin-storage/src/cron.rs`, `crates/paladin-web/src/openapi.rs`, `MIGRATION.md`, ADR-0065, the two folded todos, the 63 research (house shape).

### Secondary (MEDIUM confidence)
- [github.com/Hexagon/croner-rust issue list and issue #70](https://github.com/Hexagon/croner-rust/issues/70), fetched 2026-12-08 through WebFetch (page summary, not raw HTML); upstream `HEAD` cloned and read for `FixedTimeRule::All`.
- GitHub Actions job log for the main-branch `OSV Scanner` job 144587613888 (run 47199706862): "Scanned ... 719 packages", "Exit code: 1".
- `.planning/research/{SUMMARY,STACK,PITFALLS}.md` for the predictions that were then re-measured.

### Tertiary (LOW confidence)
- The web search for GHSA-7gcf-g7xr-8hxj returned nothing. `api.osv.dev` (403), the GitHub advisories API (session-bound, 403) and the OSV bulk database host were not reachable; no further attempt was made to route around the proxy.

## Project Constraints (from CLAUDE.md)

- TDD (red-green-refactor); coverage floor 82% workspace line coverage (`cargo llvm-cov --fail-under-lines`, ADR-0006); public APIs need doc tests. The DST pin tests (D-07) are the red-first step for the spike.
- Dependencies flow inward only; this phase touches `paladin-web` (adapter), `paladin-storage` (adapter) and repo config only.
- Ubiquitous language: Medieval Military terms in any new test, doc or comment.
- Before committing a parent task: `cargo test` -> `cargo fmt --check` -> `cargo clippy` -> `make api-surface` (an intentional public-surface change is refreshed with `make api-surface-update` plus a CHANGELOG entry), then a conventional-commit message. Stop after each major task and wait for go-ahead.
- Security: `make security` and `cargo clippy -- -D warnings`; the manual credential-handling review (not engaged by this phase). CodeQL is advisory-only; Snyk must not be reintroduced and a phase must not be recorded as blocked on it.
- No `unwrap()` / `expect()` / `panic!` in library code (the existing `cron.rs` tests use `unwrap` in tests only); prefer borrowing.
- `make check-workflow-suppressions` must keep passing (the gate wiring above does).

## Metadata

**Confidence breakdown:**
- Standard stack and lock delta: HIGH. Reproduced in a throwaway worktree on the real lock; resolver and index data read the same day.
- Spec classification: HIGH. The comparison script and the test results are on the actual regenerated file; re-run at execution because patch releases can move.
- Register and gate wiring: HIGH. Both gate forms and the guard were exercised red and green.
- SEC-16 prediction: MEDIUM-HIGH. The behavioural differences are measured; the D-09 verdict depends on a live upstream issue and an unreleased fix.
- OSV alert 23: LOW. Not identifiable here.
- Pitfalls: HIGH for 1-4, 6-8; MEDIUM for 5 (runtime image tzdata not checked) and 9 (alert auto-close behaviour assumed).

**Research date:** 2026-12-08
**Valid until:** 2026-12-15 for the SEC-16 gate facts (croner 5.0.2 and issue #70 can change any day) and the `utoipa` / `zip` patch versions; the register and guard findings are stable until the register or lock changes.
