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
