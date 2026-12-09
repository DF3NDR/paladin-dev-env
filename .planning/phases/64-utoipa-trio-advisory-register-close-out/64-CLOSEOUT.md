# Phase 64 close-out record: SEC-15, SEC-17, SEC-19, SEC-20 and D-15 to D-18

**Phase:** 64-utoipa-trio-advisory-register-close-out
**Opened by:** plan 64-06 (the D-17 section below). Plan 64-07 appends the D-15, D-16 and D-18 sections.
**Written (UTC):** 2026-12-09T01:14:33Z
**Branch:** `claude/inspiring-rubin-pf3kvg`
**Settled lock SHA:** `457cb805757ad1c817970c07a05477005c6fc264`
(HEAD when the table was taken. `Cargo.lock` was last changed by `65d8252`, and `git diff --quiet 457cb80 -- Cargo.lock`
exits 0. Plan 64-07 is the only plan left and its `files_modified` lists `SECURITY-EXCEPTIONS.md` and this file, not
`Cargo.lock`, so no later plan of this phase moves the lock.)

Tools: cargo 1.97.1 (c980f4866 2026-06-30), Python 3.13.18 (`python3 -I`, `tomllib`), git.

## D-17 SEC-19 completeness

D-17 asks for a one-off checked table, not a standing guard. No script was added to `scripts/` or the repository: the two
helper scripts named below lived in the session scratchpad only.

### Moved-major crates, computed against the v0.11.1 release merge

Command: a `python3 -I` script that reads `git show 251303bcd:Cargo.lock` (the v0.11.1 release merge) and the current
`Cargo.lock`, reads every `Cargo.toml` in the workspace (root, `crates/*`; `[dependencies]`, `[dev-dependencies]`,
`[build-dependencies]`, target tables and `[workspace.dependencies]`, resolving `package =` renames), and lists each
direct dependency whose set of majors (for 0.x, minors) differs. Helper sha256
`85328c903c5848fc8687d4d3e454e0670f71ce743667cfabcc7b2600aa14cff2`.

Direct dependencies of a workspace crate whose major set changed:

| Crate | At 251303bcd | At the settled lock | Reading |
|-------|--------------|---------------------|---------|
| `sqlx` | 0.8.6 | 0.9.1 | moved (SEC-11) |
| `rmcp` | 2.1.0 | 3.12.1 | moved (SEC-07) |
| `utoipa` | 5.5.0 | 6.0.0 | moved (SEC-13) |
| `utoipa-axum` | 0.2.0 | 0.3.0 | moved (SEC-13) |
| `utoipa-swagger-ui` | 9.0.2 | 10.0.2 | moved (SEC-13) |
| `libsqlite3-sys` | 0.30.1 | 0.40.0 | moved; a floor `>= 0.39.0`, never named in a public signature (sweep below finds no hit) |
| `hmac` | 0.12.1 | 0.12.1 and 0.13.0 | a second major added by sqlx 0.9; the workspace requirement is still `"0.12"`, so what the code names did not move |
| `sha2` | 0.10.9 | 0.10.9 and 0.11.3 | same: second major added by sqlx 0.9; requirement unchanged |
| `base64` | 0.21.7 and 0.22.1 | 0.13.1, 0.21.7, 0.22.1 and 0.23.1 | extra majors arrive through other crates; the workspace requirement is still `"0.22"` |
| `fastembed`, `ort` | not locked | 7.1.0, 2.0.0-rc.13 | newly added (optional `local-embeddings`), not a moved major; searched anyway |

`zip` 3.0.0 to 9.4.1 moved too but is a transitive build-dependency of `utoipa-swagger-ui`, so no workspace code can name
it. The same script also lists the transitive packages whose major set changed (`sqlx-*`, `utoipa-gen`,
`utoipa-swagger-ui-vendored`, `jiff` 1.x, `syn` 3.x, `nix` 0.32, `process-wrap` 11, `digest`, `sha1`, `md-5`, `hkdf`,
`whoami`, `flume` and others); the sweep searched all of them by name, since a path such as `digest::` or `jiff::`
would show up in a public signature only if a workspace crate named it.

### The known cases

| Case | Public item(s) | MIGRATION.md line | Result |
|------|----------------|-------------------|--------|
| sqlx pool, SQLite | `SqliteStore::from_pool` (`paladin-storage`) | 47 | PASS |
| sqlx pool, MySQL | `MySqlContentRepository::from_pool` (`paladin-storage`) | 48 | PASS |
| `OpenApiRouter` | `agent_openapi_router`, `run_openapi_router`, `thread_openapi_router` (`paladin-web`) | 49 | PASS |
| `utoipa::openapi::OpenApi` | `build_openapi`, `openapi_spec`, `docs_router` (`paladin-web`) | 50 | PASS |
| the `rmcp` type | `MCPClient::server_capabilities` (`paladin-ai`) | 32 | PASS |
| `utoipa::ToSchema` derive impls (found by the sweep, no row when found) | 47 `paladin-web` request, response and record types, and the `#[doc(hidden)]` `__path_*` items `#[utoipa::path]` generates | 51 | FAIL on the first sweep, row added in this task, now PASS |

Each cited line was read back with `sed -n '<n>p' MIGRATION.md` after the row was written: lines 32, 47, 48, 49, 50 and 51
are 12.2 table rows (12.2 starts at line 24 and ends before 12.3) naming the listed item. The rows on lines 32, 47 and 48
were written by earlier phases and are unchanged by this plan.

### The fresh sweep (multi-line)

Command: `python3 -I sweep.py /home/user/paladin-dev-env` (a throwaway script in the session scratchpad; sha256
`7df9eda1f6f37d36c525b51990681beab4960ce5c9f82aad4dc81d2de8f40fd6`; not in the repository). It reads 646 files:
`crates/*/src/**/*.rs` and `src/**/*.rs`.

What it does:

1. Strips comments and blanks string and char literals, so a path in a doc comment or a string is not a hit.
2. Skips `#[cfg(test)]` items, `pub(crate)`, `pub(super)` and `pub(in ...)` items and private struct fields.
3. Joins each `pub fn`, `pub struct` (public fields only, named and tuple), `pub enum` (every variant), `pub type`,
   `pub trait` (header, every method and associated type), `pub use` and `pub static` or `pub const` into one logical
   text up to the opening brace or semicolon, so a signature wrapped over many lines is read whole. It also joins
   every `impl ... for ...` header and every `#[derive(...)]` on a public struct or enum.
4. Reports an item when its text names a path of any crate in the list (`sqlx`, `sqlx_core`, `sqlx_sqlite`,
   `sqlx_mysql`, `sqlx_postgres`, `rmcp`, `utoipa`, `utoipa_axum`, `utoipa_swagger_ui`, `utoipa_gen`,
   `libsqlite3_sys`, `hmac`, `sha2`, `base64`, `fastembed`, `ort`, `zip`, `digest`, `sha1`, `md5`, `hkdf`, `jiff`,
   `nix`, `process_wrap`, `whoami`, `webpki_roots`, `etcetera`, `flume`, `hashlink`, `block_buffer`, `crypto_common`,
   `const_oid`, `syn`), or an identifier a `use` in the same file imports from one (use trees with braces, `self` and
   `as` renames are parsed), or an identifier that a project-wide `pub use` or `pub type` re-exports from one.

Self-test on a planted fixture (a lib with a signature wrapped over many lines, `pub use rmcp::model::ServerPeerInfo
as Peer`, `pub type Pool = sqlx::MySqlPool`, an enum variant `Db(#[from] sqlx::Error)`, an `impl From<sqlx::Error> for E`,
a private field, a private fn, a `pub(crate)` fn and a `#[cfg(test)]` module): it reported the alias definitions, the
wrapped signature through the `Pool` alias, the `Peer` use, the enum variant and the `impl From` header, and skipped
the private field, the private fn, the `pub(crate)` fn and the test module.

Result on the repository: 57 hits, and `pub use` or `pub type` aliases resolving to a moved crate: none, and no glob
`pub use` of a moved crate (`grep -rn 'pub use [a-z_]*::\*'` filtered to those crates is empty).

| Hits | Items | Classification |
|------|-------|----------------|
| 2 | `SqliteStore::from_pool` (`sqlite_content_repository.rs:61`), `MySqlContentRepository::from_pool` (`mysql_content_repository.rs:65`) | covered, MIGRATION.md lines 47 and 48 |
| 3 | `agent_openapi_router` (`agent_controller.rs:994`), `run_openapi_router` (`run_controller.rs:1376`), `thread_openapi_router` (`thread_controller.rs:1489`) | covered, line 49 |
| 3 | `build_openapi` (`openapi.rs:66`), `openapi_spec` (`openapi.rs:84`), `docs_router` (`openapi.rs:91`) | covered, line 50 |
| 1 | `MCPClient::server_capabilities` (`src/infrastructure/adapters/arsenal/mcp_protocol.rs:340`) | covered, line 32 |
| 1 | `HashAlgorithm::Sha256` (`crates/paladin-core/src/base/service/entity_version_service.rs:144`) | not a case: the enum variant is named `Sha256` and the file imports `sha2::Sha256` inside a function body at line 348; the variant does not name the `sha2` type |
| 47 | `#[derive(utoipa::ToSchema)]` or `#[derive(ToSchema)]` on public `paladin-web` types, listed below | was uncovered; covered after this task by line 51 |

The 47 `ToSchema` derives, by file (`crates/paladin-web/src/`), with the line of each type:

- `agent_controller.rs`: ExecuteRequest (129), TokenUsageResponse (145), ExecuteResponse (190), AgentSummary (259)
- `agent_registry.rs`: AgentSpec (57)
- `assistant_controller.rs`: DefinitionDto (61), CreateAssistantRequest (71), CreateVersionRequest (83),
  ValidationViolationDto (94), AssistantResponse (115), AssistantVersionResponse (151), AssistantListResponse (182),
  AssistantVersionListResponse (191)
- `error.rs`: ApiErrorBody (28), ApiErrorDetail (35)
- `job_store.rs`: JobStatus (26), JobRecord (42)
- `run_controller.rs`: SubmitRunRequest (321), SubmitRunResponse (343), CostDto (357), RunAttributionDto (384),
  RunResponse (403), RunWebhookRequestDto (484), RunWebhookDto (500), RunListResponse (586), CancelRunResponse (599),
  WebhookDeliveryDto (614), WebhookDeliveryListResponse (657)
- `schedule_controller.rs`: WebhookRequestDto (56), WebhookResponseDto (72), CreateScheduleRequest (134),
  PatchScheduleRequest (168), ScheduleResponse (199), ScheduleListResponse (259)
- `thread_controller.rs`: ParleyRequestDto (325), ParleyResponseDto (362), ThreadStateResponse (401),
  ParleyResponseInput (449), ResumeRequest (462), ResumeAcceptedResponse (478), WaypointSummaryDto (503),
  HistoryResponse (538), ThreadSummaryDto (569), ThreadListResponse (584), ThreadResponse (604), ForkThreadRequest (621),
  ForkThreadResponse (636)

Every `paladin-web` module is `pub mod` in `lib.rs`, so all 47 are reachable from the published crate. `grep -rn
'IntoParams\|ToResponse\|IntoResponses'` over `crates/*/src` and `src` finds none, so `ToSchema` is the only derive of
a moved crate.

**The finding.** The earlier research grep read signatures only and so found the five items above and nothing else. A
`#[derive(utoipa::ToSchema)]` is a public trait implementation: a consumer whose own spec is on utoipa 5 and lists one of
these types under `components(schemas(...))` no longer compiles, because the type implements utoipa 6's `ToSchema`. The
`#[utoipa::path]` macro adds the same shape: it emits `#[doc(hidden)] pub struct __path_<handler>` and implements
`utoipa::Path` for it (read in the utoipa-gen 6.0.1 source, `src/path.rs` lines 542 to 545), and the workspace carries
42 `#[utoipa::path]` handlers, so a consumer that passes a handler to utoipa-axum 0.2's `routes!` hits the same wall.
Neither is a function signature, and neither is reported by cargo-semver-checks or the API-surface snapshot. Per D-17 and
SEC-19 empty-case rule, the hit was recorded as FAIL and closed in this task with a 12.2 `N` row (MIGRATION.md line 51,
req `SEC-13, SEC-19`, no allowlist entry), a 12.8 checklist extension (item 14) and a clause in both CHANGELOG entries.
The serialised JSON shape of these types is unchanged, which 12.3 states.

Known limits of the sweep, stated so the closing line is not read as more than it is: it is textual, not type-resolved;
it reads attribute-macro output only for `derive` (the `#[utoipa::path]` output was checked by reading the macro source,
not by expansion); and a type that reaches a public signature only through a re-export by another workspace crate is the
same item as the one it re-exports, which is already a hit.

### Allowlist gate

`make check-migration-allowlist` exits 0 with the new row in place: `Allowlist is set-equal to the MIGRATION.md 12.2
deliberate-breaking register (crate|type pairs).` `.cargo/semver-checks-allowlist.toml` is unchanged
(`git diff 950b069^ HEAD -- .cargo/semver-checks-allowlist.toml` is empty). `ls scripts/ | grep -ci
'public-signature\|sec-19\|migration-sweep'` returns 0: no standing guard exists.

SEC-19 sweep: one further case found (the `utoipa::ToSchema` derive impls and generated `utoipa::Path` items) and closed by the 12.2 row at MIGRATION.md line 51; no other case.

## Plan 64-07 evidence, taken on FINAL_SHA

**FINAL_SHA:** `49e9d2e658a2e1ce9a9819990d61fff9d22a0301` (`docs(64-07): close the 2026-11-20 interim rows in the register
narrative (D-18)`), the last commit of the phase that touches `SECURITY-EXCEPTIONS.md`, `Cargo.lock`, `deny.toml` or
`.cargo/audit.toml`. `Cargo.lock` is unchanged since `65d8252` (the settled lock SHA above still holds). The only commit
after FINAL_SHA is the one that adds this file's plan 64-07 sections, which changes no gate input. Gates were run with a
clean working tree on branch `claude/inspiring-rubin-pf3kvg`.
**Date (UTC):** 2026-12-09. Tools: cargo 1.97.1, `python3 -I`, bash.

## D-18 interim exceptions

The seven rows added 2026-11-20 by `be91dc4` (`chore(security): add governed exceptions for seven advisories pending the
v0.12.0 upgrade`). The Commit column is the commit found by `git log --format='%h %ad %s' --date=short -G'id = "<id>"' --
SECURITY-EXCEPTIONS.md` that removed the row, or for the two kept rows the commit that wrote their long-term form (chrono:
`git log -S'three ADR-0065 event triggers' -- SECURITY-EXCEPTIONS.md`). No marker field was added to any row.

| Id | Crate | Added | Disposition | Commit | State at FINAL_SHA |
|----|-------|-------|-------------|--------|--------------------|
| RUSTSEC-2026-0457 | `rmcp` | 2026-11-20 (`be91dc4`) | deleted | `311de5b` (2026-12-04, `fix(60-01): move rmcp to caret 3.12 and retire its two advisory exception rows`) | absent from register, deny.toml and .cargo/audit.toml |
| RUSTSEC-2026-0462 | `rmcp` | 2026-11-20 (`be91dc4`) | deleted | `311de5b` (same commit) | absent from register, deny.toml and .cargo/audit.toml |
| RUSTSEC-2026-0459 | `libsqlite3-sys` | 2026-11-20 (`be91dc4`) | deleted | `5484bfc` (2026-12-08, `build(63-03)!: move to sqlx 0.9 and MSRV 1.94, floor libsqlite3-sys, retire two advisory rows`) | absent from register, deny.toml and .cargo/audit.toml |
| RUSTSEC-2026-0545 | `zip` | 2026-11-20 (`be91dc4`) | deleted | `4419331` (2026-12-08, `feat(64-02): move paladin-web to utoipa 6 and retire the six zip exceptions`) | absent from register, deny.toml and .cargo/audit.toml |
| RUSTSEC-2026-0548 | `zip` | 2026-11-20 (`be91dc4`) | deleted | `4419331` (same commit) | absent from register, deny.toml and .cargo/audit.toml |
| RUSTSEC-2026-0543 | `chrono` | 2026-11-20 (`be91dc4`) | long-term governed exception | `9ce69e4` (2026-12-02, `docs(59-02): re-date the register rows a v0.12.0 phase retires`: gave the row `review_date = "2027-06-30"` and the three ADR-0065 event triggers in `revisit_condition`) | row kept: owner DF3NDR, `review_date` 2027-06-30, three ADR-0065 event triggers (quoted in SEC-15 below) |
| RUSTSEC-2026-0555 | `chrono-tz` | 2026-11-20 (`be91dc4`) | long-term governed exception | `5f924b8` (2026-12-09, `chore(64-05): carry chrono-tz under a governed long-term exception (D-11)`, the plan 64-05 D-11 fallback) | row kept: owner DF3NDR, `review_date` 2027-06-30, stale-tzdata note, `revisit_condition` is croner >= 5.0.2 with issue #70 closed, or the advisory upgraded to a vulnerability class, or a DST-rule change in a zone the schedules use |

Check from the final tree: `awk '/BEGIN MACHINE-READABLE REGISTER/,/END MACHINE-READABLE REGISTER/' SECURITY-EXCEPTIONS.md |
grep -cE '^id = "RUSTSEC-2026-0(457|462|459|545|548)"'` returns 0, and the same awk over the register finds one row each for
`-0543` and `-0555`. The register note closing the interim framing is in `49e9d2e` (`git show --numstat`: 8 added, 0
deleted lines in `SECURITY-EXCEPTIONS.md`; no row field changed).

## SEC-15 chrono exception

`RUSTSEC-2026-0543` row, read from `SECURITY-EXCEPTIONS.md` at FINAL_SHA `49e9d2e`:

- `owner = "DF3NDR"`
- `review_date = "2027-06-30"`
- `compensating_control = "This advisory is an unmaintained notice, not a known vulnerability, so there is no exploitable condition to compensate for today; cargo-audit and cargo-deny keep scanning chrono for vulnerability-class advisories, which this exception does not suppress."`
- `revisit_condition = "a maintained fork or successor release of chrono is announced; or a vulnerability-class advisory lands against chrono; or sqlx, croner or another direct dependency drops chrono (the three ADR-0065 event triggers); otherwise reviewed again on the review date"`

The `deny.toml` ignore line that mirrors it (`deny.toml:138`, unmaintained class, absent from `.cargo/audit.toml` by design):

```
    "RUSTSEC-2026-0543", # chrono (unmaintained) — workspace date-time type, no patched version; stays on 0.4.x under a governed exception (ADR-0065)
```

## SEC-20 gates on FINAL_SHA

Every command was run in the repository root on a tree at `49e9d2e` with no uncommitted change, exit code read from the
shell. An earlier pass of the same script stopped at `cargo test` with `No space left on device` (rustc-LLVM IO failure
while compiling `paladin-ai`); `target/debug/incremental` was deleted and the whole script was rerun from the first gate.
The table is the rerun; no row is carried over from the failed pass.

| Gate | Command | SHA | Exit | Date (UTC) | Result |
|------|---------|-----|------|------------|--------|
| 1 | `make security` | `49e9d2e` | 0 | 2026-12-09T01:20:31Z | `advisories ok, bans ok, licenses ok, sources ok` (cargo audit and cargo deny) |
| 2 | `./scripts/check-advisory-register.sh` | `49e9d2e` | 0 | 2026-12-09T01:20:31Z | `13 register row(s) checked against 13 deny.toml and 4 .cargo/audit.toml ignore entries; all clauses satisfied.` |
| 3 | `bash tests/scripts/check-advisory-register_test.sh` | `49e9d2e` | 0 | 2026-12-09T01:20:33Z | `27 assertion(s) passed.` |
| 4 | `make check-workflow-suppressions` | `49e9d2e` | 0 | 2026-12-09T01:20:33Z | 7 workflow files, 179 run steps, no inline advisory-ignore suppression |
| 5 | `make check-migration-allowlist` | `49e9d2e` | 0 | 2026-12-09T01:20:34Z | allowlist set-equal to MIGRATION.md 12.2 register |
| 6 | `cargo check --locked --workspace --all-targets` | `49e9d2e` | 0 | 2026-12-09T01:20:34Z | no error |
| 7 | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `49e9d2e` | 0 | 2026-12-09T01:20:35Z | no warning |
| 8 | `cargo fmt --check` | `49e9d2e` | 0 | 2026-12-09T01:20:38Z | no diff |
| 9 | `make api-surface` | `49e9d2e` | 0 | 2026-12-09T01:20:41Z | `API surface unchanged` (4331 items, nightly-2026-09-20) |
| 10 | `cargo test` | `49e9d2e` | 0 | 2026-12-09T01:22:36Z | 3241 passed, 0 failed, 43 ignored over 36 `test result` lines (`cargo test` without `--workspace`; the orchestrator's `make test` run on the wave HEAD counted 5684 passed, 0 failed) |

Gate times are the moment each command finished. Gates 6 to 9 finish within seconds of each other because their build
artifacts were already warm from the failed first pass; they were still executed in full in the rerun.

### Idempotency

| Check | First | Second | Same? |
|-------|-------|--------|-------|
| `make security` exit | 0 (01:20:31Z) | 0 (01:22:38Z) | yes |
| `make security` verdict line | `advisories ok, bans ok, licenses ok, sources ok` | same | yes |
| `./scripts/check-advisory-register.sh` exit | 0 | 0 | yes |
| guard counts | 13 rows, 13 deny.toml, 4 .cargo/audit.toml | 13 rows, 13 deny.toml, 4 .cargo/audit.toml | yes |
| `make openapi` then `git diff --exit-code -- crates/paladin-web/openapi.json` | `make openapi` exit 0 | `git diff --exit-code` exit 0 | `openapi.json` byte-identical |

`git status --short` after the full run is empty.

## SEC-20 intermediate commits

`PLAN_COMMIT=348dc91f3c84b11213cc218b5dfc0db333f3f272` (`docs(64): create phase plan`, the commit that added
`64-01-PLAN.md`). For every commit in `git rev-list --reverse $PLAN_COMMIT..49e9d2e -- Cargo.lock SECURITY-EXCEPTIONS.md
deny.toml .cargo/audit.toml`, the four files were exported with `git show <sha>:<path>` into a fresh scratch directory (with
`.cargo/audit.toml` keeping its path) and `ADVISORY_REGISTER_ROOT=<dir> ./scripts/check-advisory-register.sh` was run
(the script of the working tree, the clock unpinned, 2026-12-09 UTC).

| Commit | Subject | Exit | Counts |
|--------|---------|------|--------|
| `4419331` | feat(64-02): move paladin-web to utoipa 6 and retire the six zip exceptions | 0 | 13 rows, 13 deny.toml, 4 .cargo/audit.toml |
| `bae2cdb` | fix(64-04): clear the event-listener, rustix and scc unsound warnings by lockfile bump (D-12) | 0 | 13 rows, 13 deny.toml, 4 .cargo/audit.toml |
| `e2557ac` | build(64-04): fail make security on unsound advisories (D-13) | 0 | 13 rows, 13 deny.toml, 4 .cargo/audit.toml |
| `65d8252` | fix(64-04): bump serde_with to 3.21.0 for OSV alert 23 (GHSA-7gcf-g7xr-8hxj) | 0 | 13 rows, 13 deny.toml, 4 .cargo/audit.toml |
| `5f924b8` | chore(64-05): carry chrono-tz under a governed long-term exception (D-11) | 0 | 13 rows, 13 deny.toml, 4 .cargo/audit.toml |
| `49e9d2e` | docs(64-07): close the 2026-11-20 interim rows in the register narrative (D-18) | 0 | 13 rows, 13 deny.toml, 4 .cargo/audit.toml |

Six commits, every Exit 0: no intermediate commit left the guard red. The guard reads the four files only, so this checks
register consistency (clauses 1 to 5), not that `make security` was green at each commit.

## D-15 OSV alert checklist

The agent token gets HTTP 403 on code-scanning alerts, `osv-scanner` is not installed in this sandbox, and no network path
to `api.osv.dev` exists from it, so the executor has not read or changed any GitHub alert and has not re-run OSV-Scanner.
Alert numbers use the owner-corrected order (64-OSV-ALERTS.md): 24 is RUSTSEC-2026-0205 and 25 is RUSTSEC-2026-0221.
Assumption A1 (which of 24 and 25 is which) was settled by the owner's run on 2026-12-08; the plan's own wording that
assumed the opposite order is superseded. It is not an open item, but the owner is asked below to look at the alert page
itself, since that page is the GitHub state the executor cannot see.

All three alerts are **fixed**; none is governed, so no `SECURITY-EXCEPTIONS.md` row exists for any of them, no
dismissal-by-register comment applies, and `test ! -e osv-scanner.toml` succeeds (D-16).

The fixing commits are on `origin/claude/inspiring-rubin-pf3kvg` and on no other remote branch; `git branch -r --contains
65d8252` lists only that branch, so they are **not on `origin/main`**, the ref the alerts' latest instance reads
(`refs/heads/main` at `fe77f0c`). Until the branch is merged, the alerts will still read open and a `pending-merge` reply
is expected.

| Alert | Advisory id | Crate | Disposition | Fixing commit or register row | Evidence at FINAL_SHA | Expected GitHub action | Owner reply |
|-------|-------------|-------|-------------|-------------------------------|-----------------------|------------------------|-------------|
| 23 | GHSA-7gcf-g7xr-8hxj | `serde_with` | fixed | `65d8252` (lockfile bump 3.20.0 to 3.21.0; affected range `>= 2.3.0, < 3.21.0`) | `Cargo.lock` locks `serde_with` 3.21.0 | Closes after `65d8252` reaches `main` and a later OSV-Scanner CI run no longer reports it, or dismiss as fixed citing `65d8252`. cargo-audit and cargo-deny cannot see this GHSA (no RUSTSEC alias), so `make security` says nothing about it. | 2026-12-09, verbatim: "Alert 23: pending-merge". **Open until merge.** |
| 24 | RUSTSEC-2026-0205 | `scc` | fixed | `bae2cdb` (`scc` 2.4.0 removed from `Cargo.lock`; affected `< 3.8.4`) | `grep -c '^name = "scc"$' Cargo.lock` returns 0 | Closes after `bae2cdb` reaches `main` and a later OSV-Scanner CI run no longer reports it, or dismiss as fixed citing `bae2cdb`. | 2026-12-09, verbatim: "Alert 24, pending-merge". **Open until merge.** |
| 25 | RUSTSEC-2026-0221 | `event-listener` | fixed | `bae2cdb` (5.4.1 to 5.4.2; affected `>= 5.1.0, < 5.4.2`) | `Cargo.lock` locks `event-listener` 5.4.2 | Closes after `bae2cdb` reaches `main` and a later OSV-Scanner CI run no longer reports it, or dismiss as fixed citing `bae2cdb`. | 2026-12-09, verbatim: "Alert 25, pending-merge". **Open until merge.** |

Reply format, one line per alert: `23: closed | dismissed (<comment>) | pending-merge | wrong-mapping (<what the alert
shows>)`, and the same for 24 and 25.

### Owner confirmation

2026-12-09: the owner replied `pending-merge` for alerts 23, 24 and 25 (the three replies are quoted in the Owner reply
column above). The rows record the owner's reported state; the executor did not verify GitHub code-scanning state (the
agent token gets HTTP 403).

**Open items.** All three alerts stay **open** until branch `claude/inspiring-rubin-pf3kvg` merges to `main` and a later
OSV-Scanner CI run no longer reports them. The fixing commits are `65d8252` for alert 23 and `bae2cdb` for alerts 24 and
25. None of the three is recorded as closed or dismissed anywhere in this file. No `wrong-mapping` reply was given, so no
SEC-17 mapping gap is opened by the replies and no disposition was changed.

**Assumption A1** (which of 24 and 25 is which): unchanged. It was settled by the owner's run on 2026-12-08 (24 is
RUSTSEC-2026-0205, 25 is RUSTSEC-2026-0221). The 2026-12-09 replies neither contradict that mapping nor restate what the
alert pages show, so this record does not treat them as a fresh confirmation of it. Research assumption A2 (the alerts close
by themselves after merge) is not assumed: it is the condition the three open items wait on.

Manual credential-handling review: not engaged (no code handling an API key or an external response body changed in Phase 64).
