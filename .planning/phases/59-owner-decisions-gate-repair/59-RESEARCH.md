# Phase 59: Owner Decisions & Gate Repair - Research

**Researched:** 2026-12-02
**Domain:** Release-gate shell/Python guards, RustSec exception-register governance, GitHub required-check sequencing, ADR authoring. No Rust code changes.
**Confidence:** HIGH for tree facts and registry/advisory measurements; MEDIUM for GATE-08 probe design and per-row dates (both are Claude's-discretion choices).

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Carried forward (decided at scoping 2026-12-02, not re-opened)**
- **D-01:** MSRV rises from 1.88 to 1.94. Phase 59 writes the ADR; the literals move in Phase 63. — **Reversibility:** one-way — a published minimum toolchain raise is a consumer-visible contract stated in `MIGRATION.md`; lowering it again would need `sqlx` back on 0.8.
- **D-02:** `chrono` stays on 0.4.x under a governed unmaintained-crate exception. `chrono-tz` gets a timeboxed replacement spike with a governed exception as the fallback.
- **D-03:** Base-layer Option C, PR #68 Linux-only with the researched gaps closed, and vision / `response_format` / reasoning summaries / local `token_count` in scope. These are recorded in the roadmap and need no Phase 59 artifact beyond what the ADRs cite.
- **D-04:** House rules from Phases 52-58 apply unchanged: every guard change is proven red on a planted defect before it is shown green, guards are offline, a missing input is a named failure and never a silently-empty pass, and each guard's regression test lives in `tests/scripts/*_test.sh`.

**ADR shape**
- **D-05:** Three separate ADRs, not one combined record: ADR-0064 (MSRV 1.94), ADR-0065 (`chrono` / `chrono-tz` disposition), ADR-0066 (`rmcp` pin policy). The last ADR in `.planning/decisions/` is 0063; confirm the numbers are still free at plan time.
- **D-06:** Each ADR is committed before the phase that depends on it opens: ADR-0066 before Phase 60, ADR-0064 before Phase 63, ADR-0065 before Phase 64.

**rmcp pin policy (ADR-0066)**
- **D-07:** `rmcp` is pinned with a caret requirement `"3.12"` once it moves to 3.x. The floor is 3.12.0 and `Cargo.lock` holds the exact version. The exact-pin habit (`=2.1.0` today) ends for `rmcp`, so a future 3.x advisory fix is a lockfile bump rather than a Paladin release. — **Reversibility:** costly — returning to an exact pin later means a manifest edit and a release for every `rmcp` patch consumers need.
- **D-08:** The ADR covers `rmcp` only. It is not a workspace-wide pin rule. The other exact pins (`fastembed =7.1.0`, `ort =2.0.0-rc.13`) are named as out of its scope and are settled in Phase 68.
- **D-09:** No new guard script for `rmcp`. The ADR states the rules (the `auth` feature stays off; no custom Streamable HTTP client that bypasses rmcp's size caps), and enforcement is GATE-06's locked-version-against-patched-range check plus Phase 60's tests (SEC-08, SEC-09).

**Exception-row re-dating (SEC-18, GATE-06)**
- **D-10:** Scope is wider than the roadmap's "twelve rows plus two `rmcp` rows". Eleven rows carry a free-text `review_date` of the form "... or the first planning day of the v0.12.0 / next milestone, whichever is earlier", and that day was 2026-12-02. All eleven are due now: `rmcp` x2 (RUSTSEC-2026-0457, -0462), `libsqlite3-sys` (-0459), `zip` x6 (-0367, -0368, -0369, -0429, -0545, -0548), `chrono` (-0543), `chrono-tz` (-0555). Together with the twelve rows dated 2026-12-31, all 23 register rows are touched.
- **D-11:** Each of the eleven interim rows is re-dated in Phase 59 with a written reason that names the phase that deletes it (`rmcp`: 60, `libsqlite3-sys`: 63, `zip`: 64, `chrono` / `chrono-tz`: ADR-0065 and Phase 64). This milestone's planning counts as the review those rows asked for. The date check lands green in Phase 59; it is not held back to land with Phase 60's deletion.
- **D-12:** Dates are set per row by owning phase, not as one shared date. A row a v0.12.0 phase retires (`rmcp`, `libsqlite3-sys`, `zip`, `rsa`, `paste`) gets a date shortly after that phase is expected to land, so a slipped migration turns the guard red. `rsa` and `paste` are re-dated now and deleted by the commit that moves the lock.
- **D-13:** `review_date` holds a plain ISO date (`YYYY-MM-DD`) and nothing else. The check fails on any value it cannot parse as a date, and on a date that has passed. The "or the first planning day of ..." conditions move into the existing `revisit_condition` field.
- **D-14:** The ten 2026-12-31 rows that no v0.12.0 phase retires (`tokio-tar`, `lopdf`, `quick-xml` x2, `smartstring`, `dotenv`, `fxhash`, `number_prefix`, `rustls-pemfile`, `unsafe-libyaml`) are each re-measured before they are re-dated: confirm the dependency path with `cargo tree`, check whether a patched or replacement version now exists, and update `why_not_fixable` if it changed. The written reason records what was measured and when. A row whose fix has become a plain lockfile bump is retired instead of re-dated. That is the only way a row leaves in this phase; no migrations to clear rows.
- **D-15:** Those long-lived rows are dated about six months out (around 2027-06-30), staggered over a few dates by dependency family so they do not all lapse on one day again.
- **D-16:** Every row change is mirrored across `SECURITY-EXCEPTIONS.md`, `deny.toml` and `.cargo/audit.toml` in the same commit, as ADR-0024 and the existing guard already require.

**Semver check naming and re-pin (GATE-07)**
- **D-17:** The required check is renamed to the version-free `Semver Checks`, not `Semver Checks (vs v0.11.1)`. This departs from the requirement's "job name" wording on purpose: after one last ruleset edit, no later re-pin (SHIP-14's post-tag re-pin included) needs the maintainer to edit the ruleset. `SEMVER_BASELINE_VERSION` in `scripts/check-semver.sh` stays the single source of the baseline, and the version stays visible in the job's log and notice line. — **Reversibility:** costly — putting a version back in the name later repeats the maintainer-sequenced ruleset rename.
- **D-18:** The rename is bridged across two pull requests with a maintainer checkpoint between them: (1) PR 1 re-pins `SEMVER_BASELINE_VERSION` to `0.11.1` and adds a job named `Semver Checks`, while the existing `Semver Checks (vs v0.11.0)` job keeps reporting. (2) Maintainer checkpoint: after PR 1 merges, the maintainer swaps the required context in the live ruleset from the old name to `Semver Checks`. (3) PR 2 deletes the old-named job and updates the committed record (`.github/rulesets/protect-main-branch.json`) and the docs that name the context. At no point is a context required while nothing reports it.
- **D-19:** During the bridge both job names run the one script at the one baseline (`0.11.1`). There is no override path that keeps the old-named job on `0.11.0`; its name is briefly inaccurate and that is accepted.

**chrono / chrono-tz disposition (ADR-0065)**
- **D-20:** The `chrono` exception (RUSTSEC-2026-0543) carries event triggers and a dated review. The decision is re-opened when a maintained fork or successor release is announced, when a vulnerability-class advisory lands against `chrono`, or when `sqlx`, `croner` or another direct dependency drops `chrono`. It also carries a plain review date about six months out so the guard forces a look if nothing happens. The ADR does **not** commit a future milestone to moving the workspace off `chrono`.
- **D-21:** The `croner` 5 + `jiff` spike in `crates/paladin-storage/src/cron.rs` runs in Phase 64 (SEC-16), under terms ADR-0065 fixes now. The timebox is one plan, one session, with a hard stop: if the replacement is not green by the end of that plan, the fallback exception is written and the spike branch is dropped. No second attempt in v0.12.0.
- **D-22:** The spike is taken only if it is behaviour-identical: `chrono-tz` leaves `Cargo.lock`, `clippy -D warnings` is clean, the existing `cron.rs` tests pass unchanged, DST-gap / overlap and unknown-timezone cases map to the same typed errors, and no public signature changes. Anything less falls back to the governed exception with a stale-tzdata note. Falling back is a valid outcome, not a failure.

### Claude's Discretion
- GATE-08: which key shapes the tracked-tree scan matches, how test fixtures and documented placeholders are exempted, and what the first-log-line credential probe inspects.
- GATE-01 / GATE-02: whether `check-migration-allowlist.sh` targets section 12.2 by a hard-coded heading or derives the section from the workspace version. Either way a missing or renamed heading must fail.
- GATE-09: the exact list of files and patterns the MSRV literal check covers (manifest, CI jobs, Dockerfiles, devcontainers, docs). The check lands while the workspace value is still 1.88, so it must be green at 1.88 and red on a planted disagreement. The `MSRV (Rust 1.88)` CI job name is not a required context; treat it as a covered literal and leave the rename to Phase 63.
- GATE-06: whether the date check also warns ahead of a lapse. A warning must not fail the run.
- The exact per-row dates under D-12 and D-15, and the wording of each written reason.
- Plan and wave breakdown, as long as the maintainer checkpoint in D-18 is an explicit human checkpoint and nothing lands red.

### Deferred Ideas (OUT OF SCOPE)
- **Mechanical check that `rmcp`'s `auth` feature is off** — considered and not taken for Phase 59 (D-09). If wanted later it is a new gate and belongs with Phase 60.
- **Workspace-wide pin policy ADR** (caret by default, exact only with a reason and a review trigger) — not taken; ADR-0066 covers `rmcp` only (D-08).
- **A milestone commitment to move the workspace off `chrono`** — not taken (D-20); the event triggers re-open the question.
- Reviewed todos not folded: the other 41 pending todos have owning phases 60-71 or the maintainer; none is in Phase 59's scope.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| SEC-06 | ADRs record the MSRV raise to 1.94, the `chrono`/`chrono-tz` disposition and the `rmcp` pin policy before the migrations they govern | ADR facts verified: `sqlx` 0.9.0/0.9.1 `rust_version = 1.94.0`; `rmcp` 3.12.0 MSRV 1.88; advisory fix versions; numbering 0064-0066 free; PROMOTION.md index convention (Section "ADR authoring") |
| SEC-18 | Each of the twelve rows lapsing 2026-12-31 is retired or re-dated with a written reason | Per-row `cargo tree` paths, upstream fix availability and stale `why_not_fixable` text measured 2026-12-02; proposed dates (Section "SEC-18 measurement") |
| GATE-01 | `MIGRATION.md` section 12 with a 12.2 register; `check-migration-allowlist.sh` (with its test) reads 12.2 | Script and harness read in full; re-point plan and the 12f/real-tree case that must move (Section "GATE-01/02/04") |
| GATE-02 | The script fails when its target heading is missing or renamed, red on a planted defect | Exactly-one-heading check for the open and terminator headings; seam names; defect reproduced in 52-REVIEW |
| GATE-03 | `check-findings-log.sh` fails on a malformed `### DF-` heading and on vacuous final dispositions | Defects located by line; strict rules pre-measured against the real 36-entry log (still passes) |
| GATE-04 | Crate-wide-allow mirror detects `warn`, workspace-metadata and non-double-quoted forms | Replace the awk scan with `tomllib`; forms enumerated; workspace-table decision |
| GATE-05 | Write failures in the release-body size-fit functions fail the release run | Unchecked statements named (file:function); failure reproduced; root-user test pitfall |
| GATE-06 | Register guard fails on locked-version-in-patched-range and on a passed `review_date` | Register has no patched data (schema addition needed); patched/unaffected values for all 23 rows fetched; multi-version crate pitfall (`quick-xml`) |
| GATE-07 | Semver baseline re-pinned to published 0.11.1; required-check rename sequenced with maintainer | 0.11.1 verified on crates.io for all 12; live ruleset read back; `check-workflow-triggers.sh` couples ruleset JSON to job names; two-PR bridge mechanics |
| GATE-08 | `check-gates` runs a tracked-tree key-shape scan and a first-log-line credential probe | Gap verified (gitleaks hook scans staged only); candidate shapes measured over the tracked tree; offline-probe design |
| GATE-09 | MSRV literal covered by a version-string check | Full literal inventory; equality vs floor semantics; false-positive traps (`0.1.88`, `1.88.0` transcripts, `rust:1.93` Dockerfiles) |
</phase_requirements>

## Project Constraints (from CLAUDE.md)

- **TDD, red first.** Phase 59 touches no Rust, so the "failing test first" rule is applied to the shell harnesses: commit or run the planted-defect case red, then the fix, then green (this is also D-04).
- Conventional commits; commit message format with `-m` flags; **stop after each major task and wait for the go-ahead** (the D-18 maintainer checkpoint is an explicit stop).
- Before committing a parent task: `cargo test`, `cargo fmt --check`, `cargo clippy`, `make api-surface`. None of the Phase 59 deliverables change the Rust public surface, so `make api-surface` must stay unchanged (a diff there is a defect in the plan). `make clean-code` is still run.
- **Security:** `make security` (cargo-audit + cargo-deny) and `cargo clippy -- -D warnings` on new/modified code, plus the manual credential-handling review (`security.instructions.md`). Re-dating register rows must keep `make security` green. CodeQL stays advisory-only. **Do not reintroduce Snyk** and do not record a phase as blocked on it.
- Dependencies flow inward; Medieval Military terms in code/docs/comments where a domain term applies (scripts and ADRs here are tooling, so mostly n/a).
- Coverage floor 82 percent workspace line coverage is a Rust-code gate and is not exercised by this phase.
- Avoid `unwrap()`/`expect()`/`panic!` in library code: n/a (no Rust).

## Summary

Phase 59 is entirely script, CI, register and documentation work. Every deliverable is a small edit to an existing guard or file, so the planning risk is not technology, it is **sequencing and false-green traps**. Five facts found by reading the tree change how the plan must be shaped:

1. **`check-advisory-register.sh` has no regression test and no path or clock seam** (`tests/scripts/` has no `check-advisory-register_test.sh`; the script hard-codes four paths and has no `today` input). D-04 (red on a planted defect) is impossible for GATE-06 until both exist. The register also carries **no patched-range data at all**, so the "locked version inside the patched range" clause needs a schema addition (`patched`, optionally `unaffected`, copied from the RustSec `[versions]` table; all 23 values are tabulated below). The comparison must be "every locked version of the crate is patched", not "any": `quick-xml` has two locked versions (0.32.0 vulnerable, 0.41.0 patched), so an "any" rule is red on the real tree today.
2. **Seven of the ten long-lived rows have a stale `why_not_fixable`.** A fix exists upstream today for `quick-xml` x2 and `smartstring` (rust-s3 0.38+), `lopdf` (pdf-extract 0.12), `tokio-tar` and half of `rustls-pemfile` (testcontainers 0.27+), `number_prefix` (indicatif 0.18), `fxhash` (scraper 0.29), and `dotenv` has `dotenvy`. **None is a plain lockfile bump** (each manifest requirement must move), so D-14's retire rule retires zero rows, but the written reasons must be corrected. `unsafe-libyaml` is genuinely unchanged.
3. **The semver rename is coupled to a guard.** `check-workflow-triggers.sh` clause 3 fails when a ruleset context in `protect-main-branch.json` does not resolve to a job name in `ci.yml`. PR 1 must therefore leave the JSON alone (old job still exists), and PR 2 must change the JSON and delete the old job in the same commit. The live ruleset (read back 2026-12-02) has 46 contexts including `Semver Checks (vs v0.11.0)` with `strict_required_status_checks_policy: true`; one PR (#68) is open.
4. **GATE-09 has two different semantics hiding in one requirement.** README/docs/CI literals *state* the MSRV (equality with the workspace value). The three `Dockerfile*` files pin `FROM rust:1.93-slim-bookworm`, which is a *build toolchain* that merely has to be at least the MSRV: green today (1.93 >= 1.88), red the moment Phase 63 sets 1.94. That floor check is the single most valuable behaviour of GATE-09; an equality check would be red today and a naive `1.88` grep also matches `async-trait = "0.1.88"`.
5. **`make check-gates` is not run by CI.** CI runs each guard as its own step in the `License & Dependency Policy` job. `check-doc-models` is in `check-gates` but has no CI step today. Every new guard (GATE-08's two, the register test) needs its own `ci.yml` step or it never gates a pull request.

**Primary recommendation:** Land in this order, each step green: (a) ADRs and the SEC-18 re-dating (data only, guard unchanged); (b) guard repairs, each with its harness case written and run red first; (c) GATE-06 schema fields plus clauses together with the re-dated register so the date check lands green; (d) GATE-07 as two pull requests with the maintainer swap between them, gated on the new `Semver Checks` job being green on the PR 1 merge commit.

## Architectural Responsibility Map

The tier vocabulary of the template (browser, SSR, API, CDN, database) does not apply; this phase's tiers are repository tooling layers.

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Decisions on record (MSRV, chrono, rmcp) | `.planning/decisions/` ADRs + `PROMOTION.md` index | Register/ROADMAP cite them | ADR-0063 format; index row and dated note convention |
| Deliberate-break register + allowlist | `MIGRATION.md` §12.2 + `.cargo/semver-checks-allowlist.toml` | `scripts/check-migration-allowlist.sh`, `[package.metadata.cargo-semver-checks.lints]` mirror | Register is the source of truth, guard enforces set equality |
| Exception governance | `SECURITY-EXCEPTIONS.md` machine block | `deny.toml`, `.cargo/audit.toml` mirrors; `scripts/check-advisory-register.sh` | ADR-0024: register authoritative for governance, the TOMLs for suppression |
| Gate scripts (offline) | `scripts/*.sh` (bash + embedded python3 stdlib) | `Makefile` `check-gates` + `ci.yml` job steps | Offline, fast, one implementation shared by CI and local |
| Guard regression tests | `tests/scripts/*_test.sh` | `make test-shell-guards` (run in CI) | Glob-discovered; fixtures under `mktemp -d` |
| Required status check naming | `.github/workflows/ci.yml` job `name:` | `.github/rulesets/protect-main-branch.json` (record), **live ruleset (maintainer only)** | A context is matched by display name only |
| Release body fit | `scripts/release-body-fit.sh` library | `finalize-release-body.sh`, `create-or-reuse-release.sh` callers | Functions sourced via `*_LIB_ONLY` seams |

## Standard Stack

No dependency is added to the workspace or to CI by this phase. The "stack" is the tooling the existing guards already use. [VERIFIED: codebase]

### Core
| Tool | Version here | Purpose | Why standard |
|------|--------------|---------|--------------|
| bash | 5.2.21 | Guard wrappers, harnesses | Every existing guard; `set -euo pipefail` |
| python3 (stdlib only: `tomllib`, `re`, `json`, `os`, `datetime`) | 3.13.18 locally; CI `ubuntu-latest` already runs `tomllib` guards | TOML/JSON parsing, version and date logic | `check-advisory-register.sh` and `check-version-strings.sh` already require `tomllib` (3.11+); run as `python3 -I` for untrusted fixture input |
| awk | **mawk 1.3.4** locally | MIGRATION.md window extraction | Existing awk is POSIX-only; keep new awk POSIX (no `\s`, no gawk extensions) |
| git | present | `git ls-files -z` for the tracked-tree scan | "Tracked tree" must mean the index, not the working directory |
| GNU Make 4.3 | present | `check-gates`, `test-shell-guards` | Existing targets |
| PyYAML 6.0.3 | present | already used by `check-workflow-triggers.sh` | not newly required |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| In-register `patched` field | Read `~/.cargo/advisory-db` | Guard must be offline and deterministic (D-04); the DB is absent on a clean runner and absent in this container |
| Own key-shape scan (script) | `gitleaks detect --no-git` | The pre-commit gitleaks hook is `gitleaks protect --verbose --redact --staged` ([VERIFIED: gitleaks v8.21.2 `.pre-commit-hooks.yaml`]), so CI's `pre-commit run --all-files` scans **nothing** (no staged changes). `gitleaks detect` needs a binary install, is not offline-fast, and the repo already needed an allowlist for its default ruleset. A script with a per-literal allowlist fits `check-gates` |
| Behavioural first-log-line probe (boot the binary) | Static probe in `check-gates` | A boot needs a build, which `check-gates` forbids (see `Makefile` "Deliberately NOT part of check-gates"); the behavioural proof already exists as `src/main.rs` unit tests `settings_summary_names_no_credential` |

**Installation:** none. (Not run here, executor tooling note: `shellcheck` is absent locally; CI's `pre-commit` job runs `shellcheck --severity=warning` on every changed `.sh`, so `pip install shellcheck-py` before committing new scripts.)

**Version verification (read-only, 2026-12-02):** `cargo 1.97.1`, crates.io index and `raw.githubusercontent.com` reachable from this container; `cargo-audit`, `cargo-deny`, `cargo-semver-checks`, `shellcheck`, `gawk` are **not installed**.

## Package Legitimacy Audit

No external package is installed by Phase 59. The crates named below (`testcontainers`, `rust-s3`, `scraper`, `indicatif`, `pdf-extract`, `rmcp`, `croner`, `jiff`) are cited only as *evidence* for register rows and ADR text; they are installed (if at all) by Phases 60-64. Registry facts about them were read from the crates.io sparse index and are tagged `[VERIFIED: crates.io index]`; no `package-legitimacy check` was run because nothing is recommended for install. Phases 60-64 must run that gate for any package they add.

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```
maintainer / PR author
        │ push
        ▼
 .github/workflows/ci.yml  ───────────────────────────────────────────────┐
        │                                                                  │
        ├─ job "License & Dependency Policy" (REQUIRED, every push/PR)     │
        │     steps: one ./scripts/check-*.sh per guard (NOT make check-gates)
        │       ├─ check-advisory-register.sh ── reads ─► SECURITY-EXCEPTIONS.md
        │       │        (+ NEW: patched range, review_date)   deny.toml  .cargo/audit.toml  Cargo.lock
        │       ├─ check-migration-allowlist.sh ─ reads ─► MIGRATION.md §12.2  .cargo/semver-checks-allowlist.toml
        │       │        (+ NEW: exactly-one heading, tomllib lint mirror)  crates/*/Cargo.toml  Cargo.toml
        │       ├─ check-version-strings.sh ───── reads ─► README/docs/k8s/openapi  (+ NEW MSRV class: Cargo.toml, ci.yml msrv job,
        │       │                                           Dockerfile*, docs phrases)
        │       ├─ NEW check-key-shapes.sh ────── reads ─► `git ls-files -z` + allowlist
        │       ├─ NEW first-log-line probe ───── reads ─► src/main.rs, src/bin/*.rs (static)
        │       └─ make test-shell-guards ─────── runs ─► tests/scripts/*_test.sh (each plants a defect in a mktemp fixture)
        │
        ├─ job "Semver Checks (vs v0.11.0)" (REQUIRED today) ─► scripts/check-semver.sh (baseline 0.11.1 after PR 1)
        └─ job "Semver Checks"  (added by PR 1, becomes REQUIRED after the maintainer swap)
                                              │
  check-workflow-triggers.sh clause 3 ◄───────┘ every ruleset context must resolve to a ci.yml job name
  live ruleset 20868126 (strict, 46 contexts)  ◄── maintainer PUT (not an agent act)

release.yml ─► finalize-release-body.sh ─► release-body-fit.sh (GATE-05: unchecked cp / printf > / compose > writes)
```

### Recommended Project Structure (files this phase touches)

```
.planning/decisions/0064-msrv-1-94.md            # new (names are suggestions)
.planning/decisions/0065-chrono-chrono-tz-disposition.md
.planning/decisions/0066-rmcp-pin-policy.md
.planning/decisions/PROMOTION.md                 # +3 index rows, dated note (convention: see 0063 note)
.planning/decisions/0024-...md  0044-...md       # "Amended by" notes (schema fields; check name)
MIGRATION.md                                     # new "# 12." part above "# 11."; §12.2 empty register table; scope note
SECURITY-EXCEPTIONS.md  deny.toml  .cargo/audit.toml   # re-dating + prose mirrors (D-16)
scripts/check-advisory-register.sh  tests/scripts/check-advisory-register_test.sh   # test is NEW
scripts/check-migration-allowlist.sh  tests/scripts/check-migration-allowlist_test.sh  .cargo/semver-checks-allowlist.toml (comments)
scripts/check-findings-log.sh  tests/scripts/check-findings-log_test.sh
scripts/release-body-fit.sh  scripts/finalize-release-body.sh  (+ their three tests)
scripts/check-version-strings.sh  tests/scripts/check-version-strings_test.sh
scripts/check-key-shapes.sh (+ .allowlist) scripts/check-first-log-line.sh  + two tests   # new, names are suggestions
scripts/check-semver.sh  tests/scripts/check-semver_test.sh  .github/workflows/ci.yml  Makefile
.github/rulesets/protect-main-branch.json  docs/src/appendix/{branch-protection,release-checklist,release-automation}.md  docs/src/deployment/cicd.md   # PR 2
```

### Pattern 1: Fixture seam + planted defect (house pattern)
**What:** The guard takes a root or file overrides via environment; its `_test.sh` builds a passing fixture under `mktemp -d`, changes exactly one thing, and asserts non-zero exit plus a named failure token; failing cases are asserted first; a closing checksum snapshot proves the real tree was not mutated.
**When to use:** every GATE-0x guard change. Copy `tests/scripts/check-version-strings_test.sh` (`make_tree`, `fresh`, `plant`, `replace_in`, `assert_fire/assert_silent`) and `check-migration-allowlist_test.sh` (`write_migration*`, `run_guard`).
**Example (new seam for the register guard):**
```bash
# scripts/check-advisory-register.sh  (sketch -- names are the planner's)
ROOT="${ADVISORY_REGISTER_ROOT:-${WORKSPACE_ROOT}}"        # fixture seam, like VERSION_STRINGS_ROOT
TODAY="${ADVISORY_REGISTER_TODAY:-}"                       # ISO date; empty => UTC today
# python: today = date.fromisoformat(TODAY) if TODAY else datetime.now(timezone.utc).date()
```

### Pattern 2: Report-everything, named-failure python block
The advisory, findings-log and version-string guards run an embedded `python3` heredoc that prints a status token on line 1 (`OK`, `FAIL`, `MARKER_ERROR`, ...) and one `FAIL:` line per finding, and the bash wrapper maps it to the exit code. New clauses (`CLAUSE4_PATCHED`, `CLAUSE5_REVIEW_DATE`, `BAD_HEADING`, `VACUOUS_*`, `MSRV_MISMATCH`) must append to the same `failures` list so nothing hides behind the first failure.

### Pattern 3: Register-edit commit shape
One commit changes `SECURITY-EXCEPTIONS.md` and, when text or IDs change, `deny.toml` and `.cargo/audit.toml` (ADR-0024). Re-dating alone changes only the register's `review_date`/`revisit_condition`/`why_not_fixable`; but the **comment prose** in `.cargo/audit.toml` and `deny.toml` repeats the why-not-fixable reasoning (for example "no `rust-s3` release uses quick-xml >= 0.41 yet") and must be corrected in the same commit when the register's reason changes (D-16).

### Anti-Patterns to Avoid
- **Landing the date check before re-dating.** Today 11 rows fail D-13 parsing (free text) and the two `rmcp` rows are already due. Guard first = red on arrival (the ROADMAP's GATE-06 hazard).
- **A real-tree test pinned to the real clock.** A test "the real register is green" that reads the wall clock goes red on the lapse day for the wrong reason. Pin `ADVISORY_REGISTER_TODAY` in the real-tree case and use a separate fixture for the lapse.
- **Permission-based failure tests.** The container (and some CI images) run as uid 0, where `chmod a-w` does not block writes. Use a nonexistent directory (the reviewer's reproduction) or `/dev/full`.
- **Printing the matched secret.** The key-shape scan's own output goes to CI logs. Print `path:line: <shape> (<first 6 chars>…)` only.
- **Matching `1.88` as a bare substring.** See Pitfall 6.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| TOML in guards | regex/awk over manifests | `tomllib` (already in two guards) | The mirror's blind spots (WR-03) are exactly regex-over-TOML defects: `'allow'`, dotted keys, inline tables, workspace table |
| Tracked-file enumeration | `find` / `git grep` text parsing | `git ls-files -z` | Untracked `.env` must not count; NUL-separated is safe for any filename |
| Required-check/job resolution | a second job-name list | existing `check-workflow-triggers.sh` clause 3 | Already fails when a ruleset context has no job |
| Baseline version in tests | a second hand-kept constant | read `SEMVER_BASELINE_VERSION` through the existing `CHECK_SEMVER_LIB_ONLY=1` seam | `check-semver_test.sh` hard-codes `BASELINE="0.11.0"` today; D-17 says the script is the single source |
| Package list for semver | a hand list | `PUBLISH_CRATES_LIB_ONLY=1` CRATES array (already how `check-semver.sh` works) | Already implemented |
| Semver range grammar | none (a small comparator **is** needed) | Hand-roll only RustSec's grammar (`>=`, `>`, `<`, `<=`, `=`, `^`, `~`, comma conjunction, prerelease-below-release) and **fail closed** on anything else | No semver library is available to stdlib python; one small tested function beats a silent skip |

**Key insight:** every defect this phase repairs is a *silent pass*: an empty set compared to an empty set, a regex that matches a subset, a function whose errexit is suppressed. The repair pattern is always the same: make "found nothing" a named failure and prove it red on a planted input.

## Runtime State Inventory

Included because GATE-07 renames a required status check, which lives partly outside git.

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | None. No database or datastore keys the check name. | none |
| Live service config | **Live GitHub ruleset "Protect main branch" id 20868126**: 46 required contexts including `Semver Checks (vs v0.11.0)`; `strict_required_status_checks_policy: true`; read back 2026-12-02 via REST `gh api repos/DF3NDR/paladin-dev-env/rulesets/20868126` [VERIFIED: gh api, read-only]. `protect-main-branch.json` is only the committed record. | **Maintainer act** between PR 1 and PR 2 (PUT or UI). Data migration, not a code edit. |
| OS-registered state | None. | none |
| Secrets/env vars | None; the rename carries no secret. | none |
| Build artifacts | `target/semver-checks/local-*` scratch (`SEMVER_PRUNE_LOCAL_CACHE`) is baseline-keyed but regenerated; nothing registers the old name. Open PR #68 (`feature/local-embeddings`) carries no `Semver Checks` check run. | After the swap PR #68 (and any PR opened before PR 1 merged) must merge or rebase `main` so a `Semver Checks` run exists; `strict` already forces an up-to-date branch. |

**Nothing found in:** stored data, OS-registered state, secrets, verified by reading the workflow, ruleset JSON and docs.

## SEC-18 measurement (D-14 evidence)

### Register shape today [VERIFIED: codebase, parsed with `tomllib`]
23 rows: 12 with plain `review_date = "2026-12-31"`; 9 with `"2027-03-31 or the first planning day of the v0.12.0 milestone, whichever is earlier"` (`zip` x6, `libsqlite3-sys`, `chrono`, `chrono-tz`); 2 `rmcp` rows with `"2026-12-31 or the first planning day of the v0.12.0 milestone, whichever is earlier"`. That is D-10's eleven free-text rows (9 + 2). Row keys: `id class crate path why_present why_not_fixable owner review_date scope compensating_control revisit_condition` (eleven; **no patched-range field**).

### Dependency paths and upstream state (measured 2026-12-02)
`cargo tree --locked --workspace --all-features -e normal,build,dev -i <crate>@<ver>` worked from this container (crates.io reachable). Registry facts from the sparse index; advisory facts from a shallow clone of `rustsec/advisory-db`. The executor re-runs the same commands and writes the date of its own run into each reason (D-14).

| Row (id, crate, locked) | Register `path` still true? | Fix available upstream now | Manifest requirement today | Lockfile-bump only? | Recommended action |
|---|---|---|---|---|---|
| 0111 `tokio-tar` 0.3.1 | Yes: `testcontainers 0.24.0` [dev-dep of `paladin-ai`] | **Yes**: testcontainers 0.27.1+ switched to `astral-tokio-tar` (0.28.0: `^0.6.1`, rust 1.88). Note `astral-tokio-tar` itself carries RUSTSEC-2026-0440 (unmaintained, no patch) and -0145 (patched >= 0.6.2) | `testcontainers = "0.24.0"` | **No** (manifest bump, dev-only, test code may adapt) | Re-date; rewrite `why_not_fixable` (fix exists, is a dev-dependency bump, trades one notice for another); do not migrate |
| 0187 `lopdf` 0.34.0 | Yes: `pdf-extract 0.7.12 -> paladin-content` | **Yes**: pdf-extract 0.12.0/0.12.1 depend on `lopdf ^0.42` (patched >= 0.42.0). `ttf-parser` is now RUSTSEC-2026-0192 *unmaintained* (no patch), which matches the row's "new ttf-parser advisory" claim in kind; whether pdf-extract 0.12 pulls it was **not** resolved here | `pdf-extract = { version = "0.7" }` | **No** | Re-date; executor runs a trial resolve in a scratch copy (not the tree) to confirm `ttf-parser` is in pdf-extract 0.12's tree before keeping the claim |
| 0194, 0195 `quick-xml` 0.32.0 (and 0.41.0 patched) | Yes: 0.32.0 via `aws-creds 0.37.0 -> rust-s3 0.35.1 -> paladin-storage`; 0.41.0 via `rss`/`atom_syndication` | **Yes**: rust-s3 0.38.0/0.39.0 -> `aws-creds ^0.40.0` -> `quick-xml ^0.41`. The row's "No release of rust-s3 depends on quick-xml >= 0.41 yet" is **now false** | `rust-s3 = { version = "0.35.1", optional = true }` | **No** | Re-date; rewrite the reason and `revisit_condition` ("raise paladin-storage's rust-s3 requirement to >= 0.38"); fix `.cargo/audit.toml` and `deny.toml` comments |
| 0249 `smartstring` 1.0.1 | Yes: `rxml 0.9.1 -> minidom 0.15.2 -> rust-s3 0.35.1` | **Yes**: `rxml` >= 0.11.0 has no `smartstring` dependency; rust-s3 >= 0.37 uses `minidom ^0.16 -> rxml ^0.11`. **Same bump as quick-xml.** | same `rust-s3` | **No** | Re-date with the quick-xml rows; say so |
| 2021-0141 `dotenv` 0.15.0 | **Partly stale**: path says "workspace crates"; tree shows a single consumer, `paladin-ai` (facade) | `dotenvy` 0.15.7 exists (drop-in) | `dotenv = "0.15.0"` (root `Cargo.toml:141`); one call site is `src/main.rs` under `cfg(debug_assertions)` | **No** (name change in source) | Re-date; correct `path`/`scope` (facade only, debug builds); this is the cheapest future retirement, but not here |
| 0057 `fxhash` 0.2.1 | Yes: `selectors 0.26.0 -> scraper 0.23.1 -> paladin-content` | **Yes**: scraper 0.29.0 -> `selectors ^0.41` -> `rustc-hash` | `scraper = { version = "0.23.1", optional = true }` | **No** | Re-date; reason corrected |
| 0119 `number_prefix` 0.4.0 | Yes: `indicatif 0.17.11 -> paladin-ai` | **Yes**: indicatif 0.18.x uses `unit-prefix` | `indicatif = { version = "0.17", optional = true }` | **No** (0.17 -> 0.18 is a requirement change) | Re-date; reason corrected |
| 0134 `rustls-pemfile` 2.2.0 | Yes, **two** edges: `bollard 0.18.1 -> testcontainers 0.24.0` (dev) and `tonic 0.12.3 -> qdrant-client 1.18.0 -> paladin-memory, paladin-ai` | **Yes, both**: bollard >= 0.20 and tonic 0.14.x have no `rustls-pemfile`; qdrant-client 1.19+ uses `tonic ^0.14.6` | `qdrant-client = "1.14"` (caret, so a lockfile bump could reach 1.19/1.20), `testcontainers = "0.24.0"` | **No**: the testcontainers edge needs a manifest bump even if qdrant moves by `cargo update` | Re-date; do not run `cargo update -p qdrant-client` here (known qdrant adapter build fragility is recorded in `22-deferred-items.md`; unmeasured) |
| 2024-0449 `unsafe-libyaml` 0.2.11 | Yes: `serde_yaml 0.9.34+deprecated -> paladin-ai, paladin-eval` | **No change**: serde_yaml stays deprecated; remedy is a parser migration | `serde_yaml = "0.9"` | n/a | Re-date; reason re-measured, otherwise unchanged |

**Outcome:** zero rows retire in Phase 59 under D-14's own rule (no row is a lockfile-only fix). That is a correct and expected result, but it must be written down per row with the measurement date, because seven `why_not_fixable` strings assert something that is no longer true. The retirement list for later phases is a useful byproduct: one `rust-s3` bump clears three rows (0194, 0195, 0249); `testcontainers` clears 0111 and half of 0134; `scraper`, `indicatif`, `pdf-extract` one row each.

### Rows a v0.12.0 phase retires (re-date now, delete with the lock move)
`rsa` (RUSTSEC-2023-0071): locked 0.9.10, patched `>= 0.10.0`; **`rsa 0.10.0` stable now exists** and `sqlx-mysql 0.9.x` takes `rsa ^0.10.0-rc.18`, so with `mysql-rsa` enabled the lock would resolve to the patched stable release; with `mysql-rsa` off `rsa` leaves the lock (Pitfall 3/5 in the milestone research). The row's `why_not_fixable` ("sqlx-mysql has not yet upgraded its rsa dependency") is also stale. `paste` (RUSTSEC-2024-0436): utoipa-axum 0.3 / utoipa-gen 6 replace it with `pastey` (milestone research Pitfall 5). Both are re-dated now and deleted by the commit that moves the lock (Phases 63 and 64).

### Proposed dates (Claude's discretion; **[ASSUMED]**, owner may adjust)
v0.11.1 shipped 7 phases in 11 days; v0.12.0 has 13 phases. A date that lapses over the holidays turns every PR red, so interim dates carry about three weeks of slack beyond the expected landing.

| Rows | Owner phase | Proposed `review_date` | Written reason names |
|---|---|---|---|
| `rmcp` 0457, 0462 | 60 | 2027-01-15 | Phase 60 deletes both rows with the lock move to rmcp >= 3.12 (ADR-0066) |
| `rsa`, `libsqlite3-sys` 0459 | 63 | 2027-02-15 | Phase 63 (sqlx 0.9, MSRV 1.94) |
| `zip` x6, `paste` | 64 | 2027-03-01 | Phase 64 (utoipa 6 trio) |
| `chrono-tz` 0555 | 64 (ADR-0065 spike) | 2027-03-01 | Spike deletes the row or Phase 64 writes the fallback with its own date |
| `chrono` 0543 | ADR-0065 | 2027-06-30 | D-20: plain review date about six months out, plus event triggers in `revisit_condition` |
| `tokio-tar`, `rustls-pemfile` (testcontainers family) | none | 2027-06-15 | measured 2026-12-02 |
| `quick-xml` x2, `smartstring` (rust-s3 family) | none | 2027-06-30 | measured 2026-12-02 |
| `lopdf`, `fxhash` (content family) | none | 2027-07-15 | measured 2026-12-02 |
| `dotenv`, `number_prefix`, `unsafe-libyaml` (CLI family) | none | 2027-07-15 | measured 2026-12-02 |

D-13 moves "or the first planning day of ..." out of `review_date`. Put it in `revisit_condition` as plain prose ("reviewed again at the first planning day of the next milestone").

## GATE-06: what the register guard needs

### Patched-range data (must be added to the register) [VERIFIED: advisory-db clone 2026-12-02]
Copy RustSec's `[versions]` verbatim so each value is checkable against the advisory file.

| Advisory | Crate | Locked (Cargo.lock) | `patched` | `unaffected` |
|---|---|---|---|---|
| RUSTSEC-2023-0071 | rsa | 0.9.10 | `>= 0.10.0` | (none) |
| RUSTSEC-2025-0111 | tokio-tar | 0.3.1 | `[]` | (none) |
| RUSTSEC-2026-0187 | lopdf | 0.34.0 | `>= 0.42.0` | (none) |
| RUSTSEC-2026-0194, -0195 | quick-xml | **0.32.0 and 0.41.0** | `>= 0.41.0` | (none) |
| RUSTSEC-2026-0367, -0368, -0369, -0429 | zip | 3.0.0 | `>= 9.0.0` | (none) |
| RUSTSEC-2026-0545 | zip | 3.0.0 | `>= 9.0.0` | `< 0.6.0` |
| RUSTSEC-2026-0548 | zip | 3.0.0 | `>= 9.0.5` | (none) |
| RUSTSEC-2026-0457 | rmcp | 2.1.0 | `>= 3.7.0` | `< 2.0.0` |
| RUSTSEC-2026-0462 | rmcp | 2.1.0 | `>= 3.9.0` | `< 0.2.0` |
| RUSTSEC-2026-0459 | libsqlite3-sys | 0.30.1 | `>= 0.39.0` | `< 0.6.0` |
| 9 unmaintained rows (0249, 2021-0141, 2025-0057, 2025-0119, 2025-0134, 2024-0436, 2024-0449, 2026-0543, 2026-0555) | | | `[]` (RustSec `informational = "unmaintained"`) | (none) |

Related, not in the register: rmcp has two more advisories, RUSTSEC-2026-0189 (patched `>= 1.4.0`) and -0461 (patched `>= 3.6.0`, unaffected `< 3.0.0`); a caret `"3.12"` resolves above every patched bound (ADR-0066 evidence).

### Clause semantics to specify
- **Patched clause (`CLAUSE4`)**: for a row with a non-empty `patched` (or `unaffected`), collect every locked version of the row's crate(s) from `Cargo.lock` (parse with `tomllib`, `[[package]]` name/version); fail only when **all** locked versions satisfy a `patched` or `unaffected` requirement. A row whose `patched` is `[]` is skipped (nothing can retire it by version). A crate with no locked version is already `CLAUSE3_DEAD_CRATE`. An unparseable requirement is its own named failure, never a skip.
- **Prerelease ordering:** a prerelease sorts below its release, so `rsa 0.10.0-rc.18` is **not** in `>= 0.10.0`. This matters for Phase 63: enabling `mysql-rsa` while sqlx-mysql resolves a release candidate keeps RUSTSEC-2023-0071 live, and the guard must say so.
- **Date clause (`CLAUSE5`)**: `review_date` must match `^\d{4}-\d{2}-\d{2}$` **and** parse as a real calendar date (`2026-02-30` is invalid), else a named failure (D-13); it fails when `date < today` (strictly after the review date, UTC, so a row dated 2026-12-31 is red from 2027-01-01, matching the ROADMAP wording). Optional ahead-of-lapse `::warning` (for example 30 days) must not change the exit code.
- Add the two fields to the "all eleven fields present" completeness check deliberately: `patched = []` is a legal non-empty-key value, so test key presence, not truthiness (the current check uses `str(row.get(f,"")).strip()`, which treats `[]` as `"[]"` and passes; keep that, but decide whether a missing `patched` key is a failure; recommended: yes, so a new row cannot omit it).
- **Schema change needs an ADR-0024 "Amended by" note** (precedent: ADR-0004, ADR-0015, ADR-0063 headers), the register's prose ("Three clauses ... all eleven fields") and `SECURITY-EXCEPTIONS.md` header must be updated, and the two new keys do not appear in `deny.toml`/`audit.toml`.

### Harness work (does not exist today)
Create `tests/scripts/check-advisory-register_test.sh` from the version-strings template. Minimum planted defects, each red first: (1) locked version inside `patched` (fixture lock at `rmcp 3.12.0` against a 3.7 row); (2) multi-version crate with one patched and one vulnerable instance stays green (guards the "any vs all" mistake); (3) `review_date` in the past; (4) `review_date` free text; (5) invalid calendar date; (6) a date equal to today stays green; (7) unparseable requirement; (8) missing `patched` key. Plus a real-tree case with `ADVISORY_REGISTER_TODAY` pinned to a fixed in-window date, and the no-mutation checksum.

## GATE-01 / GATE-02 / GATE-04: `check-migration-allowlist.sh`

### Facts [VERIFIED: codebase]
- The window opens on `awk '/^## 11\.2 /{flag=1; next} /^## 11\.3 /{flag=0} flag'`; a missing or renamed `## 11.2 ` yields an empty set and the real allowlist is also empty, so two empty sets compare equal and the gate is "tautologically green" (52-REVIEW WR-02). The `## 11.3 ` terminator is only loud because frozen §10.2/§9.2 still hold `Y` rows. **After §12 is added and §11.2 is frozen, a missing `## 12.3 ` terminator would run into the frozen §11.2 (empty) and §10.2 (non-empty, so still loud), but the opening-heading hole stays.**
- MIGRATION.md today: `# 11.` at line 5 (`## 11.2` line 44, `## 11.3` line 55), `# 10.` at line 176, `# 9.` at line 761. Top note at line 3 is a "three parts, newest first" scope note that must become four parts. CI step "Verify MIGRATION.md carries no unfilled placeholder marker" greps the four-letter `TBD` token in the whole file: section 12 text must not contain it.
- Other readers of the §11.2 wording that move with the re-point: `Makefile:213` help text, `.cargo/semver-checks-allowlist.toml` header (lines 3-30), the script's header and two echo lines, the harness (lines 19-24, 64-100, 315-414), `docs/src/deployment/cicd.md:61`. The only other script that mentions MIGRATION is `check-deprecations.sh` (not the register).

### Recommended design
- Keep a **single named constant** for the open register ("12"), not a version-derived value: the workspace version is 0.11.1 until the Phase 71 bump, so deriving "12" from it is wrong during the whole milestone. Edit one token per milestone, as `check-findings-log.sh` does with `IN_RE`. A missing/renamed heading fails either way.
- Before extracting: require **exactly one** `^## 12\.2 ` and **exactly one** `^## 12\.3 `, in that order, before the `^# 11\. ` heading; each violation is a named non-zero failure (`ERROR: ... exactly one ...`). Harness cases: missing, renamed (`## 12.2b`), duplicated, terminator missing, terminator before opener, heading present only inside a code fence is **not** a decision to take silently (the existing awk is not fence-aware; either document that or add fence handling and a case).
- Move the real-tree shape case (12f) to §12.x and add a case that the real file also has `## 12.1`..`## 12.8` skeleton headings if the planner wants the skeleton pinned. `MIGRATION.md` §12 skeleton should mirror §11's eight subsections with an empty §12.2 table whose header row matches the existing columns (`| Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req |`), and a freeze note for §11 beside the scope note.
- Existing frozen-register test cases 12a-12e generalise by renaming 11->12, 10->11, 9->10; keep a case proving a `Y` row in frozen §11.2 is **not** read.

### GATE-04 mirror repair
Replace the per-manifest awk with the same python/`tomllib` the repo already uses. For each manifest in `Cargo.toml` + `crates/*/Cargo.toml` (and any non-glob member): read `package.metadata."cargo-semver-checks"` and `workspace.metadata."cargo-semver-checks"`, collect **every key** under `lints` (any value: `"allow"`, `"warn"`, `'allow'` literal, `{ level = "warn" }`), and also tolerate the dotted and inline-table spellings because `tomllib` normalises them. That one change covers all forms in 52-REVIEW WR-03 (`warn`, `'allow'`, `[workspace.metadata...]`, `lints.x = ...`, inline `lints = { ... }`).
**Open decision (planner/owner):** a `[workspace.metadata.cargo-semver-checks.lints]` entry applies to every crate and cannot be mirrored by one allowlist entry (the allowlist forbids wildcards). Recommended: make any workspace-level override a **named failure** (`WORKSPACE_LINT_OVERRIDE`) rather than expand it per member. Harness: one case per spelling, each red.

## GATE-03: `check-findings-log.sh`

Defects (52/56 review WR-01, WR-02) located in the script: `HEAD_RE = ^### (DF-(\d+))\b` plus `ANY_HEAD_RE` makes a heading like `### DF-02a title` or `### DF-7_x` fall into the `else: current = None` branch, so its `open` bullet is silently dropped; `OUT_REASON_RE = ^\((.+)\)` is greedy and unanchored, so `out () (x)` passes; `duplicate of` has no cycle or chain handling; the pointer check accepts any non-punctuation text, so `in v0.11.1 — TBD` passes.

Repair, each with a planted case run red first:
- **BAD_HEADING:** any `### DF-` line outside a fence that fails the strict form is a named finding (anchor the strict form: `^### DF-(\d+)( — | - |$)` or at minimum `\b` plus a non-word follow character). Do not drop it.
- **Vacuous `out`:** parse the reason with a small balanced-parenthesis scan (not a cleverer regex); reject `out ()`, `out ( )`, empty after strip; require the closing parenthesis to be the last non-space character or follow the balanced span.
- **Duplicate chains:** follow `duplicate of` edges; fail on a cycle (`DF-03 -> DF-04 -> DF-03`) and on a target whose own last disposition is itself a duplicate or is open.
- **Stop-list pointers:** reject a pointer that is only `TBD`, `TODO`, `none`, `n/a`, `tbc`, `-` (case-insensitive) after the existing strip.
- **Pre-measured against the real log:** the real `.project/v0.11.1/02-dogfood-findings-log.md` parses to 36 entries; last dispositions are 22 `in v0.11.1`, 10 `out (...)` (reasons are balanced, non-empty prose or a re-homed path, some with nested backticks) and 2 `duplicate of DF-02` (the target is an entry with a pointer disposition, not a duplicate). So the strict rules keep the real log green; the executor still runs `make check-findings-log` and reads the result. The only non-strict `### DF-` heading in the file is the template line inside a code fence (`### DF-nn — <one-line title>`), which the fence rule already skips.
- The log is v0.11.1-scoped and the milestone token `in v0.11.1` stays; do not generalise it in this phase.

## GATE-05: release-body size-fit write failures

Unchecked writes under suppressed errexit (all in `if !`/`|| rc=$?` call contexts) [VERIFIED: codebase, reproduced]:
1. `scripts/release-body-fit.sh` `release_body_fit_for_create`: `cp -- "${in_file}" "${out_file}"` then `return 0` (the original-fits branch). **Reproduced 2026-12-02:** with `out_file=/nonexistent/dir/out` it prints the `cp` error and reports success (`rc=0`).
2. `scripts/finalize-release-body.sh` `_frb_fit_composed_body_in`: `printf '%s' "${curated_out}" > "${curated_file}"`, the second `compose_release_body ... "${output}"` call (its brace-group `> output` redirect fails with status 1, which is ignored), and `cat "${err_file}" >&2` / `fitted="$(cat ...)"`.
3. `scripts/create-or-reuse-release.sh` calls `release_body_fit_for_create` inside `if !` (line 241), which is why the callee must check its own writes; the call site is fine once the callee returns non-zero.
4. The python helper's `write_out` raises on failure and the shell does `sizes="$(_rbf_python_fit ...)" || return 1`, so that path is already correct; keep it.

Fix shape: explicit `cmd || { echo "ERROR: ..." >&2; return 1; }` on each write; add harness cases that call `release_body_fit_for_create`, `_frb_fit_composed_body_in` and `compose_release_body` through the `*_LIB_ONLY` seams with an unwritable target. **Pitfall:** the sandbox user is root, so use a nonexistent directory (or a path under a regular file), never `chmod`.

## GATE-07: semver re-pin and the rename bridge

### Verified facts
- All 12 publishable crates have a non-yanked `0.11.1` on crates.io (checked each) [VERIFIED: crates.io index]; the workspace version is `0.11.1`. `scripts/check-semver.sh:86` `SEMVER_BASELINE_VERSION="0.11.0"`; the notice annotation already prints the baseline (`::notice title=Semver check counts (vs ${SEMVER_BASELINE_VERSION}, ...)`), and the `::error title=Semver Checks::` titles are already version-free.
- The name appears in: `ci.yml:409`, `.github/rulesets/protect-main-branch.json:159`, `scripts/check-semver.sh` header, `Makefile:277` comment, `docs/src/appendix/branch-protection.md` (lines ~100, 103), `docs/src/appendix/release-checklist.md:53`, `docs/src/appendix/release-automation.md:147`, `docs/src/deployment/cicd.md` (rows at 65 and ~87). `MIGRATION.md` line 7 mentions the old name inside the **released** §11 record: leave it.
- `tests/scripts/check-semver_test.sh:67` hard-codes `BASELINE="0.11.0"` (and the notice text); make it read the script's constant so D-17's "single source" holds.
- **Coupling guard:** `scripts/check-workflow-triggers.sh` clause 3: every context in `protect-main-branch.json` must resolve to a job `name:` in a workflow file. Consequence: PR 1 must **not** edit the ruleset JSON (the old job still exists, so it still resolves); PR 2 deletes the old job and edits the JSON in the **same** commit.
- Live ruleset: 46 contexts, strict policy on, no bypass actors on trunk (ADR-0044). The docs' documented PUT sends the whole committed JSON; during the bridge the committed file still names the old context, so the maintainer's swap must use an edited copy or the UI (state this in the checkpoint instructions). Count stays 46; update docs/ADR-0044 wording accordingly.
- One PR is open (#68, base `main`) [VERIFIED: REST, read-only].

### Bridge sequence (D-18) with the hazards the plan must encode
1. **PR 1:** `SEMVER_BASELINE_VERSION="0.11.1"`; add a second job with a **new job id** and `name: Semver Checks` that runs `./scripts/check-semver.sh` (the old job keeps its id and name and, per D-19, now also compares against 0.11.1); update the test to read the baseline from the script; docs may stay unchanged. Both jobs cost the full 12-crate run (about 1.5 minutes per crate cold) until PR 2.
2. **Gate before the swap:** the new `Semver Checks` job must be **green on the PR 1 merge commit on `main`**. The tree has moved since the `v0.11.1` release commit `251303bcd` (z.ai adapter, config docs, 45 non-planning files; additive, but `cargo-semver-checks` is not installed here and was never run locally, so a red first run is possible and **cannot be ruled out by this research**). A red required context after the swap would block every PR. If it is red, fix or add a §12.2 row plus allowlist entry before the swap; do not swap on red.
3. **Maintainer checkpoint (human-action, not automatable):** swap the required context `Semver Checks (vs v0.11.0)` -> `Semver Checks` in ruleset 20868126, read the ruleset back (`gh api repos/DF3NDR/paladin-dev-env/rulesets/20868126`), confirm the count is still 46 and the repository still has exactly three rulesets. Open PRs (#68 included) must update from `main` so a `Semver Checks` run exists.
4. **PR 2:** delete the old job, change the JSON and the four docs in one commit; the CI job comment block above the `semver:` job (lines ~368-407) is rewritten to the version-free name.
5. After PR 2, SHIP-14's post-tag re-pin is a one-line script edit with no ruleset change.

**Planning consequence:** the phase cannot be a single pull request. Plans after the checkpoint execute on a later branch; the plan that owns PR 1 must end at the checkpoint, and the plan that owns PR 2 must depend on a recorded maintainer confirmation (record the date and the read-back result, as 58-CI-EVIDENCE.md does).

## GATE-08: key-shape scan and first-log-line probe

### Why neither exists today [VERIFIED]
The only secret scanner is the pre-commit gitleaks hook, `gitleaks protect --verbose --redact --staged`; CI's `pre-commit run --all-files` therefore scans no files. The retrospective's two S1 findings (a complete `sk-proj-` key literal in an archival document; DF-07's `info!("Loaded configuration: {:?}", config)` printing every `http.auth.api_keys[].key`) were found by a dogfood phase, not a gate.

### Tracked-tree key-shape scan (script `scripts/check-key-shapes.sh`, name is a suggestion)
- Enumerate with `git -C "${KEY_SHAPES_ROOT:-$WORKSPACE_ROOT}" ls-files -z`; skip `Cargo.lock`, binary/non-UTF-8 files (skip, never crash, as `check-version-strings.sh` does). Fixture tests `git init` + `git add` a scratch tree (no commit or identity needed for `ls-files`).
- **Measured over the 5029 tracked files (2026-12-02)**, so the exemption set is small and exact: `sk-proj-...` 0; `sk-ant-[A-Za-z0-9_-]{16,}` 4 matches in 4 files; `sk-[A-Za-z0-9]{32,}` 1; `AKIA[0-9A-Z]{16}` 9 in 4 files; GitHub token shapes 0; Slack 0; Google `AIza...` 0; PEM private-key headers 0; z.ai-style `hex32.alnum16` 0; JWT `eyJ...\.eyJ...` 1. Every hit is a test fixture or planning/doc placeholder: `crates/paladin-llm/src/redaction.rs:377,381,399`, `crates/paladin-storage/src/minio.rs:1333-1433`, `src/application/cli/tests/{command_tests,mod}.rs`, `tests/cli/integration_tests.rs:42`, and two `.planning/` documents.
- **Exemption mechanism:** mirror `scripts/check-doc-models.allowlist` exactly: `<path>|<literal>|<reason>`, exempt only that literal in that file, a `STALE_ALLOW` named failure when an entry matches nothing, `ALLOW_NO_REASON` and `ALLOW_MALFORMED` likewise. Per-literal (not per-file, not per-line-keyword) exemption means a real key added to an already-exempt file still fails. Consider also scanning `.planning/` (the real leak was in an archival document); the 2585 tracked `.planning/` files are in scope unless the owner says otherwise.
- **Output must not echo the secret:** `path:line: <shape-name> (<first 6 chars>…)`.
- Never vacuous: zero tracked files, missing `git`, or a shape class that matches nothing across the fixture set is a named failure only where that is meaningful (for the real tree most shapes legitimately match nothing; do **not** copy `CLASS_UNMATCHED` from `check-version-strings.sh`; prove the *regexes* with planted fixtures instead).

### First-log-line credential probe
`check-gates` forbids a build, so a boot-the-binary probe belongs in a cargo test, not here. Recommended `check-gates` member (script `scripts/check-first-log-line.sh`, name suggested): a **static** probe over the startup path of every binary: `src/main.rs`, `src/bin/paladin-cli.rs`, `src/bin/paladin-server.rs` (and `src/config/setup.rs` if it logs). Two rules, both red-first on planted defects:
1. **No whole-config rendering in a log or print macro.** A `log`/`tracing`/`println!`/`eprintln!` call (`info! debug! warn! error! trace! println! eprintln! format!` feeding one) whose arguments contain a config-bearing identifier (`config`, `settings`, `cfg`, `opt`, `args`) formatted with `{:?}`/`{:#?}` or `{config:?}`; the planted defect is exactly the v0.11.0 line `info!("Loaded configuration: {:?}", config);`. Today's code is the safe `settings_summary`.
2. **Credential-named fields only in types with a manual redacting `Debug`.** In `src/config/**` and the config structs of the crates, a struct with a field whose name matches `(api_?key|secret|password|token|bearer|access_key)` (excluding `*_prefix`, `token_budget`, `token_counter`) must not carry `Debug` in a `#[derive(...)]`, and must have an `impl ... Debug for` in the same crate. Measured today: manual `Debug` impls exist for `Settings`, `ApiKeyConfig`, `QueueConfig`, `NodeCacheConfig`, `FileStorageConfig`, `AllowanceWebhookConfig`, `OtelConfig`; credential-named fields are `redis_password` (queue, node_cache), `secret` (treasurer webhook), `key` (ApiKeyConfig), `bearer_token`, `minio_access_key`/`minio_secret_key`, `llm_api_key`. **Rule 2 is the riskier half** (name heuristics); the executor must measure false positives before wiring it, and the planner should treat it as droppable to rule 1 alone if the measurement is noisy.
- A boot-the-binary probe (run `target/debug/paladin --config <sentinel-key config>` and grep the first log line) is the faithful form of the retrospective's wording; it is a CI-only `cargo` test addition, not a `check-gates` member. Recorded as an Open Question rather than assumed.

### Wiring (applies to both guards, and to the register test)
`Makefile`: a `.PHONY` target each, appended to `check-gates` (line 285); `.github/workflows/ci.yml`: one named step each in the `License & Dependency Policy` job (CI does not call `make check-gates`); `docs/src/deployment/cicd.md` row 61 lists that job's scripts; the new `_test.sh` files are picked up by `make test-shell-guards` automatically (an empty glob is already a named failure).

## GATE-09: MSRV literal check (extends `check-version-strings.sh`)

### The single source and the literal inventory [VERIFIED: codebase, grep over tracked non-planning files]
Wanted value: `workspace.package.rust-version` in root `Cargo.toml` (line 18, `"1.88"`), read with `tomllib` (the script already parses the root manifest). Crates inherit via `rust-version.workspace = true`; no manifest hard-codes its own.

| Class | Where | Today | Semantics |
|---|---|---|---|
| Manifest literal | any `rust-version = "X"` that is not `.workspace = true` (root + `crates/*`) | none besides the source | **equality** |
| CI `msrv` job (job id `msrv`) | `ci.yml`: `name: MSRV (Rust 1.88)` (line 349), `env.RUSTUP_TOOLCHAIN: "1.88"`, step name `Install Rust 1.88 toolchain`, `uses: dtolnay/rust-toolchain@1.88`, cache `key: msrv-1.88` | all 1.88 | **equality**; parse the YAML (PyYAML is already a dependency of another guard) rather than grep comments |
| README / docs phrases | `README.md:8` badge `rust-1.88%2B`, `README.md:101` `Rust ≥ 1.88`, `examples/README.md:40`, `docs/src/appendix/{minio-file-repository-setup,redis-queue-adapter-setup}.md` (`Rust 1.88 or later`), `contributing-legacy.md:30` (`Install Rust 1.88+`), `docs/src/api-reference/stable-api.md:142`, `contributing/development-setup.md:28`, `getting-started/installation.md:17` (`Why Rust >= 1.88?`), `architecture/overview.md:272` (`MSRV 1.88`), `deployment/cicd.md:64` and `appendix/branch-protection.md` (`MSRV (Rust 1.88)`) | all 1.88 | **equality**, by an explicit list of anchored phrase patterns |
| Build-toolchain images | `Dockerfile:10`, `Dockerfile.chef:10`, `Dockerfile.server:19`: `FROM rust:1.93-slim-bookworm`; `.devcontainer/Dockerfile{,.dev}`: `rust:1.97.1-*`; `rust-toolchain.toml` `channel = "1.97.1"` | 1.93 / 1.97.1 | **floor**: version >= MSRV (compare `major.minor`) |

### Traps the check must survive
- `async-trait = "0.1.88"` (`Cargo.toml:27`) and fixture JSON `"req": "^0.1.88"`: a bare `1.88` match is wrong. Anchor with `(?<![\d.])1\.88(?![\d])` plus MSRV-context words, and parse manifests structurally.
- `rustc 1.88.0 (6b00bc388 2025-06-23)` transcripts in `docs/src/appendix/cli-setup-check.md` and `cli-usage.md` are sample **tool output**, not an MSRV claim; do not match (and say so in the script header). Equally `Rust 1.95 compiler improvements` (build-baselines.md), `Rust 1.93` in devcontainer docs and `VS Code 1.85+` are not MSRV claims, which is why a phrase list, not a context regex, is needed.
- `rust-toolchain.toml` and the devcontainer images are the **dev** toolchain (1.97.1), not the MSRV; they only need the floor rule. `.devcontainer/FILES.md` says "Rust 1.93", a stale description; out of scope.
- **The Dockerfile floor is the point.** After Phase 63 sets 1.94, `rust:1.93-slim-bookworm` cannot build the workspace (`rustc 1.93` below `rust-version = "1.94"`), and the `docker`/release image jobs would fail. With the floor class, the Phase 63 commit that raises the value cannot forget the three Dockerfiles. `dtolnay/rust-toolchain` has `1.94` and `1.95` refs [VERIFIED: `git ls-remote`], so the CI `@1.88` -> `@1.94` edit is available.
- Keep the **never-vacuous** convention: each class must match at least one site in the real tree or fail `CLASS_UNMATCHED`, so a rotted pattern cannot go green. Prove red with one planted disagreement per class (README badge, doc phrase, `ci.yml` `uses:` pin, a Dockerfile `FROM rust:1.80`, a hard-coded manifest `rust-version`).

## ADR authoring (SEC-06)

- **Numbers:** `ls .planning/decisions/` ends at `0063-thread-and-job-tenant-visibility.md` plus `PROMOTION.md`; 0064-0066 are free [VERIFIED]. `PROMOTION.md` keeps a numbering index (the 0063 row at line 83) and a dated note advancing "the next free number" (line 87); each new ADR adds an index row and a dated note, and re-runs `ls .planning/decisions/00NN-*.md` before writing.
- **Format:** follow ADR-0063: `# ADR-00NN: title`, `## Status` (Accepted), amendment line, `**Date:**`, `**Phase:**`, `## Context`, `## Decision` (numbered), `## Consequences`, plus `Considered Options`/`Code Locations` where useful (ADR-0024). Amend, do not rewrite: ADR-0024 (register schema: `patched`/`unaffected`, plain-ISO `review_date`, date check) and ADR-0044 (the required context becomes the version-free `Semver Checks`) each get an "Amended by ..." line in the same style as ADR-0004/0015/0063.
- **ADR-0066 (rmcp) evidence to cite:** target `3.12.0` exists and is MSRV 1.88 (MSRV-neutral); every 3.x from 3.7.0 clears RUSTSEC-2026-0457, from 3.9.0 clears -0462; the other two rmcp advisories (-0189 `>= 1.4.0`, -0461 `>= 3.6.0`) are cleared by any 3.12.x; rmcp appears **twice** in `Cargo.toml` (`[dependencies]` line ~109 and `[dev-dependencies]` line ~247, both `=2.1.0`); the `auth` feature stays off (the OAuth client is what RUSTSEC-2026-0457 concerns); no custom Streamable HTTP client may bypass rmcp's size caps. Enforcement is GATE-06 + Phase 60 tests (D-09). Named out of scope: `fastembed =7.1.0`, `ort =2.0.0-rc.13` (Phase 68).
- **ADR-0064 (MSRV) evidence:** `sqlx 0.9.0` and `0.9.1` publish `rust_version = 1.94.0` (0.9.0-alpha.1 was 1.86.0) [VERIFIED: crates.io index]; the alternative is `sqlx 0.8.6` plus RUSTSEC-2026-0459 as a governed exception for another milestone; consumer-visible (MIGRATION, CHANGELOG, `stable-api.md` states MSRV bumps need a minor version bump, satisfied by 0.12.0); list the literals Phase 63 must move (inventory above, including the three Dockerfiles at 1.93 and `.devcontainer`/`sqlx-cli` install lines per milestone Pitfall 3).
- **ADR-0065 (chrono) evidence:** `chrono` is a direct dependency of every crate; `croner 5.0.1` has `chrono` and `jiff` as **optional** features (`default = ["std","chrono"]`, `jiff ^1.0.1`) so the replacement spike is `croner 5` with `jiff`; `croner 2.2` is the current requirement (a three-major jump, the spike's real cost); `sqlx-core 0.9.1` still has optional `chrono` and `time`; `chrono-tz` is used only by `paladin-storage/src/cron.rs`. Persisted-format hazard (RFC 3339 text in SQLite) is why no wider migration is proposed. Write D-20 triggers, D-21 timebox and D-22 acceptance criteria verbatim.

## Common Pitfalls

### Pitfall 1: Date check lands red
**What goes wrong:** 11 free-text rows fail D-13 parsing; the two `rmcp` rows are due now.
**Why:** guard and data change in different orders.
**Avoid:** one plan re-dates the data (guard still old, green), the next adds clauses; the real-tree case pins `ADVISORY_REGISTER_TODAY`.
**Warning signs:** `make check-advisory-register` red on the commit that touches only the script.

### Pitfall 2: "Any locked version" instead of "all"
**What goes wrong:** `quick-xml 0.41.0` is locked beside `0.32.0`; "any patched" turns RUSTSEC-2026-0194/-0195 red today. Conversely, "first match" passes a stale row.
**Avoid:** fixture with two versions, one patched, one not, must stay green; and one with both patched must go red.

### Pitfall 3: Fixing the seam but not the CI wiring
**What goes wrong:** a guard exists, passes its own test, and never runs on a PR. `check-doc-models` is already in this state (in `check-gates`, no CI step) [VERIFIED: `grep` of `ci.yml`].
**Avoid:** every new/changed guard has a named step in `License & Dependency Policy`; verify with `grep -n 'scripts/check-' .github/workflows/ci.yml`. Decide whether to fix the `check-doc-models` omission here (one extra step in the file already being edited) or record it; it is a pre-existing gap, not a Phase 59 requirement.

### Pitfall 4: Re-pointing the migration guard to §12.2 before §12 exists
**What goes wrong:** with the new exactly-one-heading check the guard is red until MIGRATION.md has `## 12.2` and `## 12.3`; the existing real-tree harness case also pins the old headings.
**Avoid:** MIGRATION.md §12 skeleton, the guard change and the harness update in one commit (or skeleton first).

### Pitfall 5: The rename bridge strands a context
**What goes wrong:** editing the ruleset JSON in PR 1 (guard clause 3 still passes because the old job exists, but the committed record then disagrees with the live ruleset); deleting the old job before the swap (every PR unmergeable); swapping on a red new job.
**Avoid:** Section GATE-07 sequence; record maintainer confirmation with date and read-back.

### Pitfall 6: MSRV substring false positives and the Docker floor
See GATE-09 traps. Equality for stated values, floor for toolchain images, structural parsing for TOML/YAML.

### Pitfall 7: Time-of-check hazards in tests
A test asserting today's real date lapses on that day; `date -d` is GNU-only (use python or the seam). The sandbox is uid 0 (permission tests are vacuous).

### Pitfall 8: Prose mirrors drift
Re-dating alone leaves `.cargo/audit.toml`/`deny.toml` comments and the register's "twenty-three live suppressions" banners unchanged and correct; changing a reason changes those comments. Re-run `grep -c <id>` across the three files after each commit.

## Code Examples

### Date and range clauses (python, stdlib; sketch to adapt)
```python
# Source: designed for this phase; tomllib/datetime are stdlib
import re, tomllib
from datetime import date, datetime, timezone
ISO = re.compile(r"^\d{4}-\d{2}-\d{2}$")

def parse_review_date(value):
    if not isinstance(value, str) or not ISO.fullmatch(value):
        return None
    try:
        return date.fromisoformat(value)
    except ValueError:
        return None          # 2026-02-30 etc.

def _ver(s):                  # "1.2.3-rc.4" -> ((1,2,3), pre) with prerelease < release
    m = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?", s)
    if not m: raise ValueError(s)
    core = tuple(int(x) for x in m.groups()[:3])
    return core, (0, m.group(4)) if m.group(4) else (1, "")

def satisfies(version, req):   # req like ">= 0.41.0" or "< 2.0.0"; raise ValueError on anything else
    m = re.fullmatch(r"\s*(>=|<=|>|<|=)\s*(\S+)\s*", req)
    if not m: raise ValueError(req)
    op, bound = m.groups()
    a, b = _ver(version), _ver(bound)
    return {">=": a >= b, "<=": a <= b, ">": a > b, "<": a < b, "=": a == b}[op]

# Cargo.lock: all locked versions per crate
lock = tomllib.loads(open("Cargo.lock", encoding="utf-8").read())
by_name = {}
for p in lock["package"]:
    by_name.setdefault(p["name"], []).append(p["version"])
# fail only if EVERY locked version of the row's crate is patched/unaffected (see Pitfall 2)
```

### Planted-defect case (harness idiom, from `check-migration-allowlist_test.sh`)
```bash
# Source: tests/scripts/check-migration-allowlist_test.sh (house pattern)
f_mig="${SCRATCH}/case-renamed-heading.md"
write_migration "${f_mig}" "$(migration_row paladin-fixture Widget Y)"
sed -i 's/^## 12\.2 /## 12.2b /' "${f_mig}"            # the planted defect: renamed heading
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a renamed register heading with a Y row and an empty allowlist"
```

### Checks to run read-only (the executor repeats these for D-14)
```bash
cargo tree --locked --workspace --all-features -e normal,build,dev -i tokio-tar@0.3.1
python3 -I - <<'PY'   # sparse-index lookup of a crate's latest versions and their dependency on a named crate
PY
gh api repos/DF3NDR/paladin-dev-env/rulesets/20868126 --jq '[.rules[]|select(.type=="required_status_checks")|.parameters.required_status_checks[].context]|length'
```

## State of the Art

| Old approach | Current approach | When changed | Impact |
|--------------|------------------|--------------|--------|
| rmcp exact pin `=2.1.0` | caret `"3.12"` with the lock holding the exact version (D-07) | this phase's ADR-0066 | a 3.x advisory fix is a lockfile bump |
| Register `review_date` as decorative text | plain ISO date the guard enforces (D-13) | this phase | "gate that cannot fail" (v0.8.0 lesson) closed |
| Required context named for the baseline | version-free `Semver Checks` (D-17) | this phase | one ruleset edit, ever |
| `testcontainers` on `tokio-tar` | `astral-tokio-tar` (0.27.1+) | upstream 2026 | fix for RUSTSEC-2025-0111 exists but needs a dev-dependency bump |
| `indicatif` on `number_prefix` | `unit-prefix` (0.18) | upstream | fix exists, manifest bump |

**Deprecated/outdated in the tree:** the `why_not_fixable` strings for `quick-xml`, `smartstring`, `lopdf`, `tokio-tar`, `number_prefix`, `fxhash`, `rustls-pemfile`, and the `rsa` reason; `.devcontainer/FILES.md` "Rust 1.93".

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Proposed per-row dates (2027-01-15 / 02-15 / 03-01 / 06-15 / 06-30 / 07-15) | SEC-18 measurement | Too early turns every PR red on a slip; too late weakens the check. Owner-adjustable, D-12/D-15 only fix the principle |
| A2 | A row is red when `date < today` (the review date itself is still green), UTC | GATE-06 | Off by one day at the boundary; matches the ROADMAP "does not turn red on 2027-01-01" wording |
| A3 | Add `patched` (and `unaffected`) as register fields, with an ADR-0024 amendment | GATE-06 | If the owner prefers another source the guard has no offline data; the alternative (advisory-db) is not available offline |
| A4 | The new `Semver Checks` job will be green against 0.11.1 on the merge commit | GATE-07 | The tree has 45 non-planning files changed since `251303bcd` (additive z.ai adapter); unmeasured because `cargo-semver-checks` is not installed. A red first run delays the swap |
| A5 | A static first-log-line probe plus the existing `src/main.rs` unit tests satisfies "first-log-line credential probe in `check-gates`" | GATE-08 | If the owner wants a boot-the-binary probe it cannot be in `check-gates` (no builds); it would be a CI cargo test |
| A6 | Credential-field name heuristic (rule 2) has tolerable false positives | GATE-08 | Not measured; planner should make rule 2 droppable |
| A7 | `[workspace.metadata.cargo-semver-checks]` override should be a named failure, not expanded per member | GATE-04 | Owner might prefer expansion; either way it fails closed |
| A8 | `pdf-extract 0.12` still introduces a new advisory (ttf-parser unmaintained notice, RUSTSEC-2026-0192) | SEC-18 table | If it does not, the `lopdf` row's reason changes again; executor re-measures with a scratch resolve |
| A9 | GitHub `ubuntu-latest` Python is >= 3.11 and awk is POSIX-compatible with mawk | Standard Stack | Existing guards already use `tomllib` and awk, so low risk |
| A10 | Scanning `.planning/` in the key-shape scan is desired | GATE-08 | If excluded the real S1 leak location (an archival document) is not covered |

## Open Questions

1. **Patched-range schema (A3).** Recommended: add `patched` and `unaffected` arrays to every register row, amend ADR-0024. Does the owner accept a schema change, or prefer a stricter alternative? Without it GATE-06's first clause cannot exist offline.
2. **First-log-line probe form (A5).** Static in `check-gates` (recommended, satisfies the literal requirement), plus optionally a CI cargo test that boots `paladin` with sentinel credentials. Plan the optional half only if the owner asks.
3. **Workspace-level semver lint overrides (A7).** Fail, or expand per member?
4. **`check-doc-models` has no CI step.** Fix in the same `ci.yml` edit, or record for another phase?
5. **PR packaging for the bridge.** The phase spans two merges to `main` with a human act between them. The plan structure (a plan that ends at the checkpoint, a follow-up plan gated on the maintainer's recorded confirmation) is the planner's call; this research only fixes the constraints.
6. **Executor measurement that could not run here:** `cargo-semver-checks` against 0.11.1, `cargo deny`/`cargo audit` (not installed), `shellcheck` on new scripts, a scratch resolve of `pdf-extract 0.12`. The crates registry **was** reachable, so `cargo tree` and index lookups were run; the four above were not.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| bash | all guards | yes | 5.2.21 | none needed |
| python3 (`tomllib`) | register, version, findings guards | yes | 3.13.18 | none (guards already require it) |
| mawk | migration allowlist awk | yes | 1.3.4 | keep awk POSIX |
| git | key-shape scan, tests | yes | present | none |
| GNU make | `check-gates`, `test-shell-guards` | yes | 4.3 | none |
| cargo | D-14 `cargo tree` | yes | 1.97.1 | none |
| crates.io index + raw GitHub | measurement | yes (proxy) | reachable | none |
| `gh` (REST read) | ruleset read-back, open PR list | yes (GraphQL blocked: `gh pr list` fails) | present | use `gh api repos/...` REST |
| cargo-audit / cargo-deny | `make security` | **no** | none | CI `Security Audit` and `License & Dependency Policy`; or `cargo install --locked` |
| cargo-semver-checks | GATE-07 local run | **no** | none | CI job; `cargo install cargo-semver-checks --version 0.50.0 --locked` (long) |
| shellcheck | pre-commit hook on new scripts | **no** | none | `pip install shellcheck-py` (CI uses `--severity=warning`) |
| ruleset PUT/UI | GATE-07 swap | maintainer only | n/a | none: human checkpoint |

**Missing with no fallback:** the ruleset edit (by design).
**Missing with fallback:** the four tools above.

## Validation Architecture

`workflow.nyquist_validation` is `true` in `.planning/config.json`.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | bash regression harnesses (`tests/scripts/*_test.sh`), glob-discovered by `make test-shell-guards` |
| Config file | none; each harness is self-contained (scratch `mktemp -d`, trap cleanup, ASSERTIONS/FAILED counters, closing no-mutation checksum) |
| Quick run command | `bash tests/scripts/<guard>_test.sh` |
| Full suite command | `make test-shell-guards` (about 52 s, exit 0 when run 2026-12-02 on the untouched tree) and `make check-gates` (green today) |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| GATE-01 | guard reads §12.2, set equality | harness | `bash tests/scripts/check-migration-allowlist_test.sh` | exists, needs 11->12 rework |
| GATE-02 | missing/renamed/duplicate heading and terminator fail | harness | same | add cases |
| GATE-03 | malformed heading, `out ()`, dup cycle, TBD pointer fail; real log still green | harness | `bash tests/scripts/check-findings-log_test.sh` and `make check-findings-log` | exists, add cases |
| GATE-04 | `warn`, `'allow'`, workspace table, dotted/inline forms detected | harness | `check-migration-allowlist_test.sh` | add cases |
| GATE-05 | unwritable output fails `release_body_fit_for_create`, `_frb_fit_composed_body_in`, `compose_release_body` | harness | `release-body-fit_test.sh`, `finalize-release-body_test.sh`, `create-or-reuse-release_test.sh` | exist, add cases |
| GATE-06 | patched-range and past/free-text/invalid `review_date` fail; two-version crate green | harness | `bash tests/scripts/check-advisory-register_test.sh` | **missing, Wave 0** |
| GATE-07 | baseline read from script; both job names run it; ruleset coupling | harness + CI + manual | `bash tests/scripts/check-semver_test.sh`; `bash tests/scripts/check-workflow-triggers_test.sh`; read-back `gh api .../rulesets/20868126` | exist; read-back is manual-only (maintainer act) |
| GATE-08 | planted key shape and planted whole-config log line fail; fixtures and placeholders pass | harness | `bash tests/scripts/check-key-shapes_test.sh`, `check-first-log-line_test.sh` | **missing, Wave 0** |
| GATE-09 | each literal class red on a planted disagreement; green at 1.88; Docker floor | harness | `bash tests/scripts/check-version-strings_test.sh` | exists, add class cases |
| SEC-06 | ADR files exist, numbered 0064-0066, indexed in PROMOTION.md | file check | `ls .planning/decisions/006[456]-*.md` and `grep -c '^| 006[456]' .planning/decisions/PROMOTION.md` | manual/shell one-liner |
| SEC-18 | every row has a plain ISO date >= today; 23 rows mirrored; `make security` green | guard + CI | `make check-advisory-register` (after GATE-06) | after GATE-06 |

### Sampling Rate
- **Per task commit:** the touched guard's `_test.sh` plus `make check-gates`.
- **Per wave merge:** `make test-shell-guards` and `make check-gates`.
- **Phase gate:** both green; `make api-surface` unchanged; `make clean-code`; CI `License & Dependency Policy`, `Security Audit`, both `Semver Checks` jobs green on the PR 1 head and merge commit.

### Wave 0 Gaps
- [ ] `tests/scripts/check-advisory-register_test.sh` (+ path/clock seams in the guard) covers GATE-06, SEC-18
- [ ] `tests/scripts/check-key-shapes_test.sh` and `tests/scripts/check-first-log-line_test.sh` (+ guard scripts and allowlist) cover GATE-08
- [ ] `check-semver_test.sh` reads `SEMVER_BASELINE_VERSION` from the script instead of `BASELINE="0.11.0"`
- Framework install: none.

## Security Domain

`security_enforcement` is absent from `.planning/config.json`, so this section applies.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V1 Architecture / decisions | yes | ADR records (this phase's deliverable) |
| V5 Input Validation | yes | guards parse repository files (TOML/YAML/JSON/markdown) with structured parsers; python `-I`; anchored regexes; no `eval`; fixture content treated as data |
| V7 Error Handling and Logging | yes | the first-log-line probe; key-shape scan output redacts the match; no config rendered in a log macro |
| V10 Malicious Code / V14 Config, supply chain | yes | exception-register governance; patched-range and expiry enforcement; `make security` stays green; no new dependency |
| V2/V3/V4/V6 | no | no authentication, session, access-control or cryptography code is touched |

### Known Threat Patterns
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Gate passes silently on missing input (renamed heading, empty set) | Tampering / Repudiation | exactly-one-heading checks, named failures, never-vacuous convention (D-04) |
| Stale suppression outlives its fix or expiry | Elevation of privilege (unpatched code stays accepted) | GATE-06 patched-range and `review_date` checks |
| Secret printed to CI log by the scanner or by a startup log line | Information disclosure | redacted scanner output; GATE-08 probe; redacting `Debug` impls |
| Real key hidden by a file-level or keyword exemption | Information disclosure | per-literal allowlist with `STALE_ALLOW`, reasons required |
| Ruleset changed by an agent | Elevation of privilege | human checkpoint only; agents may read, never PUT |
| Shell injection through a tracked file name | Tampering | `git ls-files -z`, quoted expansion, no `eval` |
| Required-check rename strands merges or silently drops a gate | Denial of service / Tampering | two-PR bridge, `check-workflow-triggers.sh` clause 3, swap gated on a green new job |

## Sources

### Primary (HIGH confidence)
- Repository tree, read in full: `scripts/check-migration-allowlist.sh`, `check-advisory-register.sh`, `check-findings-log.sh`, `check-version-strings.sh`, `check-semver.sh`, `check-workflow-triggers.sh`, `release-body-fit.sh`, `finalize-release-body.sh`, `create-or-reuse-release.sh`; `tests/scripts/check-migration-allowlist_test.sh`, `check-version-strings_test.sh`, `check-semver_test.sh`; `Makefile`, `.github/workflows/ci.yml`, `.github/rulesets/protect-main-branch.json`, `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml`, `MIGRATION.md`, `Cargo.toml`, `Cargo.lock`; ADR-0024, -0036, -0044, -0063 and `PROMOTION.md`; folded todos and `52-REVIEW.md`/`56-REVIEW.md`.
- crates.io sparse index (`https://index.crates.io/...`), read 2026-12-02: rmcp 3.x (3.12.0 rust 1.88), sqlx 0.9.0/0.9.1 (rust 1.94.0), rsa 0.10.0, croner 5.0.1 features, rust-s3/aws-creds/minidom/rxml/pdf-extract/testcontainers/bollard/indicatif/scraper/selectors/qdrant-client/tonic dependency tables, 0.11.1 for all 12 crates.
- `rustsec/advisory-db` shallow clone (2026-12-02): `[versions]` for all 23 register advisories plus rmcp -0189/-0461, `ttf-parser` -0192, `astral-tokio-tar` -0145/-0440.
- `cargo tree --locked` run in this container (2026-12-02), `git grep` over 5029 tracked files, `gh api` REST reads (ruleset 20868126, open PRs).
- gitleaks v8.21.2 `.pre-commit-hooks.yaml` (raw GitHub).
- `git ls-remote https://github.com/dtolnay/rust-toolchain.git` (refs 1.88, 1.93, 1.94, 1.95).

### Secondary (MEDIUM confidence)
- `.planning/research/{SUMMARY,STACK,PITFALLS,ARCHITECTURE}.md` (2026-12-02) used as input and re-verified against the tree where the claim was checkable (Pitfalls 3, 5, 6, 9).

### Tertiary (LOW confidence)
- Anything tagged `[ASSUMED]` in the Assumptions Log (dates, probe heuristics, A4 semver result).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH, no new dependency; tools read from the tree.
- Architecture / sequencing: HIGH for the coupling facts (guard clause 3, CI wiring, unchecked writes), MEDIUM for the bridge packaging.
- Pitfalls: HIGH for those reproduced or measured (cp failure, quick-xml two-version, 0.1.88 trap, Docker floor), MEDIUM for GATE-08 heuristics.

**Research date:** 2026-12-02
**Valid until:** about 2026-12-16 for the upstream-version tables (advisories and crate releases move; the executor re-measures per D-14 anyway); the tree-structure findings hold until the guards are edited.
