# Phase 70: CI Evidence & Documentation Currency - Context

**Gathered:** 2026-12-24
**Status:** Ready for planning

<domain>
## Phase Boundary

Make what a contributor or operator reads and runs true. Nine requirements:

- CIREL-11: the Codecov upload authenticates and fails the job on error, and no longer sweeps
  non-coverage JSON files.
- CIREL-12: the bare-host coverage path (`make services-up`, password-protected Redis, then
  `make coverage`) is walked and the result recorded.
- DOCS-09: the testing guide has an `#[ignore]` inventory.
- DOCS-10: copy-paste Cargo snippets name only features that exist.
- DOCS-11: the docs name no environment variable that no code reads, and the `paladin-cli` rename
  is complete, including the CLI's own messages.
- DOCS-12: `paladin-cli setup-check` prints its sections in a stable order with no bare headings on
  a keyless run.
- DOCS-13: the `EmbeddingPort` literal backslash-n, the split doc comment in `worker.rs` and the
  stale "latest run" wording are fixed.
- DOCS-14: `CODEQL-DISMISSALS.md` line anchors are current, and `.planning/codebase/CONCERNS.md`
  and `TESTING.md` are refreshed.
- DOCS-15: the OpenAI 429 header-name evidence rests on a fetched quote.

No new capability is added. The only source changes are the `setup-check` output, the CLI's own
message strings and rustdoc text; everything else is CI configuration, check scripts, docs and
planning records. The docs are written against the finished code of Phases 67, 68 and 69.

</domain>

<decisions>
## Implementation Decisions

### Codecov upload (CIREL-11)
- **D-01:** The upload is kept and authenticated. The removal branch of CIREL-11 is dropped; do not
  plan a `checkpoint:decision` between "authenticate" and "remove". (The owner asked why removal
  was being considered, then locked "authenticate now".)
- **D-02:** The upload step sets `fail_ci_if_error: true` and passes `CODECOV_TOKEN`, so an upload
  failure turns the job red.
- **D-03:** The upload is skipped on fork pull requests, which cannot read the secret. It runs and
  can fail only where the secret is available (pushes and same-repository PRs). Fork PRs remain
  gated by the 82% `cargo llvm-cov --fail-under-lines` floor.
- **D-04:** The upload sends only the coverage report and does not sweep other files (the Phase 47
  finding that the Codecov CLI picked up non-coverage JSON files).
- **D-05:** Ordering is secret first, then change. A `checkpoint:human-action` asks the maintainer
  to add the `CODECOV_TOKEN` repository secret before the `ci.yml` change is committed. The
  requirement is proven by one green, authenticated upload on a real CI run, recorded as evidence.
- **D-06:** Codecov's project and patch statuses stay informational (`.codecov.yml` unchanged in
  that respect). The single binding coverage figure remains the 82% floor of ADR-0006. The stale
  `ci.yml` comment that says `fail_ci_if_error` is deliberately unset is rewritten to match.

### Keeping docs true (DOCS-09, DOCS-10, DOCS-11)
- **D-07:** DOCS-10 is fixed and guarded. Drop the nonexistent `storage-sqlite` feature from
  `docs/src/api-reference/crate-map.md` and correct any other snippet, then extend
  `scripts/check-version-strings.sh` so every `features = [...]` entry in the docs is verified
  against `cargo metadata` and CI fails on a feature that does not exist.
- **D-08:** DOCS-11 environment variables are fixed and guarded. A check script compares the
  environment variable names in `docs/src` and `README.md` against what the code reads, with a
  small allowlist file for justified exceptions, in the style of `scripts/check-doc-models.sh` and
  its `.allowlist`.
- **D-09:** DOCS-09 is a hand-written table in `docs/src/contributing/testing-guide.md` listing each
  ignored test and what it needs (API key, Docker service, Qdrant, MySQL, live MCP), plus a check
  script that fails CI when an `#[ignore]` site is missing from the table or the table names one
  that no longer exists.
- **D-10:** The `paladin-cli` rename is finished and guarded. A check fails on a bare
  `paladin <subcommand>` invocation left in the docs or in the CLI's own strings.
- **D-11:** Every new guard gets a Makefile target and runs in CI as a merge-blocking check,
  alongside the existing `check-*` scripts.

### setup-check output (DOCS-11, DOCS-12)
- **D-12:** Sections print in the fixed order System, Environment, LLM Provider, Service, which is
  the order the `CheckCategory` enum already declares.
- **D-13:** On a keyless run, with or without `--verbose`, each skipped provider or service prints
  its own "not configured" row naming its variable (for example `OPENAI_API_KEY not configured`).
  No section heading is ever printed bare. Exit codes are unchanged.
- **D-14:** The `PALADIN_REQUEST_TIMEOUT=10000 paladin-cli setup-check` step is deleted from
  `docs/src/appendix/cli-setup-check.md`. The variable is not implemented; this phase adds no
  configuration surface.
- **D-15:** A CLI snapshot test pins the keyless `setup-check` output, and the sample output in
  `cli-setup-check.md` is copied from that snapshot, so a layout change shows up as a failing
  snapshot.

### Evidence and refresh scope (CIREL-12, DOCS-14, DOCS-15)
- **D-16:** DOCS-15 rests on a quote fetched from OpenAI's documentation, not on a live API call
  and not on attestation. Record the verbatim text, the URL and the fetch date, and replace the
  2026-10-09 operator attestation. No API key and no spend.
- **D-17:** CIREL-12 is walked by the maintainer from a runbook. The plan writes a step-by-step
  runbook and a `checkpoint:human-action`; the executor does not attempt the walk in a container.
  The documentation plans do not wait on it.
- **D-18:** The raw evidence (host, commands, coverage figure, date, any trap hit, the OpenAI quote
  and its URL, the green Codecov run) goes in `70-CI-EVIDENCE.md` in the phase directory, following
  the `47-CI-EVIDENCE.md` and `58-CI-EVIDENCE.md` precedent. The testing guide and the Cadence
  rustdoc are corrected where the walk or the quote shows them wrong.
- **D-19:** Only `.planning/codebase/CONCERNS.md` and `.planning/codebase/TESTING.md` are re-mapped,
  with the codebase mapper. The other five maps are not refreshed in this phase.
- **D-20:** The stale `CODEQL-DISMISSALS.md` anchors are refreshed, and
  `scripts/check-codeql-dismissals.sh` is extended so an anchor that no longer points at the
  dismissed statement fails CI.

### Plan-phase owner decisions (2026-12-24, after research)
- **D-21:** All stale `CODEQL-DISMISSALS.md` anchors are refreshed (research found 19 of 45, not
  only rows 40 and 49). Row 28, whose `review_date` is 2026-12-31, is re-reviewed in the same task
  and its date moved to 2027-06-30, the batch date the other rows use.
- **D-22:** The rename covers the binary's reported name as well as the strings. The command name
  in `src/bin/paladin-cli.rs` becomes `paladin-cli`, so `--version` and the help header say
  `paladin-cli`; all bare `paladin <subcommand>` strings in the guard's scope are corrected (335
  at research time); the D-10 guard pins the command name. The output change gets a CHANGELOG
  entry.
- **D-23:** `docs/src/appendix/cli-setup-check.md` is rewritten to match the code. Every claim the
  code does not back is removed (the MinIO check, Redis PING, version and memory, API-key rows under
  `Environment:`, model lists, timings, and the implication that `paladin-cli` loads `.env`). The
  behaviour gaps themselves (`.env` not loaded, `--quiet` parsed and ignored) are filed as todos and
  not fixed in this phase.
- **D-24:** The Cadence rustdoc states the parser's real header precedence next to the fetched
  OpenAI quote. The mismatch with the guide (which prefers `retry-after-ms` over `Retry-After`) and
  the unread `x-should-retry` header are filed as a todo. No parser behaviour changes in this phase.

### Claude's Discretion
- DOCS-13: the three rustdoc and wording fixes are mechanical; wording is the planner's and
  executor's call.
- The exact wording of the "not configured" rows and of the renamed CLI messages.
- How existing tests or snapshots that pin the old `setup-check` output are updated.
- Whether the new guards are new scripts or extensions of existing ones, beyond D-07 and D-20
  which name the script to extend.
- Which CI job hosts the new guards.

### Folded Todos
All twelve pending todos tagged `resolves_phase: 70` are folded into scope:
- `2026-11-05-codecov-upload-fails-silently.md` (R-72) — CIREL-11; resolved by D-01..D-06.
- `2026-11-05-walk-bare-host-coverage-path.md` (R-55) — CIREL-12; D-17, D-18.
- `2026-11-05-ignore-inventory-in-testing-guide.md` (R-21) — DOCS-09; D-09.
- `2026-11-05-cargo-snippets-name-nonexistent-features.md` (R-26) — DOCS-10; D-07.
- `2026-11-05-docs-name-unread-paladin-request-timeout.md` (R-52) — DOCS-11; D-08, D-10, D-14.
- `2026-11-02-setup-check-first-run-output.md` (DF-16, DF-17) — DOCS-11, DOCS-12; D-10, D-12..D-15.
- `2026-11-05-embedding-port-rustdoc-literal-backslash-n.md` — DOCS-13.
- `2026-11-05-worker-doc-comment-split-across-wrong-item.md` (57-REVIEW IN-01) — DOCS-13.
- `2026-11-05-stale-latest-run-wording-after-d02-rename.md` (57-REVIEW IN-02) — DOCS-13.
- `2026-11-05-stale-codeql-dismissal-line-anchors.md` (R-12) — DOCS-14; D-20.
- `2026-11-05-refresh-codebase-concerns-and-testing-docs.md` (R-24) — DOCS-14; D-19.
- `2026-11-05-openai-429-header-name-fetched-quote.md` (R-88, V-13) — DOCS-15; D-16. The todo
  words the fix as a fetch "against the live API"; the owner chose the documentation quote instead.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope and requirements
- `.planning/ROADMAP.md` — Phase 70 section: goal, four success criteria, scope notes on human gates
- `.planning/REQUIREMENTS.md` — CIREL-11, CIREL-12, DOCS-09 through DOCS-15
- `.planning/todos/pending/` — the twelve files listed under Folded Todos; each names files and
  line numbers

### Coverage and CI
- `.planning/decisions/0006-coverage-gate.md` — ADR-0006, the single 82% line-coverage floor
- `.github/workflows/ci.yml` — the `Upload coverage to Codecov` step and its comment (near line 1645)
- `.codecov.yml` — informational status configuration
- `.planning/milestones/v0.11.0-phases/47-v0-11-0-crate-release/47-CI-EVIDENCE.md` — the silent
  upload failure and the JSON sweep finding
- `.planning/milestones/v0.11.1-phases/58-crate-release/58-CI-EVIDENCE.md` — evidence-file format
- `.planning/milestones/v0.11.1-phases/58-crate-release/58-AUDIT-DISPOSITIONS.md` — register rows
  R-12, R-21, R-24, R-26, R-52, R-55, R-72, R-88

### Docs and CLI
- `docs/src/contributing/testing-guide.md` — home of the `#[ignore]` inventory and the coverage steps
- `docs/src/api-reference/crate-map.md` — the `storage-sqlite` snippets
- `docs/src/appendix/cli-setup-check.md` — sample output and the `PALADIN_REQUEST_TIMEOUT` step
- `src/application/cli/commands/setup_check.rs`, `src/application/cli/commands/onboarding.rs`,
  `src/application/cli/templates/env.rs` — the CLI's own messages

### Security and evidence
- `CODEQL-DISMISSALS.md` and `scripts/check-codeql-dismissals.sh` — anchors and their guard
- `crates/paladin-llm/src/cadence.rs` — the 429 header handling the OpenAI quote supports
- `https://developers.openai.com/api/docs/guides/rate-limits` — OpenAI rate-limits guide
  (`platform.openai.com/docs/guides/rate-limits` redirects here)

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `scripts/check-version-strings.sh`: already scans copyable version strings in README, `docs/src`,
  `k8s/` and `openapi.json`; D-07 extends it to feature names.
- `scripts/check-doc-models.sh` with `check-doc-models.allowlist`: the script-plus-allowlist shape
  D-08 follows. `check-env-mutation.sh` and `check-key-shapes.sh` use the same shape.
- `scripts/check-codeql-dismissals.sh`: the guard D-20 extends.
- The `CLI Snapshot Tests` CI job (`cli-tests`, `--features cli`): where the D-15 snapshot runs.
- `CheckCategory` in `setup_check.rs`: declares System, Environment, Provider, Service in the order
  D-12 fixes.

### Established Patterns
- Every docs guard is a `scripts/check-*.sh` with a Makefile target, run in CI as a blocking check.
- Evidence is recorded in a phase `*-CI-EVIDENCE.md` with commands, run ids and dates.
- "Measured, not assumed": a claim in the docs is backed by a run or a fetched source.

### Integration Points
- `setup_check.rs` groups results in a `HashMap<String, Vec<_>>` and prints it in iteration order
  (near line 293); `Skip` rows print only under `--verbose` (near line 325).
- `ci.yml` uploads with `codecov/codecov-action@v5`, `if: always()`, `files: lcov.info`,
  `flags: combined`, and no `fail_ci_if_error`.
- There are 64 `#[ignore]` attributes across `crates/`, `src/` and `tests/` at the time of writing.
- `PALADIN_REQUEST_TIMEOUT` appears only at `docs/src/appendix/cli-setup-check.md:367`.

</code_context>

<specifics>
## Specific Ideas

- The network environment "Paladin V12" now allows `platform.openai.com` and
  `developers.openai.com`. On 2026-12-24 the rate-limits guide returned HTTP 200 and its text names
  `retry-after-ms`, `Retry-After` and the `x-ratelimit-*` headers, so the D-16 quote can be fetched
  from a cloud session. `docs.codecov.com` is not allowed; the action's own repository on GitHub
  documents its inputs.
- `setup-check` probes OpenAI, Anthropic and DeepSeek keys only. Whether it should also probe a
  z.ai key was raised and not discussed; see Deferred Ideas.

</specifics>

<deferred>
## Deferred Ideas

- Changing the retry-header precedence in the Cadence parser, loading `.env` in `paladin-cli`, and honouring `--quiet` — filed as todos by D-23 and D-24.
- Refreshing the other five codebase maps (ARCHITECTURE, CONVENTIONS, INTEGRATIONS, STACK,
  STRUCTURE). The drift check reports the whole map stale with no mapping commit on record; run
  `/gsd-map-codebase` outside this phase.
- A z.ai provider row in `paladin-cli setup-check` — a new check, not a docs-currency fix.
- Implementing `PALADIN_REQUEST_TIMEOUT` — rejected for this phase by D-14.
- Making Codecov's project and patch statuses gating — rejected by D-06; would add a second
  coverage gate beside ADR-0006.

### Reviewed Todos (not folded)
Twenty-two other pending todos matched Phase 70 on generic keywords only (for example the Treasurer
webhook secret items, `AdmissionSettlement::drop`, worker nack redelivery, the fence-marker TTL cap,
the server image boot defect of 2026-12-24). None is tagged `resolves_phase: 70`, and each is a
code or configuration defect outside this phase's boundary. They stay pending.

</deferred>

---

*Phase: 70-CI Evidence & Documentation Currency*
*Context gathered: 2026-12-24*
