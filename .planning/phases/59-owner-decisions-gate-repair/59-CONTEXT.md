# Phase 59: Owner Decisions & Gate Repair - Context

**Gathered:** 2026-12-02
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 59 puts the decisions v0.12.0's migrations depend on on record, and repairs the project's own
gates so they can see, and can fail on, the deliberate breaks and dependency changes that follow.

It delivers (SEC-06, SEC-18, GATE-01..GATE-09):

- Three ADRs: the MSRV raise to 1.94, the `chrono` / `chrono-tz` disposition, the `rmcp` pin policy.
- `MIGRATION.md` section 12 with a 12.2 deliberate-break register that
  `scripts/check-migration-allowlist.sh` reads, and that script failing on a missing or renamed
  heading.
- Repairs to `check-findings-log.sh`, the crate-wide-allow mirror, the release-body size-fit write
  handling, `check-advisory-register.sh` (patched-range and `review_date` checks), the
  version-string check (MSRV literal), and `check-gates` (key-shape scan, first-log-line credential
  probe). Each is shown red on its own planted defect.
- The semver baseline re-pinned to the published `0.11.1`, with the required-check rename sequenced
  with the maintainer.
- Every lapsing exception row retired or re-dated with a written reason.

It does **not** perform any migration. No dependency version moves in this phase (`rmcp`, `sqlx`,
`utoipa`, MSRV literals and the `chrono-tz` spike all belong to Phases 60, 63 and 64), and no
exception row is cleared by a drive-by upgrade.

</domain>

<decisions>
## Implementation Decisions

### Carried forward (decided at scoping 2026-12-02, not re-opened)
- **D-01:** MSRV rises from 1.88 to 1.94. Phase 59 writes the ADR; the literals move in Phase 63.
  — **Reversibility:** one-way — a published minimum toolchain raise is a consumer-visible contract
  stated in `MIGRATION.md`; lowering it again would need `sqlx` back on 0.8.
- **D-02:** `chrono` stays on 0.4.x under a governed unmaintained-crate exception. `chrono-tz` gets
  a timeboxed replacement spike with a governed exception as the fallback.
- **D-03:** Base-layer Option C, PR #68 Linux-only with the researched gaps closed, and vision /
  `response_format` / reasoning summaries / local `token_count` in scope. These are recorded in the
  roadmap and need no Phase 59 artifact beyond what the ADRs cite.
- **D-04:** House rules from Phases 52-58 apply unchanged: every guard change is proven red on a
  planted defect before it is shown green, guards are offline, a missing input is a named failure
  and never a silently-empty pass, and each guard's regression test lives in
  `tests/scripts/*_test.sh`.

### ADR shape
- **D-05:** Three separate ADRs, not one combined record: ADR-0064 (MSRV 1.94), ADR-0065
  (`chrono` / `chrono-tz` disposition), ADR-0066 (`rmcp` pin policy). The last ADR in
  `.planning/decisions/` is 0063; confirm the numbers are still free at plan time.
- **D-06:** Each ADR is committed before the phase that depends on it opens: ADR-0066 before
  Phase 60, ADR-0064 before Phase 63, ADR-0065 before Phase 64.

### rmcp pin policy (ADR-0066)
- **D-07:** `rmcp` is pinned with a caret requirement `"3.12"` once it moves to 3.x. The floor is
  3.12.0 and `Cargo.lock` holds the exact version. The exact-pin habit (`=2.1.0` today) ends for
  `rmcp`, so a future 3.x advisory fix is a lockfile bump rather than a Paladin release.
  — **Reversibility:** costly — returning to an exact pin later means a manifest edit and a release
  for every `rmcp` patch consumers need.
- **D-08:** The ADR covers `rmcp` only. It is not a workspace-wide pin rule. The other exact pins
  (`fastembed =7.1.0`, `ort =2.0.0-rc.13`) are named as out of its scope and are settled in
  Phase 68.
- **D-09:** No new guard script for `rmcp`. The ADR states the rules (the `auth` feature stays off;
  no custom Streamable HTTP client that bypasses rmcp's size caps), and enforcement is GATE-06's
  locked-version-against-patched-range check plus Phase 60's tests (SEC-08, SEC-09).

### Exception-row re-dating (SEC-18, GATE-06)
- **D-10:** Scope is wider than the roadmap's "twelve rows plus two `rmcp` rows". Eleven rows carry
  a free-text `review_date` of the form "... or the first planning day of the v0.12.0 / next
  milestone, whichever is earlier", and that day was 2026-12-02. All eleven are due now:
  `rmcp` x2 (RUSTSEC-2026-0457, -0462), `libsqlite3-sys` (-0459), `zip` x6 (-0367, -0368, -0369,
  -0429, -0545, -0548), `chrono` (-0543), `chrono-tz` (-0555). Together with the twelve rows dated
  2026-12-31, all 23 register rows are touched.
- **D-11:** Each of the eleven interim rows is re-dated in Phase 59 with a written reason that names
  the phase that deletes it (`rmcp`: 60, `libsqlite3-sys`: 63, `zip`: 64, `chrono` / `chrono-tz`:
  ADR-0065 and Phase 64). This milestone's planning counts as the review those rows asked for. The
  date check lands green in Phase 59; it is not held back to land with Phase 60's deletion.
- **D-12:** Dates are set per row by owning phase, not as one shared date. A row a v0.12.0 phase
  retires (`rmcp`, `libsqlite3-sys`, `zip`, `rsa`, `paste`) gets a date shortly after that phase is
  expected to land, so a slipped migration turns the guard red. `rsa` and `paste` are re-dated now
  and deleted by the commit that moves the lock.
- **D-13:** `review_date` holds a plain ISO date (`YYYY-MM-DD`) and nothing else. The check fails on
  any value it cannot parse as a date, and on a date that has passed. The "or the first planning day
  of ..." conditions move into the existing `revisit_condition` field.
- **D-14:** The ten 2026-12-31 rows that no v0.12.0 phase retires (`tokio-tar`, `lopdf`,
  `quick-xml` x2, `smartstring`, `dotenv`, `fxhash`, `number_prefix`, `rustls-pemfile`,
  `unsafe-libyaml`) are each re-measured before they are re-dated: confirm the dependency path with
  `cargo tree`, check whether a patched or replacement version now exists, and update
  `why_not_fixable` if it changed. The written reason records what was measured and when. A row
  whose fix has become a plain lockfile bump is retired instead of re-dated. That is the only way a
  row leaves in this phase; no migrations to clear rows.
- **D-15:** Those long-lived rows are dated about six months out (around 2027-06-30), staggered
  over a few dates by dependency family so they do not all lapse on one day again.
- **D-16:** Every row change is mirrored across `SECURITY-EXCEPTIONS.md`, `deny.toml` and
  `.cargo/audit.toml` in the same commit, as ADR-0024 and the existing guard already require.

### Semver check naming and re-pin (GATE-07)
- **D-17:** The required check is renamed to the version-free `Semver Checks`, not
  `Semver Checks (vs v0.11.1)`. This departs from the requirement's "job name" wording on purpose:
  after one last ruleset edit, no later re-pin (SHIP-14's post-tag re-pin included) needs the
  maintainer to edit the ruleset. `SEMVER_BASELINE_VERSION` in `scripts/check-semver.sh` stays the
  single source of the baseline, and the version stays visible in the job's log and notice line.
  — **Reversibility:** costly — putting a version back in the name later repeats the
  maintainer-sequenced ruleset rename.
- **D-18:** The rename is bridged across two pull requests with a maintainer checkpoint between
  them:
  1. PR 1 re-pins `SEMVER_BASELINE_VERSION` to `0.11.1` and adds a job named `Semver Checks`, while
     the existing `Semver Checks (vs v0.11.0)` job keeps reporting.
  2. Maintainer checkpoint: after PR 1 merges, the maintainer swaps the required context in the
     live ruleset from the old name to `Semver Checks`.
  3. PR 2 deletes the old-named job and updates the committed record
     (`.github/rulesets/protect-main-branch.json`) and the docs that name the context.
  At no point is a context required while nothing reports it.
- **D-19:** During the bridge both job names run the one script at the one baseline (`0.11.1`).
  There is no override path that keeps the old-named job on `0.11.0`; its name is briefly
  inaccurate and that is accepted.

### chrono / chrono-tz disposition (ADR-0065)
- **D-20:** The `chrono` exception (RUSTSEC-2026-0543) carries event triggers and a dated review.
  The decision is re-opened when a maintained fork or successor release is announced, when a
  vulnerability-class advisory lands against `chrono`, or when `sqlx`, `croner` or another direct
  dependency drops `chrono`. It also carries a plain review date about six months out so the guard
  forces a look if nothing happens. The ADR does **not** commit a future milestone to moving the
  workspace off `chrono`.
- **D-21:** The `croner` 5 + `jiff` spike in `crates/paladin-storage/src/cron.rs` runs in Phase 64
  (SEC-16), under terms ADR-0065 fixes now. The timebox is one plan, one session, with a hard stop:
  if the replacement is not green by the end of that plan, the fallback exception is written and
  the spike branch is dropped. No second attempt in v0.12.0.
- **D-22:** The spike is taken only if it is behaviour-identical: `chrono-tz` leaves `Cargo.lock`,
  `clippy -D warnings` is clean, the existing `cron.rs` tests pass unchanged, DST-gap / overlap and
  unknown-timezone cases map to the same typed errors, and no public signature changes. Anything
  less falls back to the governed exception with a stale-tzdata note. Falling back is a valid
  outcome, not a failure.

### Claude's Discretion
- GATE-08: which key shapes the tracked-tree scan matches, how test fixtures and documented
  placeholders are exempted, and what the first-log-line credential probe inspects.
- GATE-01 / GATE-02: whether `check-migration-allowlist.sh` targets section 12.2 by a hard-coded
  heading or derives the section from the workspace version. Either way a missing or renamed
  heading must fail.
- GATE-09: the exact list of files and patterns the MSRV literal check covers (manifest, CI jobs,
  Dockerfiles, devcontainers, docs). The check lands while the workspace value is still 1.88, so it
  must be green at 1.88 and red on a planted disagreement. The `MSRV (Rust 1.88)` CI job name is
  not a required context; treat it as a covered literal and leave the rename to Phase 63.
- GATE-06: whether the date check also warns ahead of a lapse. A warning must not fail the run.
- The exact per-row dates under D-12 and D-15, and the wording of each written reason.
- Plan and wave breakdown, as long as the maintainer checkpoint in D-18 is an explicit human
  checkpoint and nothing lands red.

### Folded Todos
The todo matcher scored all 47 pending todos equally, so it was not used as a signal. The six todos
whose frontmatter carries `resolves_phase: 59` are folded; each is already mapped to a requirement.

- **check-migration-allowlist passes on a missing heading** (52 WR-02) → GATE-02.
  `.planning/todos/pending/2026-11-05-migration-allowlist-check-passes-on-missing-heading.md`
- **findings-log check drops a malformed `### DF-` heading** (56 WR-01) → GATE-03.
  `.planning/todos/pending/2026-11-05-findings-log-check-drops-malformed-df-heading.md`
- **findings-log check accepts vacuous dispositions** (56 WR-02) → GATE-03.
  `.planning/todos/pending/2026-11-05-findings-log-check-accepts-vacuous-dispositions.md`
- **crate-wide-allow mirror blind spots** (52 WR-03) → GATE-04.
  `.planning/todos/pending/2026-11-05-crate-wide-allow-mirror-blind-spots.md`
- **release-body-fit write failures suppressed under `set -e`** (52 WR-01) → GATE-05.
  `.planning/todos/pending/2026-11-05-release-body-fit-set-e-suppressed-write-failures.md`
- **re-pin the semver baseline to 0.11.1** (R-78) → GATE-07, with D-17..D-19 changing the target
  name from the todo's "renamed together" to a version-free name over a two-PR bridge.
  `.planning/todos/pending/2026-11-05-repin-semver-baseline-to-0-11-1.md`

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase definition
- `.planning/ROADMAP.md` § "Phase 59: Owner Decisions & Gate Repair" — goal, five success criteria,
  scope notes (GATE-06 sequencing hazard, GATE-07 human checkpoint, SEC-18 calendar reason)
- `.planning/REQUIREMENTS.md` § "Gate Repair (GATE)" and § "Security Upgrade (SEC)" — GATE-01..09,
  SEC-06, SEC-18

### Research (2026-12-02)
- `.planning/research/SUMMARY.md` — "Phase A", Disagreements 2 (chrono-tz) and 5 (rmcp pin),
  "Owner Decisions Required" items 1, 3, 4, 10, 11
- `.planning/research/STACK.md` — compile-trialled `rmcp` `"3.12"` caret, `croner` 5 + `jiff`
  proposal (not compile-tested), MSRV finding for `sqlx` 0.9
- `.planning/research/PITFALLS.md` — Pitfall 3 (register hygiene, decorative `review_date`),
  Pitfall 5 (gates that cannot see or cannot fail), Pitfall 6 (rmcp re-introduction paths)
- `.planning/research/ARCHITECTURE.md` — gate scaffolding step 0, the three deliberate breaks

### Governance and ADRs
- `.planning/decisions/0024-rustsec-exception-governance.md` — register schema (eleven fields),
  mirroring rule across the three files
- `.planning/decisions/0036-audit-suppression-single-source-topology.md` — which file is the source
  for which suppression set
- `.planning/decisions/0044-branch-protection-posture.md` — required-check posture the rename must
  respect
- `.planning/decisions/0063-thread-and-job-tenant-visibility.md` — most recent ADR; format to follow
  (Status / Context / Decision / Consequences / Evidence)
- `SECURITY-EXCEPTIONS.md` — the 23-row machine-readable register
- `deny.toml`, `.cargo/audit.toml` — the two mirrored suppression surfaces

### Migration register
- `MIGRATION.md` § 11 (11.2 in particular) — the shape section 12 and 12.2 follow
- `.cargo/semver-checks-allowlist.toml` — the allowlist set-equal to the register

### Semver check and branch protection
- `scripts/check-semver.sh` — `SEMVER_BASELINE_VERSION` (line 86)
- `.github/workflows/ci.yml` — `semver` job (name at line 409), `msrv` job
- `.github/rulesets/protect-main-branch.json` — committed record of the required context (line 159)
- `docs/src/appendix/branch-protection.md`, `docs/src/appendix/release-checklist.md`,
  `docs/src/appendix/release-automation.md`, `docs/src/deployment/cicd.md` — docs naming the
  context

### Prior phase context (house patterns for guards and maintainer checkpoints)
- `.planning/milestones/v0.11.1-phases/58-crate-release/58-CONTEXT.md`
- `.planning/milestones/v0.11.1-phases/57-register-hygiene-close-out/57-CONTEXT.md`

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `scripts/check-migration-allowlist.sh`: already has `MIGRATION_FILE` / `ALLOWLIST_FILE` /
  `MANIFEST_ROOT` fixture seams, so a planted-defect test can point it at fixtures without touching
  the tree. It reads only § 11.2 today and carries the crate-wide-allow mirror (GATE-04).
- `scripts/check-advisory-register.sh`: three clauses today (class-set equality, register coverage
  both ways, crate liveness). It is read-only, parses the register with `tomllib`, and reports every
  failure rather than stopping at the first. GATE-06 adds two clauses in the same style.
- `scripts/check-version-strings.sh`: the existing version-string gate GATE-09 extends to the MSRV
  literal.
- `scripts/release-body-fit.sh`, `scripts/check-findings-log.sh`: the GATE-05 and GATE-03 targets.
- `make test-shell-guards`: globs `tests/scripts/*_test.sh`, so a new guard test is picked up
  without a list edit, and an empty glob is a named failure.

### Established Patterns
- `make check-gates` members are offline and fast; guards that build or need the network stay out
  of it (see the "Deliberately NOT part of check-gates" comments in `Makefile`). GATE-08's two
  probes must fit that rule.
- The workspace MSRV has a single source: `workspace.package.rust-version = "1.88"` in `Cargo.toml`
  (line 18), inherited by every crate.
- Exception rows are removed in the same commit that moves the lock, across all three mirrored
  files.

### Integration Points
- `SECURITY-EXCEPTIONS.md` register block between the `BEGIN MACHINE-READABLE REGISTER` markers:
  twelve rows with `review_date = "2026-12-31"`, eleven with free text.
- `Makefile` `check-gates` target (line 285) — where the GATE-08 probes join.
- `.github/workflows/ci.yml` line 173 region — the `License & Dependency Policy` job runs some
  guards as its own steps and does not call `make check-gates`, so a new guard may need a CI step
  of its own.
- `.planning/decisions/` — ADR-0064..0066 land here.

</code_context>

<specifics>
## Specific Ideas

- The semver check name must never again require a ruleset edit to re-pin; that is the point of
  dropping the version from it.
- The register's `review_date` must stop being decorative: a date the guard can parse and enforce,
  with conditions kept in `revisit_condition`.
- A re-dated row earns its date by measurement, not by a one-line reason.
- The spike has one shot; a clean fallback to the exception is an acceptable result.

</specifics>

<deferred>
## Deferred Ideas

- **Mechanical check that `rmcp`'s `auth` feature is off** — considered and not taken for Phase 59
  (D-09). If wanted later it is a new gate and belongs with Phase 60.
- **Workspace-wide pin policy ADR** (caret by default, exact only with a reason and a review
  trigger) — not taken; ADR-0066 covers `rmcp` only (D-08).
- **A milestone commitment to move the workspace off `chrono`** — not taken (D-20); the event
  triggers re-open the question.

### Reviewed Todos (not folded)
The other 41 pending todos were matched by the tool on generic keywords only. Each already has an
owning phase in the roadmap (60-71) or the repo maintainer as owner, and none is in Phase 59's
scope.

</deferred>

---

*Phase: 59-Owner Decisions & Gate Repair*
*Context gathered: 2026-12-02*
