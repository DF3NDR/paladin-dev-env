# Technology Stack

**Project:** Paladin, milestone v0.12.0 "Hardening, Provider Completion and Local Embeddings"
**Researched:** 2026-12-02
**Scope:** Only what v0.12.0 adds or changes. Existing validated stack (tokio, serde, reqwest 0.12, the LLM port, Garrison, Arsenal, Battalion, Treasurer, durable runtime) is not re-researched.
**Overall confidence:** HIGH for the dependency migrations (registry metadata, upstream source at the release tag, the RustSec advisory DB cloned 2026-12-02, and a compile trial of all four migrations in a scratch copy of `main`). MEDIUM for the OpenAI Responses wire details (official docs hosts were unreachable; see Sources). MEDIUM-LOW for the `croner` 5 + `jiff` option (not compile-tested).

Confidence tags: **[HIGH]** primary source read or empirically reproduced; **[MEDIUM]** secondary or search-snippet source, or inference from verified facts; **[LOW]** unverified.

---

## Headline Findings (read these first)

1. **`sqlx` 0.9.1 declares `rust-version = "1.94.0"`. The workspace MSRV is 1.88, so the security upgrade forces an MSRV raise to 1.94.** [HIGH: `Cargo.toml` of tag v0.9.1 line 44; crates.io metadata for sqlx, sqlx-core, sqlx-sqlite, sqlx-macros all say 1.94.0.] The only sqlx line that lifts `libsqlite3-sys` is 0.9.x (sqlx-sqlite 0.8.6 caps it at `^0.30.1`). The alternative is keeping RUSTSEC-2026-0459 as a governed exception for a further milestone. This needs an owner decision and an ADR; recommendation below is to raise MSRV to 1.94. The pinned toolchain (1.97.1) already exceeds it, so only the `msrv` CI job, docs and downstream consumers are affected.
2. **`rmcp` 3.12.0 is the target, not just >= 3.9.0, and it needs three real code edits.** `ClientInfo` is now a `#[deprecated]` alias (fails `clippy -D warnings`); `RunningService::peer_info()` now yields `Arc<ServerPeerInfo>` (breaks the public `MCPClient::server_capabilities()` signature and makes `server_info` an `Option`); and the test fixture server's `call_tool` now returns `CallToolResponse`. Everything else Paladin uses compiled unchanged. [HIGH: compile trial.]
3. **The `utoipa` migration is three crates, not two.** `utoipa-axum` 0.2.0 depends on `utoipa ^5`; it must go to 0.3.0 alongside `utoipa` 6.0.0 and `utoipa-swagger-ui` 10.0.2. paladin-web compiled with zero source edits, but the committed `crates/paladin-web/openapi.json` drift guard fails until regenerated (utoipa 6 moves `{"type":"null"}` to the end of `oneOf` lists; 72-line semantically neutral diff). [HIGH: compile + test trial.]
4. **Bumping `sqlx` alone does not fix RUSTSEC-2026-0459.** sqlx-sqlite 0.9.1 accepts `libsqlite3-sys >=0.30.1, <0.41.0`, so the lockfile stayed on the vulnerable 0.30.1 until `cargo update -p libsqlite3-sys` was run (-> 0.40.0). Add a direct floor dependency so it cannot regress. As a bonus, sqlx 0.9 makes `rsa` optional, so `rsa 0.9.10` leaves the lockfile and the RUSTSEC-2023-0071 exception can be deleted. [HIGH: trial lockfile.]
5. **`ort` 2.0 is still a release candidate (latest 2.0.0-rc.15, 2026-10-19); there is no stable release and upstream states it only patches security issues after 2.0.0 stable.** Keep the PR #68 exact pins (`fastembed =7.1.0`, `ort =2.0.0-rc.13`, `load-dynamic`). No RustSec advisories exist for fastembed, ort, ort-sys, tokenizers, onig, onig_sys, safetensors, esaxx-rs or spm_precompiled. `load-dynamic` keeps the entire network stack out of the tree (verified by `cargo tree` diff). [HIGH]

---

## Recommended Stack

### A. Dependency Migrations (security hardening)

| Technology | From | To | MSRV of target | Licence | Priority / Why |
|------------|------|----|----------------|---------|----------------|
| `rmcp` | `=2.1.0` | `"3.12"` (caret; floor >= 3.9.0) | 1.88 | Apache-2.0 | **First.** RUSTSEC-2026-0462 (unbounded response buffering) is a live exposure in the Streamable HTTP client Paladin uses; fixed in >= 3.9.0. Target 3.12.0 (2026-11-26) so the next monthly SDK advisory does not re-open the pin. |
| `sqlx` | `0.8` | `"0.9"` (0.9.1) | **1.94** | MIT OR Apache-2.0 | Only line that lets `libsqlite3-sys` rise to >= 0.39.0 (RUSTSEC-2026-0459). Forces MSRV 1.94. |
| `libsqlite3-sys` | 0.30.1 (transitive) | direct floor `">=0.39.0, <0.41"`; resolves to 0.40.0 | 1.88 | MIT | sqlx 0.9.1 does not enforce the floor itself (see Headline 4). |
| `utoipa` | `5` (5.5.0) | `"6"` (6.0.0; utoipa-gen 6.0.1) | 1.88 | MIT OR Apache-2.0 | Prerequisite for swagger-ui 10. |
| `utoipa-axum` | `0.2` (0.2.0) | `"0.3"` (0.3.0) | 1.88 | MIT OR Apache-2.0 | **Missing from the todo.** 0.2.0 requires `utoipa ^5`. 0.3.0 swaps unmaintained `paste` for `pastey`. |
| `utoipa-swagger-ui` | `9` (9.0.2) | `"10"` (10.0.2; vendored 0.2.0) | 1.88 | MIT OR Apache-2.0 | Pulls `zip ^9.0` as build-dep: retires seven zip advisories. 10.0.2 specifically is the "Update build dependency zip to v9.0" release. |
| `zip` (transitive build-dep) | 3.0.0 | resolves >= 9.0.5 (9.4.1 in trial; 9.9.0 exists, MSRV 1.89) | 1.88 for <= 9.7.x | MIT | Clears RUSTSEC-2026-0367/-0368/-0369/-0429/-0545/-0548 (0548 needs >= 9.0.5). |
| `chrono` | 0.4.44 | stay on 0.4.x (bump to 0.4.45); **governed exception** for RUSTSEC-2026-0543 | 1.62 | MIT OR Apache-2.0 | Informational "unmaintained", no patched version exists. See disposition below. |
| `chrono-tz` | 0.10.4 | **remove**; time zones via `jiff` in `cron.rs` only (preferred) or governed exception | n/a | n/a | Maintainer confirmed 2026-08-02 it no longer tracks tz database updates: stale DST rules for scheduled runs is a correctness risk, not just hygiene. |
| `croner` | 2.2 | 5.0.1 with `jiff` feature (only if the chrono-tz removal is taken) | 1.85 | MIT | 5.0.0 is from 2026-11-21: very new, 3 majors. Needs a `cron.rs` review. |
| `jiff` | 1.1.0 (already in lockfile via rmcp 3.12) | direct dep of `paladin-storage` only | 1.85 | Unlicense OR MIT | 1.0 stable since 2026-11-15; named replacement in both chrono advisories. |

### B. New Capability Dependencies

| Capability | New dependencies | Version | Why |
|------------|------------------|---------|-----|
| OpenAI Responses API (PROV-05) | **None** | n/a | Hand-roll `/v1/responses` on the existing `reqwest 0.12` + `serde` + `crate::sse` machinery, the same way all nine adapters work. See "Alternatives" for why `async-openai` is rejected. |
| z.ai full provider | **None** | n/a | `paladin_llm::zai` already exists as a thin shell over the OpenAI-compatible `CompatEngine`; the work is config (`LlmConfig.zai`), registry seeding, tests and docs. |
| Local offline embeddings (PR #68) | `fastembed`, `ort`, `sha2` (all optional, `local-embeddings` feature of `paladin-llm`, forwarded by the facade feature of the same name) | `fastembed =7.1.0`, `ort =2.0.0-rc.13`, `sha2 0.10` | See section D. |

### C. Supporting / Hygiene Bumps (lockfile only, no manifest change except serial_test floor)

| Crate | Now | Target | Clears | How |
|-------|-----|--------|--------|-----|
| `rustix` | 1.1.4 | 1.1.6 | RUSTSEC-2026-0486 (unsound, xattr) | `cargo update -p rustix` (patched >= 1.1.6; also present in the PR #68 tree) |
| `event-listener` | 5.4.1 | 5.4.2 | RUSTSEC-2026-0221 (unsound) | `cargo update -p event-listener`. Still 5.4.1 after the sqlx bump in the trial, so it is not fixed for free. |
| `scc` | 2.4.0 (via `serial_test` 3.4.0) | gone | RUSTSEC-2026-0205 (patched only in scc >= 3.8.4) | `cargo update -p serial_test` -> 3.5.0, which drops its `scc` dependency entirely (dev-dependency; manifest `"3.2.0"` already admits it). |

---

## Migration Detail 1: rmcp 2.1.0 -> 3.12.0 [HIGH]

**Where it is used:** root crate only (`Cargo.toml` `[dependencies]` and `[dev-dependencies]`); `src/infrastructure/adapters/arsenal/{mcp_protocol,mcp_stdio_adapter,mcp_streamable_http_adapter}.rs`, `src/application/services/arsenal/arsenal_execution_service.rs`, plus tests and examples. `audit-mcp` no longer exists in `crates/`.

**Manifest:** change both `=2.1.0` entries to `"3.12"`. All feature names Paladin enables still exist in 3.12.0 (`client`, `transport-child-process`, `transport-streamable-http-client`, `transport-streamable-http-client-reqwest`, `reqwest`; dev: `server`, `transport-streamable-http-server`). The `reqwest_mcp` alias stays valid: rmcp 3.12.0 still depends on `reqwest ^0.13.2` (2.1.0 was the same). `opentelemetry-otlp`'s reuse of that alias is unaffected.

**Breaking changes between 2.1.0 and 3.12.0 that touch Paladin (confirmed by compile):**

| Change | Paladin site | Required edit |
|--------|--------------|---------------|
| `ClientInfo` is `#[deprecated(note = "use ClientConfig instead")]` (3.4.0; same underlying type `InitializeRequestParams`) | `mcp_protocol.rs` lines 33, 64, 93, 210 | Rename to `ClientConfig`. Without it `cargo clippy -- -D warnings` fails. `ClientConfig::default().serve(transport)` keeps `ClientLifecycleMode::Initialize`, the same legacy `initialize` handshake. |
| `RoleClient::PeerInfo` is now `ServerPeerInfo`; `peer_info()` returns `Option<Arc<ServerPeerInfo>>`; its `server_info` is `Option<Implementation>` | `MCPClient::server_capabilities()` (public) at `mcp_protocol.rs:225` | Change return type to `Option<Arc<rmcp::model::ServerPeerInfo>>`. This is a **public API change of `paladin-ai`**: needs `make api-surface-update`, a CHANGELOG entry and a MIGRATION row. |
| `server_info` is optional | `examples/arsenal_streamable_http_tools.rs:87`, `tests/unit/mcp_protocol_test.rs:40-41`, `tests/integration/mcp_stdio_test.rs:45`, `tests/integration/mcp_streamable_http_test.rs:353` | `.server_info.as_ref().map(...)` / `.as_ref().unwrap().name` style edits. |
| `ServerHandler::call_tool` returns `Result<CallToolResponse, _>` (`CallToolResponse: From<CallToolResult>`) | fixture server in `tests/integration/mcp_streamable_http_test.rs:85` | `Ok(CallToolResult::success(..).into())`. |
| `ServerInfo` deprecated for `ServerConfig` | `tests/integration/mcp_streamable_http_test.rs:29,60,61` | Rename (otherwise a warning). |
| `StreamableHttpServerConfig::stateful_mode` renamed `legacy_session_mode` (3.0.0-beta.1) | not used (the fixture uses only `with_sse_keep_alive`, `with_cancellation_token`) | None. `legacy_session_mode` defaults to `true`, i.e. the old behaviour. |

Compiled unchanged: `TokioChildProcess`, `ConfigureCommandExt`, `StreamableHttpClientTransport::<reqwest_mcp::Client>::from_config`, `StreamableHttpClientTransportConfig::auth_header` / `custom_headers`, `list_all_tools`, `call_tool`, `CallToolRequestParams::new().with_arguments()`, `ClientInitializeError`, `ServiceError` (still `#[non_exhaustive]`; Paladin's `other =>` arm covers the new variants), `ContentBlock::as_text`. Trial caveat: `cargo check --all-targets` stopped on the test/example errors above, so there may be a few more test-only edits than listed; library code is fully enumerated.

**Behaviour changes to cover in tests / the credential review:**
- 3.9.0: Streamable HTTP JSON bodies capped at 16 MiB and error bodies at 64 KiB; oversize yields `StreamableHttpError::ResponseBodyTooLarge`. Paladin's `map_service_error` will classify it as a generic `ProtocolError`; consider an explicit, redacted mapping. [HIGH: advisory text]
- 3.6.0: the default Streamable HTTP client now follows **same-origin** 307/308 redirects; 3.9.0 logs them. Paladin's `security.instructions.md` requires HTTP clients carrying a credential header not to follow redirects. Same-origin follow keeps the bearer on the same host, but this is a deliberate deviation from the house rule and needs a conscious manual review entry. [MEDIUM: from the rmcp changelog; not confirmed in source]
- 3.11.0: "reject unadvertised capability methods by default". A server that does not advertise `tools` will now fail `tools/list`/`tools/call`. Verify against the stdio and HTTP fixtures. [MEDIUM: changelog line only]
- `Implementation::from_build_env()` is now the default client identity; set Paladin's own name/version if the current wire value matters.

**New transitive packages:** `jiff 1.1.0` (always, replaces rmcp's chrono dependency under `default-features = false`), `process-wrap 10.0.2` (from 9.1.0), `sha2 0.11`, `digest 0.11`, `hmac 0.13`. All permissive licences already on the `deny.toml` allow-list.

**Advisories:** RUSTSEC-2026-0457 (fixed 3.7.0), -0461 (server-side only, fixed 3.6.0, affects 3.0.0-3.5.x), -0462 (fixed 3.9.0). None open against 3.12.0 as of the DB snapshot 2026-12-02. The `auth` feature is not enabled, so 0457 was never reachable; the exception still has to be deleted.

---

## Migration Detail 2: sqlx 0.8.6 -> 0.9.1 [HIGH]

**Used in:** `paladin-storage` (sqlite, mysql, postgres adapters; 286 `query`/`query_as`/`query_scalar` call sites, `QueryBuilder`, `sqlx::migrate!`), `paladin-memory` (sqlite Garrison, one `raw_sql`), root crate.

**Manifest change** (workspace `Cargo.toml` line 44):

```toml
sqlx = { version = "0.9", default-features = false, features = ["runtime-tokio", "tls-rustls-ring-webpki", "sqlite", "chrono", "uuid", "json", "migrate", "macros"] }
```

- `runtime-tokio-rustls` was deleted in 0.9 (#3821, combined runtime+TLS features). `runtime-tokio` + `tls-rustls-ring-webpki` is exactly what the old alias expanded to (`runtime-tokio` + `tls-rustls-ring`, which 0.9 aliases to `-webpki`). Do **not** choose `tls-rustls-aws-lc-rs`: it adds a C build. [HIGH: Cargo.toml of v0.8.6 vs v0.9.1]
- `sqlite` is now `sqlite-bundled` + `sqlite-deserialize` + `sqlite-load-extension` + `sqlite-unlock-notify`. It compiled in the trial. Optional narrowing: use `sqlite-bundled` to avoid compiling the (unsafe, unused) extension-loading API. LOW priority.
- Add the floor: in `paladin-storage` and `paladin-memory`, under their sqlite features, `libsqlite3-sys = { version = ">=0.39.0, <0.41" }` (optional, enabled with the sqlite feature) with a comment pointing at RUSTSEC-2026-0459. [MEDIUM: mechanism is standard Cargo; not compile-tested. A CI `cargo tree -i libsqlite3-sys` assertion is a fallback.]
- Update the stale comment in `crates/paladin-storage/Cargo.toml` ("already-pinned `sqlx 0.8`").

**Breaking changes that hit Paladin (compile-verified):**

| Change | Sites | Edit |
|--------|-------|------|
| `QueryBuilder<'args, DB>` lost its lifetime (#3957/#3958/#3960) | `crates/paladin-storage/src/run/postgres.rs:369`, `treasury/sqlite.rs:170`, `treasury/postgres.rs:105` | `QueryBuilder<'_, X>` -> `QueryBuilder<X>` (3 edits) |
| `QueryBuilder::sql()` returns `&SqlStr` (no `Display`) | tests at `run/postgres.rs:1332`, `1354` | `.sql().as_str().to_string()` |
| `query*()` take `impl SqlSafeStr` (#3723): dynamic `String` needs `AssertSqlSafe` | none found: every call site passes a literal or `const`/`&'static str` (the one loop variable at `run/postgres.rs:1503` is `&'static str`) | none today; add a clippy/grep gate against `AssertSqlSafe` appearing without a review note |

Compiled unchanged: `sqlx::migrate!` / `Migrator`, `SqliteConnectOptions::from_str`, `SqlitePoolOptions`, `SqliteJournalMode`, `PgPool*`, `MySqlPool*`, `Row`, `raw_sql`, `Error::Database`.

**Not compile-detectable, test at plan time:**
- #4367 (0.9.1): migration files whose names do not match the expected `<version>_<name>.sql` pattern now error. Check `crates/paladin-storage/migrations/*` and `crates/paladin-memory` for stray `.sql` files, and run an upgrade test from a database created by 0.8.6 (`_sqlx_migrations` checksum compatibility after the `Migrate` trait rework, #3383). [MEDIUM]
- #3486: `tracing` log spelling changed: anything parsing sqlx logs must update.
- #4142: MySQL RSA password encryption (needed for `caching_sha2_password` over a non-TLS link) now needs the `mysql-rsa` feature. **Recommendation: do not enable it**; with it off, `rsa 0.9.10` and its tree (`num-bigint-dig`, `pkcs1`, `pkcs8`, `spki`, `signature`, ...) leave the lockfile, which retires RUSTSEC-2023-0071. Confirm the MySQL deployment story uses TLS (the `tls-rustls-ring-webpki` feature covers it).
- 0.9.1: `MySqlConnectOptions` `hostaddr` handling for Postgres (`PGHOSTADDR`) no longer aliases `host`.

**MSRV:** crates.io and the repo both declare 1.94.0. Pre-release `0.9.0-alpha.1` had been 1.86, so do not reason from the alpha.

**Advisories:** RUSTSEC-2026-0459 patched in `libsqlite3-sys >= 0.39.0` (0.39.0 bundles SQLite 3.54.0). No sqlx-family advisory is open against 0.9.1. `sqlx-sqlite` 0.9.1 states "may raise the maximum in any compatible release" so the `<0.41` ceiling will move; the floor in Paladin's manifest is the durable control.

---

## Migration Detail 3: utoipa 5 -> 6, utoipa-axum 0.2 -> 0.3, utoipa-swagger-ui 9 -> 10 [HIGH]

**Used in:** `paladin-web` only (89 `ToSchema`/`path`/`OpenApi` derive and attribute uses, `OpenApiRouter` + `routes!` in five controllers, `SwaggerUi` once, `utoipa::openapi::security::*` once).

```toml
# crates/paladin-web/Cargo.toml
utoipa = { version = "6", features = ["axum_extras", "chrono", "uuid"] }
utoipa-axum = "0.3"
utoipa-swagger-ui = { version = "10", features = ["axum", "vendored"] }
```

`axum_extras`, `chrono`, `uuid` features still exist in utoipa 6 (feature map verified on crates.io). `vendored` still exists in swagger-ui 10.

**Documented breaking changes (6.0.0):** `yaml` feature now uses `yaml_serde` instead of `serde_norway`; "expression ignore" support removed from `ToSchema`/`IntoParams`; OpenAPI 3.2 support added; MSRV 1.88 (all three crates). Paladin uses neither the `yaml` feature nor expression ignores: **zero Rust source edits** (paladin-web library and its test targets compiled and 11 of 12 `openapi` tests passed on first try).

**The one visible change:** the generated spec reorders `{"type":"null"}` to the end of each nullable `oneOf` (about a dozen hunks, 72 diff lines). `openapi::tests::openapi_matches_committed_baseline` fails until the baseline is regenerated (`UPDATE_OPENAPI=1 cargo test -p paladin-web openapi_matches_committed_baseline` or `make openapi`). The v0.9.0 compatibility fixture test still passed. Treat the regenerated `crates/paladin-web/openapi.json` as a reviewed, CHANGELOG-noted artefact: it is a published contract even though the change is semantically neutral.

**Advisory effect (trial lockfile):** `zip` 3.0.0 -> 9.4.1; `paste 1.0.15` removed (utoipa-axum 0.3 uses `pastey`). This retires the four standing zip exceptions plus RUSTSEC-2026-0545 and -0548. **Sequencing trap:** `tokenizers 0.23.2` (via `fastembed`, PR #68) depends on `paste ^1.0.14`, and `deny.toml` runs with `all-features = true`. After PR #68 lands the `RUSTSEC-2024-0436` (paste, unmaintained) row in `deny.toml` is needed again, with its provenance comment changed from "utoipa" to "tokenizers (local-embeddings)". Do not delete it in the utoipa step, or land it knowing it will return.

---

## Disposition: chrono / chrono-tz [HIGH on facts, MEDIUM on recommendation]

**Facts.**
- RUSTSEC-2026-0543 (chrono) and -0555 (chrono-tz) are `informational = "unmaintained"`, `patched = []`, all versions affected. They fail `cargo deny` only, not `cargo audit`.
- Upstream issue chronotope/chrono#1768 (closed 2026-12-02): the maintainer's final position (2026-12-01) is that the API design is too large to continue and "jiff is the state of the art". On 2026-08-02 he confirmed **chrono-tz will not track tz database changes**.
- chrono footprint in Paladin: 284 source files, 696 references, about 498 `DateTime<...>` occurrences, in public types of `paladin-core`, `paladin-ports`, `paladin-llm`, `paladin-storage`, `paladin-web` and the facade.
- `chrono-tz` footprint: a single call site, `crates/paladin-storage/src/cron.rs` (236 lines, `chrono_tz::Tz::from_str`). The public function `RunCron::next_after(DateTime<Utc>)` is the only chrono-typed edge.
- Integration reality: sqlx 0.9.1 has `chrono` and `time` features but **no `jiff` feature**; utoipa 6 has `chrono`, `time` and `jiff_0_2`; rmcp 3.12 already moved to jiff.

**Recommendation.**
1. **chrono: governed exception** (owner, review date, compensating control mirrored in `deny.toml` and `SECURITY-EXCEPTIONS.md`), bump the lock to 0.4.45. A workspace-wide replacement is a public-API break across ten crates plus an sqlx conversion layer; that is a milestone of its own, not a hardening step. Name the review trigger explicitly: a new RustSec *vulnerability* advisory against chrono, or sqlx gaining a `jiff` feature.
2. **chrono-tz: replace, in `cron.rs` only**, by `croner 5.0.1` with its `jiff` feature, converting at the boundary so `next_after(DateTime<Utc>) -> DateTime<Utc>` is unchanged. This removes RUSTSEC-2026-0555 and the stale-tzdata risk with a contained, test-covered change. `jiff` is already in the lock. [MEDIUM: croner 5 lists `jiff ^1.0.1` as an optional dependency and rustc 1.85; the call shapes and the `TimeSearchLimitExceeded` error mapping were not compile-tested.]
3. **Fallback** if the croner 2 -> 5 jump proves noisy: governed exceptions for both crates, with the chrono-tz row carrying an explicit note that tz rules are frozen at the last release and an owner-set review date no later than the next IANA DST-rule change that affects a supported zone.
4. Rejected: `time` (no tz database; weaker API; still a full public-API break).

---

## Capability Detail: OpenAI Responses API (PROV-05) [MEDIUM]

No new crate. Concrete stack facts for the plan:

- **Where:** `crates/paladin-llm/src/openai/adapter.rs` (4443 lines, Chat Completions only, `reqwest 0.12`, own `crate::sse`, redaction, `CadenceLlmAdapter` decorator). Add a Responses wire selected per model (registry flag or seeded-profile field) behind the unchanged `LlmPort`.
- **Wire (OpenAI docs, via search snippets):** `POST {base}/responses`; request uses `input` (string or item array) and `instructions` instead of `messages`; response is an `output` array of typed items (message, reasoning, function_call) instead of `choices`; `reasoning: { effort, summary }`; `max_output_tokens`; `previous_response_id` / Conversations for state; `n` removed. Streaming uses typed semantic events (`response.created`, `response.output_text.delta`, `response.completed`, `error`). [MEDIUM: hosts unreachable; confirm event names and the tool-schema shape (flat `{type, name, parameters}` vs Chat's nested `function`) against the live probe, which the todo already schedules.]
- **Pro-tier facts:** `gpt-5.5-pro` is Responses-only; supported reasoning effort values medium, **high (default)**, xhigh (no none/low/minimal); OpenAI states some requests take several minutes and recommends background mode. [MEDIUM: official model page via search summary]
- **Integration consequences:**
  - The adapter builds its `reqwest::Client` with a whole-request `.timeout(timeout_seconds)` (default 300 s, `openai/adapter.rs:638`), which also bounds a streaming body. Pro-tier calls can exceed it: give Responses-wire models a larger per-model timeout, or use streaming plus a long idle-based bound, or `background: true` with `GET /v1/responses/{id}` polling. Decide in the plan; polling needs the Cadence/retry layers to treat a `queued`/`in_progress` poll as non-failure. [HIGH on the 300 s fact; MEDIUM on duration need]
  - The ReasoningWire / effort-profile machinery (`reasoning.rs`) gains a Responses variant (`reasoning.effort` nested object) alongside `TopLevelEffort` and `ThinkingObject`. The seeded profile for pro models must admit only medium/high/xhigh, measured by the probe (ADR-0061 rule).
  - The existing `sse.rs` data-line decoder should suffice only if it tolerates `event:` lines; verify.
  - `usage` field names differ (`input_tokens`/`output_tokens`, reasoning tokens in `output_tokens_details`), feeding the Treasurer/usage reconciliation.

## Capability Detail: z.ai provider [HIGH on "no deps", MEDIUM on vendor facts]

No stack change. The adapter's own cited facts (docs.z.ai, accessed 2026-11-17): base `https://api.z.ai/api/paas/v4`, OpenAI chat body, `thinking: {"type": "enabled"|"disabled"}`, `reasoning_effort` (GLM-5.3: low/high/max), GLM-5.3 accepts thinking enabled only. A 2026-12 search additionally reports GLM-5.3 (1M context) as the newest GLM; probe before seeding. Remaining work is config, registry, matrix tests, docs and a live probe; the stop-sequence cap question (`maxItems: 4` vs prose "one") is only answerable with the live probe.

---

## D. Local Embeddings (PR #68): fastembed / ort [HIGH]

**What the PR adds** (branch `feature/local-embeddings`, commits `3f4962d`, `c83560b`, `976364a`, cut from v0.11.0 `70657919`): `crates/paladin-llm/src/local/embedding.rs` (970 lines, `LocalEmbeddingAdapter: EmbeddingPort`), feature `local-embeddings = ["dep:fastembed", "dep:ort", "dep:sha2"]`, a hermetic dependency-tree test and an ignored real-weights test, docs. Only `fastembed::TextEmbedding::try_new_from_user_defined`, `UserDefinedEmbeddingModel`, `TokenizerFiles`, `InitOptionsUserDefined`, `Pooling::Cls` and `ort::init_from(path)` are used.

```toml
# crates/paladin-llm/Cargo.toml (as in the PR; keep)
fastembed = { version = "=7.1.0", optional = true, default-features = false, features = ["ort-load-dynamic"] }
ort       = { version = "=2.0.0-rc.13", optional = true, default-features = false, features = ["load-dynamic"] }
sha2      = { version = "0.10", optional = true }
```

**Is `ort` 2.0 still a release candidate? Yes.** Versions: rc.0 (2024-02-06) ... rc.13 (2026-07-28, MSRV 1.88), rc.14 (2026-10-12, MSRV 1.92), rc.15 (2026-10-19, MSRV 1.92). crates.io reports no stable version (`max_stable_version` is null). Upstream `SECURITY.md`: "1.x branches of `ort` are not maintained and will not receive security patches. After version 2.0.0 is stable, all minor versions (2.x) will receive security patches." So there is no patched-release channel until 2.0.0 ships. The `main` branch docs already show a different initialisation shape (`ort::init_from(path)?.build()?` returning an environment passed to `Session::builder(&env)`), i.e. the API is still moving; do not float the pin.

**fastembed:** latest 7.8.0 (2026-11-22). Mapping of ort pins: 7.1.0 and 7.1.1 -> `ort =rc.13`; 7.1.2 through 7.8.0 -> `ort =rc.15`. 7.4.0+ makes `ort`/`ndarray` optional (a candle backend was added), a bigger internal reshuffle. crates.io lists `rust-version = 1.88` for every 7.x, which is wrong in practice because rc.15 needs 1.92: trust the dependency, not that field.

**Pin recommendation: keep `=7.1.0` / `=2.0.0-rc.13`.** The PR comment justifying the pin ("builds at MSRV 1.88; rc.15 needs 1.92") stops being the reason once MSRV rises to 1.94 for sqlx. Keep the pin for a different reason: the adapter, the sha256-pinned ONNX Runtime library (1.31.0) and the real-weights test were written and exercised against rc.13. Rewrite the comment, and set a revisit trigger at "ort 2.0.0 stable". Moving to 7.8.0/rc.15 is permitted by the new MSRV but is unvalidated work (initialisation API, telemetry call) and has no security upside.

**What `load-dynamic` implies:**
- `ort-sys` gets `disable-linking`; the `libonnxruntime` shared library is `dlopen`ed at run time through `libloading 0.9` (ISC). Nothing is downloaded at build or run time; `ort`'s `download-binaries`, `ureq`, `hf-hub`, `native-tls`/`rustls` are all absent. Verified by diffing `cargo tree` with and without the feature: about 65 new packages, none of them an HTTP/TLS client (`httpdate` is pre-existing). [HIGH]
- The operator must place the library; the PR sha256- and size-verifies it (29,352,200 bytes for `libonnxruntime.so.1.31.0`) and calls `ort::init_from(<verified path>)`, never consulting `ORT_DYLIB_PATH`. One library per process, first verified path wins.
- **The runtime-library spec is a single hard-coded Linux file.** `grep` for `target_arch`/`target_os` in `embedding.rs` finds nothing. The release ships multi-arch (amd64 + arm64) images: arm64, macOS and Windows need their own `RuntimeLibrarySpec` entries (file name, size, sha256) or the feature must be documented as linux-x86_64-only. Flag for the roadmap. [HIGH on the code fact]
- The PR documents that official ONNX Runtime builds carry a telemetry uploader and that only `ORT_DISABLE_TELEMETRY=1` set before load stops it, so the adapter refuses to construct unless the host set it. [MEDIUM: PR author's claim; not independently verified, and the rationale for refusing rather than disabling is a sound conservative choice either way]
- Build requirements: `onig_sys 69.9.3` (via `tokenizers`' `onig` feature) compiles C with `cc`; builder images need a C compiler. The feature is off by default, so default CI images and shipped binaries are unaffected.

**Advisories / licences (RustSec DB clone dated 2026-12-02):** no entry for `fastembed`, `ort`, `ort-sys`, `tokenizers`, `onig`, `onig_sys`, `safetensors`, `esaxx-rs`, `spm_precompiled`, `nom`, `ndarray`, `rayon`, `libloading`. Adjacent findings: `paste 1.0.15` (RUSTSEC-2024-0436, unmaintained, already in the deny ignore list) arrives via `tokenizers`; `rustix 1.1.4` (RUSTSEC-2026-0486, unsound) arrives in the PR tree: bump to 1.1.6; `rand 0.9.4` and `base64 0.13.1` are past their patched versions. All new packages' licences (MIT, Apache-2.0, MIT/Apache-2.0, Zlib, ISC, `Apache-2.0 OR BSL-1.0`) are inside the existing `deny.toml` allow-list, so **no new licence exception is needed** (crates.io metadata for each package; `cargo-deny` itself was not run, it is not installed here). The BAAI/bge-small-en-v1.5 weights and ONNX Runtime are MIT per the PR; the model is fetched out of band by the operator.

**Rebase mechanics (stack-relevant):**
- Do **not** merge the PR's `Cargo.lock` (+327 lines): regenerate it after the dependency-upgrade phase so the lock is produced once on the final graph.
- Manifest conflicts to expect in `crates/paladin-llm/Cargo.toml`: the PR carries `version = "0.11.0"` path-dependencies and a feature list without `zai`; `main` is at 0.11.1 and has `zai`. `live_vendor_smoke` `required-features` and the `[package.metadata.cargo-semver-checks.lints]` block also differ.
- The PR adds `local-embeddings` to the facade `full` feature. Precedent (`otel`, `storage-postgres`, `redis-cache`, X-11.4) keeps heavy optional stacks out of `full`; `full` would pull a C build (`onig_sys`) and ~65 packages. Recommend excluding it from `full`. [MEDIUM: policy judgement]
- Additive public surface: a new feature and module; run `make api-surface` (never run on the PR) and add a CHANGELOG entry. `make security` will pass the new graph only with the paste row retained (above).

---

## MSRV Analysis (workspace MSRV 1.88)

| Crate / version | Declared MSRV | Effect |
|-----------------|---------------|--------|
| sqlx 0.9.1 (all sqlx-* crates) | **1.94.0** | Sets the new floor. |
| rmcp 3.12.0 | 1.88 | OK at 1.88. |
| utoipa 6.0.0, utoipa-axum 0.3.0, utoipa-swagger-ui 10.0.2, utoipa-swagger-ui-vendored 0.2.0 | 1.88 | OK at 1.88. |
| libsqlite3-sys 0.39.x / 0.40.0 | 1.88.0 | OK at 1.88. |
| zip 9.7.3 and below / 9.8.0+ | 1.88 / 1.89 | Resolver "3" is MSRV-aware, so at 1.88 it would stop at 9.7.x; at 1.94 it may take 9.9.0. |
| jiff 1.1.0 / croner 5.0.1 | 1.85 | OK. |
| ort rc.13 / rc.15; fastembed 7.1.0 / 7.8.0 | 1.88 / 1.92; metadata 1.88 | rc.15 is only usable at >= 1.92. |
| time 0.3.55 | 1.88 | Unchanged. |

**Recommendation: raise `workspace.package.rust-version` to 1.94, via an ADR**, because the alternative (keep 1.88) means keeping RUSTSEC-2026-0459 open and permanently excluding the whole sqlx 0.9 line. Consequences to schedule in the same phase:
- `Cargo.toml` lines 13-18 (the "measured, not declared" comment, which currently attributes the floor to `time` and rmcp 2.1.0's `process-wrap`), `.github/workflows/ci.yml` `msrv` job (`RUSTUP_TOOLCHAIN: "1.88"`, `dtolnay/rust-toolchain@1.88`, `key: msrv-1.88`, and the explanatory comment block).
- About 25 documents mention 1.88 (README.md, docs/src/getting-started/installation.md, docs/src/contributing/development-setup.md, MIGRATION.md section 9.3, `.planning/PROJECT.md`, crate CHANGELOGs, `tests/scripts/extract-public-api_test.sh`). Grep after the change and consider adding the MSRV to the existing `check-version-strings` gate.
- Downstream impact: any crates.io consumer building on Rust < 1.94 breaks at 0.12.0. Record it in CHANGELOG and MIGRATION; it fits the release that is already a deliberate semver break (`LlmConfig.zai`).
- The local pinned toolchain (`rust-toolchain.toml`, 1.97.1) needs no change.

---

## Advisory Clearance Map

| Advisory | Crate | Cleared by | Verified how |
|----------|-------|-----------|--------------|
| RUSTSEC-2026-0462, -0457 | rmcp 2.1.0 | rmcp 3.12 | advisory-db text; trial lock |
| RUSTSEC-2026-0459 | libsqlite3-sys 0.30.1 | sqlx 0.9.1 **plus** `cargo update -p libsqlite3-sys` / floor | trial lock showed 0.30.1 until explicit update, then 0.40.0 |
| RUSTSEC-2023-0071 | rsa 0.9.10 | sqlx 0.9 (rsa optional, `mysql-rsa` off) | `rsa` absent from trial lock |
| RUSTSEC-2026-0367/-0368/-0369/-0429/-0545/-0548 | zip 3.0.0 | utoipa-swagger-ui 10.0.2 (zip 9.4.1 in trial) | trial lock |
| RUSTSEC-2024-0436 | paste | utoipa-axum 0.3 drops it, **tokenizers re-adds it with PR #68** | trial lock + `cargo tree` of PR |
| RUSTSEC-2026-0555 | chrono-tz | remove via croner 5 + jiff in `cron.rs` (or exception) | design only (MEDIUM) |
| RUSTSEC-2026-0543 | chrono | **governed exception stays** (no patch exists) | advisory-db |
| RUSTSEC-2026-0486, -0221, -0205 (warn) | rustix, event-listener, scc | lockfile bumps listed in section C | versions on crates.io; trial lock showed none of the three move on their own |

Order of operations for the roadmap: (1) rmcp (live exposure, independent of MSRV); (2) MSRV ADR + sqlx + `libsqlite3-sys` floor; (3) utoipa trio + regenerated `openapi.json`; (4) cron/chrono-tz and the chrono exception; (5) lockfile hygiene bumps; (6) rebase PR #68 last and regenerate its lock once; each step deletes only the exception rows it actually obsoletes, and `scripts/check-advisory-register.sh` runs after each.

---

## Alternatives Considered

| Category | Recommended | Alternative | Why Not |
|----------|-------------|-------------|---------|
| sqlite advisory | sqlx 0.9 + MSRV 1.94 | stay on sqlx 0.8.6 with a governed exception | Leaves a CVE-class bundled-C advisory open and blocks the whole 0.9 line; acceptable only if the owner refuses the MSRV raise. |
| sqlite advisory | sqlx 0.9 | sqlx 0.8 `sqlite-unbundled` against a system SQLite >= 3.54 | Shifts the fix to the OS image; distroless images do not ship a new libsqlite3. |
| sqlx TLS | `tls-rustls-ring-webpki` | `tls-rustls-aws-lc-rs` | Adds a C build; no behaviour gain; the old alias meant ring. |
| rmcp pin | caret `"3.12"` | keep exact `=` pin | rmcp had four advisories in two months; an exact pin makes every one a manual manifest edit. The lockfile and the floor already control the version. |
| chrono | governed exception | replace with `jiff` or `time` workspace-wide | About 500 `DateTime<...>` uses across public types; sqlx has no jiff feature; out of scope for a hardening milestone. |
| tz handling | croner 5 + jiff in `cron.rs` | keep chrono-tz | chrono-tz no longer follows tz database changes. |
| OpenAI Responses | hand-rolled on `reqwest 0.12` | `async-openai` 0.43.0 | It pins `reqwest ^0.13` (a second reqwest in `paladin-llm`), duplicates Chat types, and would bypass Paladin's redaction, no-redirect, Cadence and conformance plumbing that every adapter shares. |
| Local embeddings | fastembed `ort-load-dynamic`, pinned | fastembed default features / `ort-download-binaries` | Pulls `hf-hub`, `ureq`, native-tls and downloads at build or run time; violates "no run-time download". |
| Local embeddings | pinned rc.13 | fastembed 7.8.0 + ort rc.15 | Newer but unvalidated against the adapter; API still moving; no security upside until 2.0.0 stable. |

## What NOT to Add

- `async-openai`, `openai-api-rs`, or any provider SDK: every adapter is a thin `reqwest` client by design.
- `ort` features `download-binaries`, `tls-native`, `copy-dylibs`; fastembed features `hf-hub*`, `online`, `image-models`, and the candle backends.
- sqlx features `mysql-rsa`, `sqlx-toml`, `tls-rustls-aws-lc-rs*`, `runtime-smol`, `any`; rmcp `auth` (OAuth client) and `server` outside dev-dependencies; utoipa `yaml`.
- `time` or `jiff` as workspace-wide date types in this milestone (jiff only inside `paladin-storage`'s cron module).
- A direct `zip` dependency (keep it a build-time transitive; the floor is carried by the lockfile and `cargo audit`).
- `rusqlite` (the `libsqlite3-sys` floor is carried by a direct low-level dependency, not a new SQLite wrapper).
- `local-embeddings` in the `full` feature (recommended).

## Installation (manifest edits, summarised)

```toml
# Cargo.toml (workspace)
[workspace]            # rust-version = "1.94" under [workspace.package]
sqlx = { version = "0.9", default-features = false, features = ["runtime-tokio", "tls-rustls-ring-webpki", "sqlite", "chrono", "uuid", "json", "migrate", "macros"] }
# croner = "5.0"  (+ features = ["jiff"], only if the chrono-tz removal is taken)

# Cargo.toml (root crate)
rmcp = { version = "3.12", default-features = false, features = ["client", "transport-child-process", "transport-streamable-http-client", "transport-streamable-http-client-reqwest", "reqwest"] }
# [dev-dependencies] rmcp = { version = "3.12", default-features = false, features = ["server", "transport-streamable-http-server"] }

# crates/paladin-web/Cargo.toml
utoipa = { version = "6", features = ["axum_extras", "chrono", "uuid"] }
utoipa-axum = "0.3"
utoipa-swagger-ui = { version = "10", features = ["axum", "vendored"] }

# crates/paladin-storage + paladin-memory (sqlite features)
libsqlite3-sys = { version = ">=0.39.0, <0.41", optional = true }
```

```bash
cargo update -p rmcp -p sqlx -p libsqlite3-sys -p utoipa -p utoipa-axum -p utoipa-swagger-ui \
             -p rustix -p event-listener -p serial_test
UPDATE_OPENAPI=1 cargo test -p paladin-web openapi_matches_committed_baseline
make api-surface-update && make security && scripts/check-advisory-register.sh
```

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| rmcp migration | HIGH | Registry metadata, source at tags 2.1.0 and 3.12.0, advisory text, compile trial of lib code. Test/example edit list may be incomplete (`--all-targets` stopped early). |
| sqlx migration | HIGH | Cargo.toml at v0.8.6 and v0.9.1, changelog, compile trial; MSRV declared in repo and registry. Migration-runner runtime behaviour untested. |
| utoipa migration | HIGH | Compile and test trial; the OpenAPI diff was reproduced. |
| chrono / chrono-tz disposition | MEDIUM | Facts HIGH; croner 5 + jiff path not compile-tested; croner 5.0.0 is 11 days old. |
| ort / fastembed status | HIGH | crates.io versions, upstream SECURITY.md and Cargo.toml at HEAD, tree diff, advisory-db. |
| OpenAI Responses wire | MEDIUM | Official docs hosts unreachable; facts come from search summaries of the official pages. Live probe will settle details. |
| z.ai | MEDIUM | Facts come from the existing adapter's cited research plus one search; no stack impact either way. |

## Gaps to Address

- **Owner decision needed:** MSRV 1.88 -> 1.94 (recommended) versus keeping the libsqlite3-sys exception.
- Not network-reachable from this session: `rustsec.org` (read the same data from a clone of `rustsec/advisory-db` instead), `platform.openai.com` and `developers.openai.com` (page fetch), `ort.pyke.io` and `docs.z.ai` (not fetched). The Responses event names, tool schema shape, and exact timeout behaviour for pro models therefore need the planned live probe.
- `cargo-deny` and `cargo-audit` were not installed; advisory status was read from the DB directly, licences from crates.io metadata. Run `make security` after each migration step.
- The compile trial covered all library targets of every crate and most test targets; a complete `cargo check --workspace --all-features --all-targets` after applying the edits above is the acceptance test.
- Needs phase-level research: PROV-05 timeouts/background mode; per-arch ONNX Runtime library pins for the multi-arch release; the SQLite upgrade test from a 0.8.6-created database; whether `-D warnings` surfaces further rmcp 3.x deprecations (`Logging`/`Sampling` types are deprecated by SEP-2577 but Paladin does not use them).

## Sources

- crates.io API (version, MSRV, licence, dependency metadata) for rmcp, sqlx family, libsqlite3-sys, utoipa family, zip, jiff, croner, chrono, chrono-tz, time, fastembed, ort, ort-sys, tokenizers, onig_sys, async-openai, serial_test, event-listener, rustix, scc. [HIGH]
- Upstream source at tags: `modelcontextprotocol/rust-sdk` `rmcp-v2.1.0`, `rmcp-v3.12.0` (model.rs, service.rs, features); `launchbadge/sqlx` v0.8.6 and v0.9.1 (Cargo.toml, CHANGELOG.md); `pykeio/ort` HEAD (SECURITY.md, Cargo.toml, docs/content/setup/linking.mdx); `juhaku/utoipa` changelogs. [HIGH]
- `rustsec/advisory-db` shallow clone dated 2026-12-02: RUSTSEC-2026-0457/-0461/-0462 (rmcp), -0459 (libsqlite3-sys), -0543/-0555 (chrono, chrono-tz), -0545/-0546/-0547/-0548 (zip), -0486 (rustix), -0221 (event-listener), -0205 (scc), RUSTSEC-2026-0097 (rand), RUSTSEC-2024-0436 (paste). [HIGH]
- chronotope/chrono issue #1768 (maintainer statements through 2026-12-01). [HIGH]
- PR branch `feature/local-embeddings` (`git fetch` + `git show FETCH_HEAD:...`; `cargo tree` with and without the feature). [HIGH]
- OpenAI GPT-5.5 Pro model page and Responses-vs-Chat guides, via web search summaries (developers.openai.com). [MEDIUM]
- docs.z.ai chat-completion reference and thinking guides, via web search summaries. [MEDIUM]
- Compile and test trial in a scratch copy of `main` at `1539637` (edits not applied to the repository): `cargo update` for the targeted crates, `cargo check --workspace --all-features --all-targets`, `cargo test -p paladin-web --lib openapi`. [HIGH]
