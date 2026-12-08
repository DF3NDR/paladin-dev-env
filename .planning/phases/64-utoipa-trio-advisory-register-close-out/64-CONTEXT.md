# Phase 64: utoipa Trio & Advisory Register Close-Out - Context

**Gathered:** 2026-12-08
**Status:** Ready for planning

<domain>
## Phase Boundary

The last dependency majors land and the advisory register closes (SEC-13, SEC-14, SEC-15, SEC-16,
SEC-17, SEC-19, SEC-20):

- `utoipa` 6, `utoipa-axum` 0.3 and `utoipa-swagger-ui` 10 land together in `paladin-web`. The
  `openapi.json` diff is measured, classified hunk by hunk and committed reviewed. The frozen v0.9
  golden (`crates/paladin-web/tests/fixtures/openapi-v0.9.0.json`) is untouched.
- The locked `zip` is 9.0.5 or newer and all six `zip` exception rows leave the three mirrored
  files (`SECURITY-EXCEPTIONS.md`, `.cargo/audit.toml`, `deny.toml`).
- `chrono` is carried under its governed long-term exception. `chrono-tz` is either replaced in
  `crates/paladin-storage/src/cron.rs` by the timeboxed `croner` 5 + `jiff` spike, or carried under
  a governed exception with a stale-tzdata note.
- The unsound-crate warnings (`event-listener`, `rustix`, `scc`) are cleared or governed, and each
  of OSV-Scanner alerts 23-25 has a fix or a governing exception.
- `make security` and `scripts/check-advisory-register.sh` pass with none of the seven interim
  exceptions added 2026-11-20 remaining as interim, and every dependency major in a public
  signature has a manual `MIGRATION.md` row.

Out of scope: moving the workspace off `chrono` (ADR-0065), the PR #68 `fastembed` / `ort` pins and
the `tokenizers`-driven return of the `paste` row (Phase 68), and any new register guard beyond the
unsound-warning gate decided in D-13.

</domain>

<decisions>
## Implementation Decisions

The IDs below are Phase 64's own. Phase 59 decisions are cited as "59 D-NN" and ADR-0065 decisions
as "ADR-0065 decision N".

### Carried forward (locked earlier, not re-decided)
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

### Spec-diff verdict rules (SEC-13)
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

### chrono-tz spike proof bar (SEC-16)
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

### Unsound warnings and OSV alerts (SEC-17)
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

### Close-out proof (SEC-19, SEC-20)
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

### Folded Todos
- **"`make security` is red: upgrade rmcp, sqlx, utoipa (zip) and disposition chrono"**
  (`.planning/todos/pending/2026-11-18-security-advisory-upgrade.md`). It spans Phases 60, 63 and
  64. Phases 60 and 63 delivered the `rmcp` and `sqlx` parts. This phase delivers steps 3 to 7
  (the `utoipa` trio and `zip`, the `chrono` disposition, the unsound warnings, the interim-row
  removal, and `make security` green), and the todo closes here. Note the todo names only four
  `zip` rows and omits `utoipa-axum` and `utoipa-swagger-ui`; the roadmap's six rows and three
  crates are authoritative.
- **"Three OSV-Scanner alerts 23-25 with no governing exception"**
  (`.planning/todos/pending/2026-11-05-osv-scanner-alerts-23-25-no-governing-exception.md`).
  Register row R-11 from the v0.11.1 pre-tag audit. Resolved by D-12 and D-14 to D-16; the todo
  closes here.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase scope and requirements
- `.planning/ROADMAP.md` — "Phase 64: utoipa Trio & Advisory Register Close-Out": goal, five
  success criteria and scope notes (the SEC-16 discuss-phase flag, the `paste` / `event-listener`
  re-measurement, SEC-19 spanning three phases)
- `.planning/REQUIREMENTS.md` — SEC-13, SEC-14, SEC-15, SEC-16, SEC-17, SEC-19, SEC-20

### Locked decisions
- `.planning/decisions/0065-chrono-chrono-tz-disposition.md` — the `chrono` exception terms and the
  spike's timebox and pass bar; amended by D-08
- `.planning/decisions/0024-rustsec-exception-governance.md` — the register schema every row follows
- `.planning/phases/59-owner-decisions-gate-repair/59-CONTEXT.md` — D-02, D-04, D-10 to D-14, D-20
  to D-22 (row re-dating, house rules, `chrono` disposition)
- `.planning/phases/63-sqlx-0-9-msrv-1-94/63-CONTEXT.md` — what Phase 63 left for this phase (the
  lockfile bumps, the `from_pool` row)
- `.planning/phases/60-rmcp-3-migration/60-CONTEXT.md` — the `rmcp` `MIGRATION.md` row this phase
  verifies

### Research
- `.planning/research/SUMMARY.md` — the `utoipa` trial result, Disagreements 2 (`chrono-tz`), 9
  (`event-listener`) and 10 (`paste`)
- `.planning/research/STACK.md` — the compile trial and the `croner` 5 + `jiff` proposal
- `.planning/research/PITFALLS.md` — `croner` generic over chrono `TimeZone`; dependency majors in
  public signatures

### Register and gates
- `SECURITY-EXCEPTIONS.md` — the governance record; rows for `zip`, `chrono`, `chrono-tz`, `paste`
- `.cargo/audit.toml` — the `cargo-audit` suppression mirror
- `deny.toml` — the `cargo-deny` suppression mirror (`all-features = true`)
- `scripts/check-advisory-register.sh` — the three-file agreement and `Cargo.lock` liveness guard
- `Makefile` — `security`, `audit`, `deny`, `check-advisory-register`,
  `check-workflow-suppressions`, `openapi`
- `.github/workflows/ci.yml` — the `osv-scanner` job (annotate-only) and the OpenAPI client
  generation job

### OpenAPI
- `crates/paladin-web/openapi.json` — the committed baseline that gets regenerated
- `crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` — the frozen v0.9 golden; must not change
- `crates/paladin-web/tests/openapi_golden_v0_9.rs` — the golden test
- `crates/paladin-web/src/openapi.rs` — the spec assembly
- `crates/paladin-web/Cargo.toml` — the three `utoipa` crate requirements

### Cron
- `crates/paladin-storage/src/cron.rs` — the spike's only source file
- `Cargo.toml` — the `croner`, `chrono-tz` and `chrono` workspace entries

### Migration notes
- `MIGRATION.md` — §12.1 (behavioural changes), §12.2 (Rust API changes), §12.3 (toolchain and
  dependencies), §12.6 (HTTP API)

### Folded todos
- `.planning/todos/pending/2026-11-18-security-advisory-upgrade.md`
- `.planning/todos/pending/2026-11-05-osv-scanner-alerts-23-25-no-governing-exception.md`

</canonical_refs>

<code_context>
## Existing Code Insights

Measured on 2026-12-08 at the head of Phase 63.

### Reusable Assets
- `make openapi` regenerates `crates/paladin-web/openapi.json` through the
  `openapi_matches_committed_baseline` test with `UPDATE_OPENAPI=1`.
- `scripts/check-advisory-register.sh` already fails on a row whose crate is not in `Cargo.lock`,
  so a stale row cannot survive the commit that removes its crate.
- The phase evidence-file pattern (`63-CI-EVIDENCE.md`, `63-NEGATIVE-RUNS.md`,
  `62-SEMVER-MEASUREMENT.md`) is the model for `64-SPEC-DIFF.md` and the close-out tables.
- `cron.rs` wraps every `croner` / `chrono_tz` error into its own `CronParseError`, so the spike's
  blast radius is one file with four public items (`cron_field_count`, `parse_run_cron`,
  `RunCron::next_after`, `CronParseError`).

### Established Patterns
- Three mirrored files per suppression, with `SECURITY-EXCEPTIONS.md` as the governance record.
- The register today carries failing advisories only. Unsound warnings have no rows; D-12 adds rows
  only for warnings a bump cannot clear.
- Guards are proven red on a planted defect, with the negative run recorded.

### Integration Points
- Locked versions now: `utoipa` 5.5.0, `utoipa-axum` 0.2.0, `utoipa-swagger-ui` 9.0.2 (feature
  `vendored`), `zip` 3.0.0, `chrono` 0.4.44, `chrono-tz` 0.10.4, `croner` 2.2.0, `event-listener`
  5.4.1, `rustix` 1.1.4, `scc` 2.4.0, `paste` 1.0.15, `serial_test` 3.4.0. `jiff` is already locked
  twice (0.2.27 and 1.1.0).
- `croner` 2.2 is both a direct workspace dependency and a dependency of `tokio-cron-scheduler`.
- `RunCron` holds a `chrono_tz::Tz`, and `parse_run_cron` parses the zone with
  `chrono_tz::Tz::from_str`; `next_after` maps `croner::errors::CronError::TimeSearchLimitExceeded`
  to `CronParseError::NoNextOccurrence`. The research did not verify that mapping under `croner` 5.
- The `osv-scanner` CI job is `continue-on-error` and uploads SARIF; it does not gate a merge.
- CI generates a Python client from `openapi.json` (`openapi-generator-cli` v7.25.0), so a spec the
  generator rejects fails CI independently of the baseline test.

</code_context>

<specifics>
## Specific Ideas

- The owner wants a wire-visible spec change to stop the work, not to be documented after the fact.
- The owner wants to see a DST difference before it is rejected, because the new behaviour might be
  the more correct one. This is the single place where ADR-0065's hard stop is softened.
- The owner chose to make unsound warnings fail the gate in this phase, so a new one cannot sit
  unnoticed the way these three did since November.

</specifics>

<deferred>
## Deferred Ideas

- A standing guard that fails when a public signature names a third-party crate whose major changed
  without a `MIGRATION.md` row. Not taken (D-17); it would be a new gate and is hard to make
  precise.
- Failing `make security` on yanked or notice-class `cargo-audit` warnings. Not taken (D-13 covers
  the unsound class only).
- An `osv-scanner.toml` ignore file as a fourth mirrored suppression surface. Not taken (D-16).
- A consumer-facing `MIGRATION.md` §12.6 note for a reorder-only spec change, and a before / after
  diff of the generated Python client. Not taken (D-03, D-04).
- Making the `osv-scanner` CI job blocking.

### Reviewed Todos (not folded)
The todo matcher returned 40 candidates. Only the two folded above declare `resolves_phase: 64`.
The other 38 matched on shared keywords (`review`, `phases`, `register`, `close`) and belong to
other areas (CLI, storage, docs, test hygiene, treasurer, z.ai); none was folded.

</deferred>

---

*Phase: 64-utoipa Trio & Advisory Register Close-Out*
*Context gathered: 2026-12-08*
