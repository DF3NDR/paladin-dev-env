---
phase: 70
slug: ci-evidence-documentation-currency
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
threats_open_below_threshold: 0
asvs_level: 1
block_on: high
register_authored_at_plan_time: true
created: 2026-12-31
---

# Phase 70 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

The register is the union of the `<threat_model>` tables of plans 70-01 to 70-18: 50 threats
(T-70-01 to T-70-50) and one T-70-SC row per plan. The auditor verified that each mitigation exists;
it did not scan for new threats. No SUMMARY has a "Threat Flags" section.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Fork pull request to CI | Code from a foreign head repository runs in the `pull_request` workflows | Must not reach `CODECOV_TOKEN` or any other secret |
| CI job to Codecov | The Coverage job uploads `lcov.info` through `codecov/codecov-action@v5` | Coverage report and the upload token |
| Session and CI logs to committed evidence | Terminal output, job logs and a fetched provider page are quoted in `.planning/` and `docs/` | Variable names and placeholders only; no credential value, user name or home path |
| Published docs to an operator's shell | Commands and YAML on the docs pages are pasted into clusters, containers and config files | `paladin-secrets` keys, API keys, garrison paths |
| Docs and test files to the guards | The guard scripts parse repository text (register, docs, workflows) | Untrusted text is parsed, never evaluated |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-70-01 | Repudiation | row 28 review date | medium | mitigate | The source is re-read in Task 1 and the reading recorded in the SUMMARY before the date moves (D-21) (plan 70-01) | closed (read only) |
| T-70-02 | Tampering | anchor clause that matches anything | medium | mitigate | Minimum anchor length, required field, one firing case per failure form (plan 70-01) | closed (run) |
| T-70-03 | Tampering | register payload parsed by python | low | mitigate | `tomllib` only, no evaluation of register text, no write to any file (plan 70-01) | closed (run) |
| T-70-04 | Information Disclosure | always-printed skip rows | high | mitigate | Rows are built from the existing fixed `<VAR> not configured` strings; the exit-1 test asserts a marker in `REDIS_URL` reaches neither stream; the WR-03 tests stay unmodified (plan 70-02) | closed (run) |
| T-70-05 | Information Disclosure | committed snapshots | medium | mitigate | `env_clear()`, temp working directory, five named pass-through variables whose values are never printed; `check-key-shapes.sh` runs in verify (plan 70-02) | closed (run) |
| T-70-06 | Repudiation | docs claiming checks that do not run | medium | mitigate | Page rewritten from the source; docs-parity test fails when the sample and the binary differ (plan 70-02) | closed (run) |
| T-70-07 | Tampering | instructions embedded in the fetched page | medium | mitigate | The page is data: only the named table rows and sentences are quoted, nothing in it is followed, the body stays in scratch (plan 70-03) | closed (read only) |
| T-70-08 | Information Disclosure | evidence and runbook text | high | mitigate | Variable names only, `<redis password>` in place of values, `check-key-shapes.sh` (which scans `.planning/`) in every verify (plan 70-03) | closed (run) |
| T-70-09 | Information Disclosure | the fetch request | low | mitigate | Unauthenticated GET, no key, no project detail in header or URL (plan 70-03) | closed (read only) |
| T-70-10 | Elevation of Privilege | `cargo metadata` in CI on a fork pull request | low | mitigate | `--no-deps --offline` runs no build script and fetches nothing; the job holds no secret; the same call already runs in `check-publish-order.sh` (plan 70-04) | closed (read only) |
| T-70-11 | Tampering | a gate that passes because it matched nothing | medium | mitigate | `CLASS_UNMATCHED` for both classes and `FEATURES_UNREADABLE`, each with a firing case (plan 70-04) | closed (run) |
| T-70-12 | Repudiation | an ignored test nobody knows about | medium | mitigate | Two-way comparison, named failures on empty scans, macro invocations counted (plan 70-05) | closed (run) |
| T-70-13 | Information Disclosure | commands and needs in a public guide | low | mitigate | Variable names only, no values; key-shape scan in verify (plan 70-05) | closed (run) |
| T-70-14 | Tampering | bulk replacement hitting a namespace or the daemon binary | medium | mitigate | The script uses the guard's own rule with its look-behind; silent fixtures for the four legitimate forms; the diff is read line by line (plan 70-06) | closed (run) |
| T-70-15 | Spoofing | docs that install a `paladin` symlink shadowing the daemon | low | mitigate | The symlink line is corrected to `paladin-cli` (plan 70-06) | closed (read only) |
| T-70-16 | Information Disclosure | guard output | medium | mitigate | Names, paths and lines only; a harness case asserts a planted value is absent (plan 70-07) | closed (run) |
| T-70-17 | Repudiation | allowlist used to hide a false setting | medium | mitigate | Reason required, stale entries fail, no `APP_` name allowed by the acceptance criteria (plan 70-07) | closed (run) |
| T-70-18 | Information Disclosure | the rewritten Docker secret example | medium | mitigate | The example keeps the secret in a mounted file and one process's environment; it puts no key in the image, the command line or a log (plan 70-07) | closed (read only) |
| T-70-19 | Elevation of Privilege | new steps on fork pull requests | low | mitigate | Trigger stays `pull_request`; the job uses no secret; the steps are offline scripts; `check-workflow-triggers.sh` runs in verify (plan 70-08) | closed (run) |
| T-70-20 | Denial of Service | a false positive blocking every merge | medium | mitigate | Each guard names file and line and how to fix or excuse it; harnesses pin the silent cases (plan 70-08) | closed (run; fixed 2026-12-31) |
| T-70-21 | Information Disclosure | mapper quoting a credential | medium | mitigate | The agent definition forbids it, the prompt repeats it, `check-key-shapes.sh` runs in verify (plan 70-09) | closed (run) |
| T-70-22 | Tampering | other maps overwritten | low | mitigate | Two single-document prompts; verify asserts the exact changed set (plan 70-09) | closed (read only) |
| T-70-23 | Information Disclosure | CODECOV_TOKEN and fork code | high | mitigate | Trigger stays `pull_request` (GitHub withholds secrets from forks); the `if:` guard skips the step for a foreign head repository; verify asserts both (plan 70-10) | closed (run) |
| T-70-24 | Information Disclosure | token in evidence, log quotes or the session | high | mitigate | Instructions say never to paste it; only the token's presence is quoted; key-shape scan in verify (plan 70-10) | closed (run) |
| T-70-25 | Tampering | `codecov/codecov-action@v5` is a moving tag that receives the token | medium | accept | The token can only upload coverage for this repository and the statuses do not gate; the tag form matches every other action in the workflow; no new action is added (plan 70-10) | closed (accepted risk, logged below; read only) |
| T-70-26 | Denial of Service | a Codecov outage blocks merges through a required check | medium | accept | Chosen in D-02; the step comment and the guide name the remedy (re-run the job) (plan 70-10) | closed (accepted risk, logged below; read only) |
| T-70-27 | Information Disclosure | pasted terminal output | medium | mitigate | The runbook asks for `<redis password>` and variable names only; the executor removes user names and home paths before committing; key-shape scan in `check-gates` (plan 70-11) | closed (run) |
| T-70-28 | Repudiation | a walk recorded without being done | medium | mitigate | Blocking human step, commit ancestry check, no field filled from predictions (plan 70-11) | closed (read only) |
| T-70-29 | Tampering | allowlist used to silence a real setting | medium | mitigate | Entries are per file and per name, each reason names the reading test or tool, `STALE_ALLOW` removes leftovers, and the diff adds none for the onboarding page (plan 70-12) | closed (run) |
| T-70-30 | Information Disclosure | a real credential in the template, page or manifest | low | mitigate | No credential value is added or changed, and the two new lines hold a host and a port; `check-key-shapes.sh` runs in `make check-gates` (plan 70-12) | closed (run) |
| T-70-31 | Denial of Service | renamed Secret keys stopping existing pods | medium | mitigate | The Secret keys keep their names; verify asserts that every reference resolves in the example Secret (plan 70-12) | closed (run) |
| T-70-32 | Tampering | an old report published as a commit's coverage | medium | mitigate | File untracked, removed before measuring, upload conditional on its presence; each has a harness case (plan 70-13) | closed (run) |
| T-70-33 | Repudiation | the upload silently never runs because the condition is wrong | medium | mitigate | Truth table over the parsed condition; `Coverage summary` fails a run that passed without a report; human check on the first push run (plan 70-13) | closed (run) |
| T-70-34 | Information Disclosure | CODECOV_TOKEN and fork code | high | mitigate | Fork and Dependabot clauses kept and pinned by the truth table; the trigger stays `pull_request`, checked by `check-workflow-triggers` (plan 70-13) | closed (run) |
| T-70-35 | Tampering | `rm -f` in the wrong directory | low | mitigate | One fixed file name, after the `cd` to the repository root, under `set -e`; the harness runs a copy in scratch (plan 70-13) | closed (run) |
| T-70-36 | Information Disclosure | credential-shaped text copied into a map | medium | mitigate | The entry cites the evidence file instead of quoting it; `check-key-shapes.sh` runs in verify (plan 70-14) | closed (run) |
| T-70-37 | Repudiation | a map or SUMMARY that claims more than was run | medium | mitigate | Verdict per entry, gate results with exit status, "not run" as an allowed value, maintainer items listed as open (plan 70-14) | closed (read only) |
| T-70-38 | Tampering | the test creates `/var/lib/paladin/...` from a documented path | medium | mitigate | `path` is replaced by a file in a temporary directory before `instantiate_garrison`, which creates parent directories (plan 70-15) | closed (run) |
| T-70-39 | Information Disclosure | an `encryption` section that nothing reads | medium | mitigate | Removed from the agent example; the test reports every ignored top-level key on the pages (plan 70-15) | closed (run) |
| T-70-40 | Repudiation | a test that checks nothing | medium | mitigate | A page without a matching block fails; five firing cases; the exception must still fail (plan 70-15) | closed (run) |
| T-70-41 | Denial of Service | a pasted command removes required keys, and pods fail to start | high | mitigate | Merge patch on named keys only; the harness rejects create, apply and unknown keys (plan 70-16) | closed (run) |
| T-70-42 | Information Disclosure | an API key in shell history | medium | mitigate | The page says so and names `--patch-file`; stand-in values only, checked by `check-key-shapes.sh` (plan 70-16) | closed (run) |
| T-70-43 | Denial of Service | a restart of the shipped object store deletes its data | medium | mitigate | The page states it next to the command that causes it (plan 70-16) | closed (read only) |
| T-70-44 | Tampering | a secret written to the wrong namespace | medium | mitigate | `-n paladin` on every writing command, required by the harness (plan 70-16) | closed (run) |
| T-70-45 | Denial of Service | a copied section stops the application at startup | medium | mitigate | Each section is loaded and validated by the test; the guide names the five required keys (plan 70-17) | closed (run) |
| T-70-46 | Repudiation | an example outside the checked pages | medium | mitigate | The walk over `docs/src` fails on an unlisted block and on an unused exception (plan 70-17) | closed (run) |
| T-70-47 | Tampering | a documented database path opened by the test | low | mitigate | The application check loads and validates only; it opens no database (plan 70-17) | closed (run) |
| T-70-48 | Tampering | a user loses provider keys after choosing Merge because the page calls it safe | high | mitigate | The page names the losses, says that there is no backup and advises a copy; a two-way test ties the text to the merge. The code fix is the pending CR-01 todo, before Phase 71 (plan 70-18) | closed (run) |
| T-70-49 | Information Disclosure | key-shaped values in the page or in the test | low | mitigate | Inert labels only; `check-key-shapes.sh` runs in verify (plan 70-18) | closed (run) |
| T-70-50 | Repudiation | a record that claims more than was run | medium | mitigate | Exit status per gate command, "not run" as an allowed value, maintainer items listed as open (plan 70-18) | closed (read only) |
| T-70-SC | Tampering | package installs (one row in each of the 18 plans) | low | accept | No package is added | closed (accepted risk, logged below; run) |

*Status: open · closed · open — below high threshold (non-blocking)*
*"run" means the auditor executed something that tests the mitigation; "read only" means files or git history were read and nothing was executed.*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

### T-70-20 (medium): found open, fixed on 2026-12-31

The declared mitigation is "Each guard names file and line and how to fix or excuse it; harnesses pin
the silent cases". The audit found that `scripts/check-doc-env.sh` named file and line but its failure
output did not say how to fix or excuse a finding. The guard now prints, after its `FAIL:` line, one
`FIX (<CODE>): ...` line per kind of failure present (UNREAD_ENV, ALLOW_MALFORMED, ALLOW_NO_REASON,
STALE_ALLOW, FLAT_KEYS_STALE). The text is fixed and carries no value. Eight new assertions in
`tests/scripts/check-doc-env_test.sh` (81 in all, all pass) pin each line, and that a kind that is
absent and a passing run print none. The exit-2 failures (ZERO_FILES and the like) are unchanged.
The fix was made in the session, not re-audited by the auditor.

### Limits of closed items

- **T-70-24, T-70-08:** `check-key-shapes.sh` has no pattern for a UUID-form upload token or for a
  password inside a URL, so the "scan in verify" part of these mitigations would not catch either.
  The other parts hold, and the auditor's own masked scans found nothing.
- **T-70-28:** the walked commit `c3621020` predates the runbook. The deviation is recorded in
  `70-CI-EVIDENCE.md` and accepted by the maintainer in UAT test 2.
- **T-70-41:** the harness `tests/scripts/doc-secret-commands_test.sh` judges only commands that name
  `paladin-secrets`; a bare `kubectl apply -f <file>` added to the page would pass it. The current
  page has no such command.
- **T-70-48:** the page states the losses and a test ties two of the five to the merge code; the other
  three were checked by reading. The code defect (CR-01) remains and is carried by todo
  `2026-12-27-onboarding-merge-drops-other-provider-keys`, `settle_before: phase 71`.
- **T-70-05:** the register says five pass-through variables; the test passes four and sets `NO_COLOR`.
- **T-70-17:** the allowlist holds no `APP_` entry, but the guard itself does not forbid one.
- **T-70-31:** the reference check was run once, by the plan and again by the auditor; it is not a committed guard.

### Not checked

- Whether the bare-host walk was performed as recorded (T-70-28).
- The fetch request itself (T-70-09) and session transcripts (T-70-24).
- A real fork pull request on GitHub (T-70-23, T-70-34); the `if:` condition is evaluated by `tests/scripts/coverage_test.sh` only.
- Codecov's limit on the token's scope (T-70-25).
- Any `kubectl` or `docker` command (T-70-18, T-70-41) in the audit. The maintainer passed the 70-16 cluster check in UAT test 10.
- The interactive wizard (T-70-48).

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-70-01 | T-70-25 | `codecov/codecov-action@v5` is a moving tag that receives the upload token. The token can only upload coverage for this repository, the Codecov statuses are informational (`.codecov.yml`), the tag form matches every other action in the workflow, and the phase added no action. Codecov's scope limit was not checked here. | Plan 70-10 disposition (plan approved by the maintainer) | 2026-12-31 (logged) |
| AR-70-02 | T-70-26 | A Codecov outage can block merges through the required `Coverage` check. Chosen in decision D-02 (`70-CONTEXT.md`); the step comment in `ci.yml` and the testing guide name the remedy, a re-run of the job. | Decision D-02 | 2026-12-31 (logged) |
| AR-70-03 | T-70-SC (plans 70-01 to 70-18) | No package, action or install step is added. Confirmed: no commit of the phase touches `Cargo.toml`, `Cargo.lock`, `deny.toml`, `.cargo/`, a Dockerfile or a `uses:` line. | Plan dispositions | 2026-12-31 (logged) |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-31 (audit) | 51 unique ids (50 + T-70-SC; 68 register rows) | 50 (3 of them accepted risks) | 1, medium, below the `high` threshold (T-70-20); 0 blocking | gsd-security-auditor (ASVS level 1), via /gsd-secure-phase 70 |
| 2026-12-31 (fix) | 51 unique ids | 51 (3 of them accepted risks) | 0 | /gsd-verify-work session: T-70-20 fixed in `scripts/check-doc-env.sh`, harness 81 of 81 |

Executed by the auditor, all exit 0: the guards `check-codeql-dismissals`, `check-key-shapes`,
`check-ignore-inventory`, `check-cli-name`, `check-doc-env`, `check-version-strings`,
`check-workflow-triggers`, `check-publish-order`; their harnesses under `tests/scripts/`; 39 tests of
`--test cli`; probes on scratch copies (removing each CI guard clause makes the truth table fail).
The auditor changed no file.

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed (T-70-20, found open at medium, was fixed on 2026-12-31)
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-31
