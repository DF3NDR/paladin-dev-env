# Pitfalls Research

**Domain:** Hardening an existing, published Rust multi-agent framework (12 crates, Trusted Publishing,
required semver/deny/audit/api-surface/coverage gates) through three major-version dependency
migrations, a deliberate semver break, an offline-embedding feature rebased from a stale branch, a new
OpenAI wire protocol, and durable-runtime correctness fixes. Milestone v0.12.0 "Hardening, Provider
Completion and Local Embeddings".
**Researched:** 2026-12-02
**Confidence:** HIGH for upstream version facts and for every repo fact (each was read from the tree,
crates.io's API, the RustSec advisory-db clone or the upstream changelogs, and is cited). MEDIUM for
behaviour I could infer but not run (nothing was built or tested in this session). LOW where marked
(OpenAI Responses specifics: `platform.openai.com` and `rustsec.org` were unreachable from this
session, so those claims rest on a stale OpenAPI snapshot plus prior knowledge).

Confidence tags: **[HIGH]** read from a primary source in this session; **[MED]** inferred from primary
sources, not executed; **[LOW]** prior knowledge or unverified, must be probed before it is relied on.

## The five findings that change the roadmap

1. **`sqlx` 0.9.1 requires rustc 1.94.0; the workspace MSRV is 1.88.** [HIGH] The bump is therefore an MSRV
   decision, not a dependency bump. It also breaks `Dockerfile`, `Dockerfile.chef` and `Dockerfile.server`
   (all `FROM rust:1.93-slim-bookworm`) and the devcontainers' `cargo install --locked sqlx-cli`.
2. **Moving to `sqlx` 0.9.1 does not lift `libsqlite3-sys` out of the advisory range.** [HIGH] `sqlx-sqlite`
   0.9.1 accepts `>=0.30.1, <0.41.0`; Cargo keeps the locked 0.30.1. RUSTSEC-2026-0459 stays live until the
   lockfile is explicitly moved to >= 0.39.0.
3. **Replacing `chrono` retires nothing.** [HIGH] 25 packages in `Cargo.lock` depend on it; 12 are not
   Paladin crates (`croner`, `tokio-cron-scheduler`, `serde_with`, `schemars`, `atom_syndication`,
   `diligent-date-parser`, `sqlx-*`, `rmcp`). RUSTSEC-2026-0543 would still fail `cargo-deny`. The
   disposition is a governed long-term exception. `chrono-tz` is the only separable half.
4. **The deliberate `LlmConfig` break cannot be gated today.** [HIGH] `check-migration-allowlist.sh` reads only
   MIGRATION.md section 11.2, and it passes silently when that heading is missing or renamed (todo R-35).
   Re-pointing it at a new section 12 without fixing R-35 first yields a gate that cannot fail.
5. **`rmcp` 3.9.0's fix is a hard-coded cap with a new error variant, and the cap exists only in rmcp's own
   client.** [HIGH] 16 MiB for JSON bodies, 64 KiB for non-2xx bodies, `StreamableHttpError::ResponseBodyTooLarge`.
   Replacing the transport with a custom `StreamableHttpClient`, or enabling the `auth` feature with the
   permissive constructors, re-introduces exactly the two advisories being closed.

## Critical Pitfalls

### Pitfall 1: The `sqlx` bump is silently an MSRV bump to 1.94 [HIGH]

**What goes wrong:** `sqlx` 0.9.1 and `sqlx-sqlite` 0.9.1 declare `rust-version = 1.94.0` (crates.io API;
CHANGELOG: "supported Rust version for the cycle is 1.94.0"). The workspace declares 1.88 once, in
`Cargo.toml:18`, inherited by every manifest. The `msrv` job (`ci.yml:349`) runs
`cargo check --workspace --all-features --all-targets` on 1.88 and goes red. `rust-toolchain.toml` pins
1.97.1, so every local build and the `stable`/`beta` matrix stay green and hide it. The facade depends on
`paladin-memory` and `paladin-storage` with the `sqlite` feature unconditionally (`Cargo.toml:95-96`), so
every consumer inherits sqlx and therefore the new floor.

**Why it happens:** `resolver = "3"` is MSRV-aware, but it only prefers compatible versions when one exists.
No `sqlx 0.9.x` is compatible with 1.88, so Cargo falls back to the incompatible release with a warning.
MIGRATION.md section 9.3 records the 1.88 floor as measured and single-sourced, so the temptation is to
hold 1.88 and "just pin something".

**How to avoid:**
- Treat it as a recorded decision before any code: raise `workspace.package.rust-version` to 1.94 (the only
  forward path that retires RUSTSEC-2026-0459), with an ADR, a MIGRATION.md section 9.3-style row and a
  CHANGELOG entry. Do not keep 1.88 by adding a new exception, which is the option section 9.3 rejected for
  RUSTSEC-2026-0009.
- Change every place that holds the literal, not just the manifest: `ci.yml` (job name `MSRV (Rust 1.88)`,
  `RUSTUP_TOOLCHAIN`, `dtolnay/rust-toolchain@1.88`, cache key `msrv-1.88`); the three Dockerfiles
  (`rust:1.93-slim-bookworm` is below 1.94); `Cargo.toml` lines 13-17 (the explanatory chain); README.md and
  at least ten `docs/src` pages (`installation.md`, `development-setup.md`, `stable-api.md`, `cicd.md`,
  `overview.md`, and others). `check-version-strings.sh` does not gate the MSRV literal, so drift will not
  fail CI.
- The MSRV job is not a required ruleset context (v0.10.0 audit row 5), so renaming it is free. Do not
  rename the required `Semver Checks` context in the same change (Pitfall 9).
- Re-evaluate the `fastembed =7.1.0` / `ort =2.0.0-rc.13` pin (Pitfall 8): its stated reason is "7.7.x needs
  `ort` rc.15 which needs rustc 1.92". Raising the floor to 1.94 removes that reason.
- Note that resolver 3 re-targets `cargo update` at the new floor: expect many unrelated patch bumps (for
  example `zip` jumps from 9.7.x to 9.9.0, whose `rust-version` is 1.89). Review the lock diff.

**Warning signs:** `error: package sqlx v0.9.1 cannot be built because it requires rustc 1.94.0`; the
`MSRV` and `Docker Build` jobs red while `Unit Tests` are green.

**Phase to address:** an opening decision phase (ADR plus gate/doc edits), before the sqlx migration phase.

### Pitfall 2: `libsqlite3-sys` stays at 0.30.1 after the `sqlx` upgrade [HIGH]

**What goes wrong:** the todo step is "bump `sqlx` and confirm the lockfile resolves `libsqlite3-sys`
>= 0.39.0". `sqlx-sqlite` 0.9.1 depends on `libsqlite3-sys >=0.30.1, <0.41.0` (crates.io dependency API),
and the 0.9.0 changelog says the minimum rises only in major releases. A lockfile that already holds 0.30.1
satisfies the range, so `cargo update -p sqlx` leaves it. The three SQLite-backed crates keep bundling the
vulnerable SQLite and the exception row for RUSTSEC-2026-0459 is still needed, while the upgrade PR looks
complete. The advisory-db entry says 0.39.0 bundles SQLite 3.54.0 (and 0.39.1 bundles 3.54.1) and that 0.39
declares Rust 1.88.

**How to avoid:**
- Run `cargo update -p libsqlite3-sys` (or `--precise 0.39.1`/the newest MSRV-compatible 0.40.x) in the same
  commit, and assert the result: `cargo tree -i libsqlite3-sys` must show >= 0.39.0.
- Make it durable so a regenerated lockfile cannot regress: add a lower bound that excludes < 0.39 (a direct
  `libsqlite3-sys = ">=0.39"` dependency in `paladin-storage`/`paladin-memory`, or a `deny.toml` `[bans]`
  entry with a version requirement; verify cargo-deny's exact syntax, [LOW]). `links = "sqlite3"` means only
  one version can exist in a graph, so check that no other workspace crate or consumer pulls `rusqlite`.
- Delete the exception row only when `cargo audit` and `cargo deny check` are green without it.

**Warning signs:** `cargo audit` still printing RUSTSEC-2026-0459 after the bump; `libsqlite3-sys` unchanged
in the `Cargo.lock` diff.

**Phase to address:** the sqlx migration phase; verification step is the exception removal.

### Pitfall 3: `sqlx` 0.9 feature-surface changes that fail to compile or quietly change behaviour [HIGH unless marked]

**What goes wrong:**
- `runtime-tokio-rustls` no longer exists. The 0.9.1 feature map has `runtime-tokio` plus `tls-rustls`
  (= `tls-rustls-ring`); the changelog says combined runtime+TLS features were deleted. The workspace
  declares `features = ["runtime-tokio-rustls", ...]` (`Cargo.toml:44`), so resolution fails.
- The `sqlite` feature now expands to `sqlite-bundled` + `sqlite-deserialize` + `sqlite-load-extension` +
  `sqlite-unlock-notify`. Three new capabilities arrive through the meta-feature. `unlock-notify` changes how
  `SQLITE_LOCKED` contention is waited on [MED], which can alter timing in the concurrent SQLite stores
  (Waypoint, Run, Treasury, Garrison). Prefer `sqlite-bundled` explicitly in `paladin-storage` and
  `paladin-memory`; a plain `sqlx/sqlite` in their features also needs the change.
- MySQL: `rsa` is now optional behind `mysql-rsa`; sqlx-mysql 0.9.1 takes `rsa ^0.10.0-rc.18`, a prerelease.
  Without it, MySQL 8's `caching_sha2_password` over a non-TLS connection can no longer complete RSA key
  exchange [MED, per changelog "connections needing RSA encryption now need to enable `mysql-rsa`"]. Enabling
  it re-adds `rsa` to the lock and keeps RUSTSEC-2023-0071 live. Decide explicitly; do not enable it
  reflexively to make a test pass. The MySQL adapter (`mysql_content_repository.rs`) has no CI job that
  talks to MySQL (no `mysql` in `ci.yml`), so a regression would not be seen.
- MySQL text columns now infer `String` instead of `Vec<u8>` and `SET NAMES utf8mb4` is sent (changelog).
  `mysql_content_repository.rs` reads typed columns by name, so likely fine, but unexercised.
- `cargo install --locked sqlx-cli` no longer works (changelog). `.devcontainer/Dockerfile` and
  `Dockerfile.dev` (lines 105 and 155) run exactly that and will fail the devcontainer build.
- `rsa` leaves the lockfile when `mysql-rsa` stays off (`Cargo.lock`: `rsa` is reached only via
  `sqlx-mysql`). The RUSTSEC-2023-0071 row then becomes stale (see Pitfall 5).

**De-risked by measurement (do not spend plan time on these):**
- No `sqlx::query!`/`query_as!` macros and no `.sqlx` directory, so offline query metadata is not in play
  (grep of `crates/` and `src/`, plus `ls -a`). `sqlx::migrate!` (13 sites) and `macros` (for `migrate!`)
  remain.
- The new `impl SqlSafeStr` requirement on `query*()` is a no-op here: all 249 call sites pass a string
  literal or a `const &str` (one test-local variable at `run/postgres.rs:1503` to confirm by compiling).
  No `AnyPool`, `RawSql` or `Migrate` trait use was found.

**Still unverified [LOW]:** that a database created by sqlx 0.8.6 migrates cleanly under 0.9.1
(`_sqlx_migrations` checksums, the new `no_tx` marker handling). Add one test that opens a 0.8-era SQLite
fixture file with the 0.9 `MIGRATOR` for each of the nine storage migrators and the memory migrator. The
contract suites (13-function `WaypointPort`, 14-clause `RunRepositoryPort`) already exist and should run
unchanged against 0.9; they are the acceptance bar, plus the Postgres Tier-2 job.

**Phase to address:** the sqlx migration phase.

### Pitfall 4: `rmcp` 2 to 3 re-introducing the two advisories through configuration [HIGH unless marked]

**What goes wrong:**
- **The cap lives in rmcp's own client.** RUSTSEC-2026-0462 (advisory-db): fixed in 3.9.0 by capping
  successful JSON bodies at 16 MiB and non-success bodies at 64 KiB, counted after decompression, rejecting an
  oversized `Content-Length` early, returning `StreamableHttpError::ResponseBodyTooLarge`. The advisory's own
  workaround is "write a custom `StreamableHttpClient` that enforces a limit". Any later change that swaps
  `StreamableHttpClientTransport::<reqwest_mcp::Client>` (`mcp_protocol.rs:209`) for a custom client (to add
  redirect, proxy, SSRF or timeout policy) drops the cap unless it re-implements it. The exposure works during
  `initialize`, before auth.
- **The cap is not configurable.** A tool returning more than 16 MiB of JSON now fails. Paladin's
  `resource_controls.rs` bounds time and concurrency only, never size, so rmcp's cap is the only size bound.
  The new error arrives as `ServiceError::TransportSend` and is mapped by `err.to_string()` into
  `ArsenalError::TransportError` (`mcp_protocol.rs:381`); a non-2xx body up to 64 KiB can now ride along in that
  text. The house rule "redact, then bound" (`paladin_llm::redaction`, already applied in
  `tool_result_formatter.rs`) is not applied on this path today. Pass the string through it.
- **The OAuth SSRF fix is feature-gated and has escape hatches.** RUSTSEC-2026-0457 (advisory-db): affected
  2.0.0 to < 3.7.0; fixed by a resolving DNS policy in `AuthorizationManager::new`. Clients created with
  `new_with_oauth_http_client` "don't get the resolved-address checks"; `new_allowing_private_addresses`
  disables the policy. Paladin does not enable the `auth` feature (SECURITY-EXCEPTIONS.md row, measured
  2026-11-20). The trap is enabling `auth` during the migration "because 3.x supports it", then using either
  escape hatch to get a test server on loopback to work. The row's revisit condition already says enabling
  `auth` before the upgrade "must block the change"; keep that rule for the permissive constructors after it.
- **MCP URLs must stay operator-supplied.** The partial compensating control for -0462 is that "no paladin-web
  route and no model output selects an MCP server URL". A v0.12.0 feature that lets a run or tenant name an
  MCP server (the HTTP surface is documented as deliberately narrower than the embedded one) turns every
  property above into an SSRF/DoS surface. Add a test that fails if any web DTO gains an MCP URL field.
- **Redirects with credential headers [MED].** `from_config` builds a default `reqwest` client, and the
  security instructions require that a client sending a credential header never follow redirects. rmcp 3.6.0
  changed the default client to follow same-origin 307/308 (#1367, changelog). reqwest strips `Authorization`
  across origins but not arbitrary `custom_headers` (for example `X-Api-Key`). Add a wiremock test: a 3xx to a
  different origin must not receive the bearer token or any custom header, and a same-origin 307 must not
  forward headers the operator did not name.
- **Deprecations become CI failures.** rmcp 3.4.0 deprecated the `ServerInfo` and `ClientInfo` aliases (#1156,
  changelog). `mcp_protocol.rs:33,210` uses `ClientInfo::default().serve(...)` and
  `tests/integration/mcp_streamable_http_test.rs:29,60` uses `ServerInfo::new(...)`; CI runs
  `cargo clippy --all-targets --all-features -- -D warnings` (`ci.yml:71`). Migrate to `ClientConfig` /
  `ServerConfig`, do not `#[allow(deprecated)]` (the repo removed its crate-wide allows in v0.11.1).
- **Error classification is string matching.** `looks_like_auth_failure` (`mcp_protocol.rs:365`) matches
  `"auth"`, `"401"`, `"forbidden"` etc. in `e.to_string()`. rmcp 3.7.0 (keeps 401/403 when the body is a
  JSON-RPC error), 3.8.0 (body-free HTTP status errors) and 3.11.0 (auth challenge on `TransportSend`) all
  change that text. Assert on the typed variant, then keep the heuristic as a fallback.
- **The hermetic test server drifts.** The fixture uses `StreamableHttpServerConfig::default()` with
  `LocalSessionManager` (`tests/integration/mcp_streamable_http_test.rs:180-185`). 3.0.0-beta.1 renamed
  `stateful_mode` to `legacy_session_mode` and the 2026-07-28 protocol revision adds server discovery with
  sessionless fallbacks (3.2.0, 3.4.1). The "never-responding" and "malformed" fixtures (lines 211, 304) assert
  specific failure shapes and the 30 s handshake bound; re-prove each red-then-green rather than adjusting
  assertions until they pass.
- **rmcp types are in the public API.** `MCPClient::server_capabilities()` returns
  `Option<Arc<rmcp::model::InitializeResult>>` (`mcp_protocol.rs:225`). `cargo-semver-checks` cannot see a
  dependency's major bump, so a MIGRATION.md row is manual (Pitfall 9).
- **Exact pin policy.** `=2.1.0` was chosen deliberately (D-06) but rmcp shipped 3.9.0 to 3.12.0 in 21 days.
  An exact pin in a published facade makes every future rmcp advisory a Paladin release. Decide caret-plus-lock
  versus exact pin once, in the ADR. The `reqwest_mcp` alias must keep unifying with rmcp's `reqwest ^0.13.2`
  (still true for 3.11.0 per crates.io); `otel_sink.rs` depends on the same alias.
- **Version choice.** The todo says ">= 3.9.0 (latest seen 3.11.0)"; 3.12.0 (2026-11-26) exists and makes
  `chrono` an optional default feature (#1474). With `default-features = false` (as Paladin has it) rmcp then
  drops `chrono`. Target 3.12.x, not 3.9.0.
- Also new in the lock: rmcp 3 brings `sha2 ^0.11`, `base64 ^0.23`, `process-wrap ^10`; the workspace has
  `sha2 0.10`. Expect duplicate-version warnings (`multiple-versions = "warn"` is not a failure).

**Warning signs:** `ResponseBodyTooLarge` appearing as an opaque `TransportError`; a custom client in a
diff; `features = ["auth"]` in any manifest; `#[allow(deprecated)]`; a bearer token visible in a wiremock
request after a redirect.

**Phase to address:** the rmcp phase, first in the milestone (RUSTSEC-2026-0462 is the only live exposure).
Verification: a size-cap test (a server streaming whitespace forever must fail bounded) and `cargo tree -e
features -i rmcp --all-features` showing no `auth`.

### Pitfall 5: Exception rows left behind, removed early, or never actually retired [HIGH]

**What goes wrong:**
- **Rows that retire for free and are not on the todo's list.** `paste` 1.0.15 is reached only via
  `utoipa-axum` (lock analysis), and utoipa-axum 0.3.0 and utoipa-gen 6.0.0 replace it with `pastey` (#1452). The
  RUSTSEC-2024-0436 row (`SECURITY-EXCEPTIONS.md`, `deny.toml`) goes stale on the utoipa PR. Likewise `rsa`
  0.9.10 is reached only via `sqlx-mysql`; unless `mysql-rsa` is enabled, RUSTSEC-2023-0071 goes stale on the
  sqlx PR. `scripts/check-advisory-register.sh` fails a row whose crate left `Cargo.lock`, so the next PR goes
  red with a message that does not mention the migration. Count the rows to remove: seven interim rows, plus
  `paste`, plus `rsa` conditionally.
- **The liveness check is crate-level, not version-level.** A row passes while the crate is in the lock even
  when the locked version is already patched. All six `zip` rows (0367, 0368, 0369, 0429, 0545, 0548) share
  one lift, and RUSTSEC-2026-0548 needs `zip >= 9.0.5`. `utoipa-swagger-ui` 10.0.2 requires `zip ^9.0`, so a
  conservative `cargo update` can legally keep an affected 9.0.x. Assert the locked version, not just the
  crate.
- **A fix that lands without its row removal, or the reverse.** Removing a row before the lock moves turns
  `Security Audit` and `License & Dependency Policy` red, both required with no bypass
  (`protect-main-branch.json`); that is the failure that forced the seven interim rows on 2026-11-20. Remove
  each row in the same commit that moves the lock, in three places (`SECURITY-EXCEPTIONS.md`,
  `.cargo/audit.toml`, `deny.toml`) plus the register's count prose ("23 live suppressions" heading and the
  dated banners).
- **Review dates are decorative.** The guard only requires non-empty fields (`check-advisory-register.sh:155`);
  nothing compares `review_date` to today. Twelve rows carry `review_date = "2026-12-31"` (rsa, tokio-tar,
  lopdf, two quick-xml, smartstring, dotenv, fxhash, number_prefix, rustls-pemfile, paste, unsafe-libyaml),
  and the rmcp rows say "first planning day of the v0.12.0 milestone, whichever is earlier", which is
  2026-12-02. All lapse during this milestone with no failure. This is the v0.8.0 lesson ("a gate that cannot
  fail") recurring. Re-review each deliberately and either re-date with a reason or retire.
- **More advisories will land mid-milestone.** CI installs `cargo-audit` and `cargo-deny` unpinned
  (`ci.yml:116,238`), and seven new advisories forced the interim rows within days of the lettre bump. Budget a
  late "advisory sweep" step in every dependency phase; do not read the state of 2026-11-20 as final.
- **The OSV-Scanner alerts 23-25 todo** (`event-listener` 5.4.1 via `sqlx-core`, `scc` 2.4.0 via dev-only
  `serial_test`) is partly solved for free by the sqlx bump; do not add a row for something a `cargo update -p`
  clears. `rustix` 1.1.4 is also in the todo's step 5.

**How to avoid:** one acceptance check per retiring plan: `grep -c <id> SECURITY-EXCEPTIONS.md deny.toml
.cargo/audit.toml` is 0 for each retired id, `make security` and `make check-advisory-register` are green, and
the locked version of the named crate is printed in the plan summary. Extend the register guard to compare the
locked version to the advisory's patched range, and make an expired `review_date` a failure, in the first plan
that touches the register (proving each red on a planted defect, the v0.11.1 house shape).

**Phase to address:** every dependency phase for its own rows; a gate-repair step in the opening phase.

### Pitfall 6: Planning a `chrono` migration that cannot achieve its goal [HIGH]

**What goes wrong:** the todo offers "a governed exception or a replacement date library". Measured:
`chrono` is imported in 283 `.rs` files across every library crate and the facade, appears in 168 public
`DateTime` fields (for example `Entity` timestamps in `paladin-core`, `Garrison` timestamps, `Notification`),
in 32 files of `paladin-ports` (public trait signatures) and 24 lines of the facade's public-API snapshot.
Rows are persisted as RFC 3339 text (`to_rfc3339`/`parse_from_rfc3339` in `sqlite_user_repository.rs`,
`sqlite_workflow_repository.rs`) or read through sqlx's `chrono` feature (`row.try_get::<DateTime<Utc>>` in
`run/sqlite.rs:270`). And even a perfect workspace migration leaves `chrono` in the lock through `croner`,
`tokio-cron-scheduler`, `serde_with`, `schemars`, `atom_syndication`, `diligent-date-parser` and `sqlx-core`
(lock analysis). RUSTSEC-2026-0543 would still fail `cargo-deny`, so the exception row cannot be deleted.

**Why it matters beyond effort:** swapping the type changes the wire/persisted format. `time`'s serde default
is not RFC 3339; `jiff::Timestamp` and chrono differ on offset spelling (`Z` vs `+00:00`) and fractional-second
trimming. SQLite stores timestamps as text and the repositories compare them in SQL, so a mixed-format table
sorts and filters wrongly. `Entity` JSON is read-aliased and persisted since ADR-0060; the v0.9.0 OpenAPI
golden pins serialized shapes. It is also a public break of nearly every crate.

**How to avoid:** record the disposition as a governed unmaintained-crate exception (owner, review date,
compensating control "unmaintained notice, vulnerability-class advisories still scanned", mirrored in
`deny.toml`), with a concrete trigger (an advisory upgraded to vulnerability class, or `croner` and sqlx moving
off chrono). It is the existing row's own revisit condition. Do not start a migration "to retire the row".
`chrono-tz` is the only separable half: it is used only by `paladin-storage/src/cron.rs` and nothing else in
the lock depends on it, but `croner` is generic over chrono's `TimeZone`, so replacing it means a custom
`TimeZone` or replacing `croner`; treat that as its own scoped decision with the same exception fallback.
Timebox the decision in the opening phase.

**Phase to address:** the opening decision phase (ADR). The code consequence is a one-row edit.

### Pitfall 7: `utoipa` 6 output drift hitting the committed spec, the v0.9 golden, and the release-time regeneration [HIGH facts, drift itself unmeasured]

**What goes wrong:** utoipa 6.0.0 (2026-09-23) changed generated output in ways that touch this repo
(changelogs): `Option<_>` fields that are non-nullable now emit `title`/`default` on `RefBuilder` instead of
wrapping in `oneOf` (#1380); `OneOfBuilder` emits `nullable_item` last (#1299); "min properties" generation was
fixed (#1623, 6.0.1); header generation changed for optional schemas (#1555); expression `ignore` support was
removed from `ToSchema`/`IntoParams` (#1619); `serde_norway` replaced by `yaml_serde`. OpenAPI 3.2 is opt-in:
the default serialises `3.1.0` (`utoipa/src/openapi.rs`, `Version31` is `#[default]`), so the version string
will not move. The crate has 156 `utoipa::`/`ToSchema`/`IntoParams`/`routes!` references and a 161 KB committed
`crates/paladin-web/openapi.json`.
- `openapi_matches_committed_baseline` regenerates with `UPDATE_OPENAPI=1`. The release recipe
  (`Makefile:719-725`) regenerates the baseline automatically at the version bump. Any unreviewed drift present
  at that moment is blessed into the "version bump" commit and never read.
- `crates/paladin-web/tests/openapi_golden_v0_9.rs` compares the live spec to a frozen v0.9.0 fixture for six
  `/v1/agents` paths, with narrowly documented per-phase normalisations. A changed `Option<$ref>` rendering
  fails it. The fixture has no regeneration path by design. The wrong fix is to loosen the comparison or
  regenerate the fixture; the house pattern is one named, documented strip function per sanctioned divergence.
- `ci.yml:1254-1315` generates a Python client from `openapi.json` with
  `openapitools/openapi-generator-cli:v7.25.0` and a documented npm fallback; `scripts/sdk-smoke/smoke-http.sh`
  consumes it. Changed nullability can change generated types without touching the Rust.
- `paladin_web::openapi_spec()`/`build_openapi()` return `utoipa::openapi::OpenApi` (`openapi.rs:66,84`), a
  third-party type in public signatures. The facade snapshot (`.project/current-exports.txt`) covers only the
  root crate, and semver-checks cannot see a dependency major, so this break is invisible to every gate.
- `utoipa-swagger-ui` 10.0.2 needs `utoipa ^6.0.0`, `utoipa-axum` 0.3.0 needs `utoipa ^6.0.0`: all three move
  together or not at all. `zip` must resolve >= 9.0.5 (Pitfall 5).

**How to avoid:** first plan of the phase is measurement, not editing: build the migrated tree, run
`UPDATE_OPENAPI=1` into a scratch path, and classify every hunk of the diff against the changelog entries
above (expected: nullable shape; anything else is a finding). Commit the regenerated baseline inside the
utoipa PR, reviewed, so the release-time regeneration changes only `info.version`. Keep the v0.9 golden
unchanged and add a named normalisation only if a hunk is proven to be the sanctioned `Option` rendering. Run
the SDK-smoke job against the new spec. Add a MIGRATION.md row for the `OpenApi` public type. Verify the
served Swagger UI still mounts (`docs_router`) in the e2e job.

**Warning signs:** a diff in `openapi.json` larger than `info.version`; edits to
`tests/fixtures/openapi-v0.9.0.json`; `check-advisory-register.sh` failing on `paste`.

**Phase to address:** the utoipa phase. Run after the sqlx phase if a single lockfile rebase is wanted.

### Pitfall 8: Incorporating PR #68 (`local-embeddings`) - stale branch, prerelease native dependency, and gates that go green without testing it [HIGH facts, MED consequences]

State of the PR (`gh api`): open, `mergeable: false`, `mergeable_state: dirty`, 3 commits, head `976364a`,
base `70657919` (v0.11.0). CI on the head was green (MSRV, Crate Isolation (paladin-llm), clippy, Docker,
Postgres), but against v0.11.0's CI, not today's.

**8a. Rebase mechanics.**
- Never hand-merge `Cargo.lock` (the PR adds 327 lines for 27 packages: `fastembed 7.1.0`, `ort`, `ort-sys`,
  `tokenizers`, `onig`/`onig_sys`, `ndarray`, `libloading`, `safetensors`, `monostate`, `esaxx-rs`,
  `base64 0.13.1` and others). Take `main`'s lock after the dependency migrations, apply the manifest change and
  let Cargo add only the new packages. The PR's `paladin-llm` manifest says `version = "0.11.0"` on
  `paladin-ai-core` and `paladin-ports` (path dependencies); main is 0.11.1. A mismatched version on a sibling
  path dependency is a v0.10.0-class publish failure (3 of 12 crates published); `check-publish-order.sh` and
  `check-release-consistency.sh` should catch it, so run them, not a workspace-overlay dry run.
- Landing order: three major migrations rewrite most of `Cargo.lock`; land them first, then re-derive the PR's
  additions on the result. The MSRV decision (Pitfall 1) decides whether `fastembed` stays at `=7.1.0`.
- Preserve authorship and PR linkage (rebase and push to the PR branch, or `cherry-pick -x`); do not close #68
  without a merge reference. Root and crate CHANGELOGs have an `[Unreleased]` entry that conflicts with the
  0.11.1 finalisation (`check-changelogs.sh`, `finalize-crate-changelogs.sh`).
- `make api-surface` (never run on the PR) will report no difference: `extract-public-api.sh` runs
  `cargo public-api --simplified` with default features, and the new `pub use ... local::embedding::*` is
  feature-gated. A green api-surface here is not evidence. Pin the new surface some other way (a compile-time
  muster under the feature, or a feature-enabled extraction) and say so in the plan.

**8b. Prerelease and exact pins in a published crate.**
- `ort 2.0.0-rc.13` and `fastembed =7.1.0` are exact-pinned optional dependencies of `paladin-llm`. crates.io
  accepts prerelease dependencies, so the publish succeeds, but a consumer who also depends on `fastembed` or
  `ort` cannot unify with exact pins and gets a hard resolution error only when they enable the feature.
  `fastembed` is already at 7.8.0 (2026-11-22; 7.1.0 is 8 releases old) and `ort` is at rc.15, which declares
  rustc 1.92 (rc.13 declares 1.88). The pin exists only because of the MSRV floor.
- rc releases carry no stability promise; the next `ort` rc can change the minimum ONNX Runtime version, and the
  PR pins one runtime library (`libonnxruntime.so.1.31.0`, size and sha256). Bumping `ort` means re-pinning the
  library hash in lockstep, or a runtime `load` error that CI will never show [MED].
- `scripts/publish-crates.sh`/`cargo publish` verify with default features, so the publish path does not compile
  the feature at all. The v0.10.0 lesson applies: a green dry run does not exercise it. Rehearse the real
  publish path on a throwaway `v0.12.0-rc.N` tag (v0.9.0 pattern) because this release changes the MSRV, adds
  prerelease optional dependencies and moves three major dependencies at once.
- Record the new dependencies in MIGRATION.md section 9.3 as every previous dependency phase did (X-11.4).

**8c. `--all-features` and `full` legs compile it everywhere.** `ci.yml:71` (clippy `-D warnings`), `:82`
(`cargo doc --workspace --all-features` with `-D warnings`, ADR-0033's second bar), `:366` (MSRV
`--all-features --all-targets`), the Crate Isolation `paladin-llm --all-features` build and test, and
`feature-flags.yml` (`--all-features`, `--features full`) all pull it in. The PR also adds
`local-embeddings` to `full`, against the `otel`/`storage-postgres`/`redis-cache` precedent recorded in
`Cargo.toml` (kept out of `full`). Decide explicitly; leaving it out removes it from the `full` leg and the
Example Muster. The PR's rustdoc was written before v0.11.1 removed all eight crate-level rustdoc suppressions,
so run the second doc bar after the rebase. `onig_sys` needs a C compiler; the sandbox has hit
`No space left on device` on workspace builds in three milestones, and this adds 27 packages.

**8d. What cannot run in CI, and the coverage floor.**
- The 970-line adapter has a mock `EmbedBackend` seam, so orchestration (batching, sorting, error mapping,
  telemetry refusal, size/sha256 refusal) runs hermetically in the Crate Isolation job. The real-weights tests
  (`local_embedding_real.rs`) are `#[ignore]` and need a 133 MB model plus the runtime library. `load_backend`
  and the `fastembed`/`ort` glue is therefore never executed anywhere in CI. State this in the plan; do not
  claim it is verified.
- The `coverage` job runs `--features integration-tests,llm-all` (`scripts/coverage.sh:101`), so the feature is
  never compiled there: it neither counts toward nor dilutes the 82% floor. Do not "fix" the denominator by
  adding the feature to the coverage run; the model files are absent and the glue would drag the figure down.
- `local_embedding_deps.rs` shells out to `cargo tree --offline`; it needs a populated registry cache and can
  fail on a clean runner. It is the only guard that `hf-hub`, `ureq` and `reqwest` stay out of the feature's
  tree; keep it and make it fail clearly.
- Human-only evidence: the real-weights run needs the operator to place the model and library (the setup step
  is the maintainer's). Name it as a `human_needed` backstop with the exact command (v0.9.0 lesson).

**8e. Platform and security properties of the pinned spec.** The spec pins a single Linux file name and hash
(`libonnxruntime.so.1.31.0`); on macOS, Windows or arm64 (a stated deploy target is multi-arch amd64+arm64) the
adapter refuses. Document the Linux-x86_64-only scope or add per-platform entries from measured hashes. The
model is hashed and its bytes handed over, but the shared library is hashed and then loaded by path with
`ort::init_from`, so a check-then-load window exists between hash and `dlopen` [MED]; the manual
credential-handling review in `security.instructions.md` should name it. `ORT_DISABLE_TELEMETRY=1`
must already be set (the crate cannot call `set_var` under edition 2024), so a deployment manifest, not code,
carries the requirement; add it to the k8s examples and the docs. Release binaries are built with
`--features cli,web-server` (`release.yml:336,338`), so the feature is source-build-only; say so.

**8f. Dependency policy for the new crates.** `deny.toml` runs `all-features = true`, so every new crate is
licence-checked. All new names are permissive types already on the allow list (`libloading` is ISC, allowed).
No advisory exists for any of the 27 new package names in a fresh advisory-db clone (checked by directory name
only, [MED]); neither `cargo-deny` nor `cargo-audit` is installed in this sandbox, so the real run is CI's.
`base64 0.13.1` adds yet another `base64` version; `multiple-versions = "warn"` will not fail.

**Performance traps (MED, from reading the adapter):** inference runs on `spawn_blocking` behind one `Mutex`, so N
concurrent callers occupy N blocking-pool threads while one runs; loading holds the verified bytes of a 133 MB
model in memory alongside the runtime's copy (budget roughly 2-3x model size at startup against the pod startup
budget of 30 s and the memory limit).

**Phase to address:** a dedicated embeddings phase, after the dependency majors and the MSRV decision.

### Pitfall 9: The deliberate `LlmConfig` break, the semver baseline re-pin, and gates that cannot see either [HIGH]

**What goes wrong (the interactions):**
- **The gate cannot see the break it must permit.** CI's `semver` job runs `cargo semver-checks check-release
  --release-type patch` against a pinned baseline, one package at a time, with a zero-check tripwire
  (`scripts/check-semver.sh`). Adding `LlmConfig.zai` (public, constructible, not `#[non_exhaustive]`; 39
  literal sites in the repo) fires a struct-field lint (read the exact id from the first red run) in `paladin-llm` and again in the facade `paladin-ai`,
  which re-exports `LlmConfig` (`src/lib.rs:225`). Permitting it needs a crate-wide
  `[package.metadata.cargo-semver-checks.lints]` allow per crate, a mirrored `[[entry]]` in
  `.cargo/semver-checks-allowlist.toml`, and a `Y` row in MIGRATION.md. `check-migration-allowlist.sh` reads only
  section 11.2 (the frozen v0.11.1 record) and passes when that heading is absent (todo R-35). Re-pointing it to
  a new section 12 while R-35 is open means a typo in the heading silently disables the gate. Fix R-35 (exactly
  one window-opening heading, plus a harness case) and R-36 (the allow mirror sees only the exact string `"allow"`
  in one metadata table) before adding the entry, and prove the repaired gate red on a planted defect.
- **A crate-wide allow is a blanket.** One `allow` for the field-added lint silences that lint for every item in
  `paladin-llm` for the whole development window, so a second accidental break of the same class is invisible.
  Land the break as late and as small as the plan allows, and retire the allow and the entry in the same plan as
  the baseline re-pin to 0.12.0 after the tag (the header of the allowlist file describes exactly this
  retirement; Phase 52 did it).
- **Make it the last such break.** Add `#[non_exhaustive]` plus a constructor/builder in the same release so the
  next provider block is not another break; this is a second break, so do it deliberately once or not at all,
  with a MIGRATION.md row. The consumer-surface muster uses `..LlmConfig::default()` (`tests/consumer_surface_muster.rs:383`),
  which survives an added field, so it will not go red; do not read a green muster as proof the consumer is
  unaffected, file the break to the consumer as the v0.11.0 handoff pattern did.
- **Re-pin and rename.** The baseline is `SEMVER_BASELINE_VERSION="0.11.0"` in `check-semver.sh:86` and the job
  name `Semver Checks (vs v0.11.0)` is a required ruleset context (`protect-main-branch.json:159`). Renaming
  the job without the ruleset makes every PR unmergeable; renaming the ruleset first strands open PRs. The
  ruleset change is the maintainer's act. Sequence: maintainer adds the new context alongside the old, the job
  is renamed, the maintainer removes the old context. Do not try to drive the ruleset from a plan.
- **Do not make the gate pass by changing the release type.** With a manifest at 0.12.0 and no flag the tool
  infers a 0.x-minor (breaking-allowed) release and skips every breaking lint (`0 checks: 0 pass, 254 skip`,
  exit 0; the script header documents it). Keep `--release-type patch` and enumerate each break.
- **Breaks the tool cannot see.** `sqlx` (`SqliteContentRepository::from_pool(SqlitePool)`), `rmcp`
  (`InitializeResult`), `utoipa` (`OpenApi`) and `chrono` types appear in public signatures; a dependency major
  bump is a consumer break that no gate reports. Each needs a manual MIGRATION.md row. The raised MSRV is a
  consumer-visible break too.
- A baseline of 0.11.1 requires every crate to be published at 0.11.1 (they are: 12/12).

**Phase to address:** the opening gate-repair phase (R-35, R-36, re-pin sequence), then the provider phase for the
z.ai break, then the release phase for retirement.

### Pitfall 10: OpenAI Responses API - the wire differs in ways the Chat Completions adapter's assumptions do not survive [facts MED; marked LOW where only recalled]

`platform.openai.com` was unreachable. Verified from the OpenAI OpenAPI snapshot on GitHub (older than today's
models, so treat absent fields as unknown rather than absent): `store` defaults to `true`; `max_output_tokens`
"includes visible output tokens and reasoning tokens"; usage is `input_tokens`, `input_tokens_details.cached_tokens`,
`output_tokens`, `output_tokens_details.reasoning_tokens`, `total_tokens`; `previous_response_id` and `instructions`
semantics ("instructions from a previous response will not be carried over"); the streaming type list has
`response.created/in_progress/completed/failed/incomplete`, `response.output_item.added/done`,
`response.output_text.delta/done`, `response.function_call_arguments.delta/done`, `response.reasoning_summary_*`
and `response.refusal.*`, and no `[DONE]` sentinel.

**What goes wrong, in order of money at risk:**
1. **A retried pro call is a second invoice.** Pro models run for minutes. A client read-timeout on a
   non-streaming call is classified transient by the Aegis taxonomy and retried while OpenAI may have finished
   and billed the first attempt. The ledger is idempotent by `request.key` (D-06), but a retry is a new call with
   a new key, so Treasurer double-charges and the allowance drains. Decide per-model timeouts and a
   no-retry-on-timeout rule for the pro wire; `background` mode with polling by response id [LOW, recalled] is the
   documented answer to long pro calls and needs its own probe. Do not assume an idempotency-key header is
   honoured [LOW].
2. **Usage lost on the terminal event.** Usage arrives on the terminal event. `response.incomplete` (budget hit)
   and `response.failed` are terminal states that can still be billed; only treating `response.completed` as
   terminal under-settles exactly the long, truncated, expensive runs. Reuse `usage_reconcile.rs`
   (`USAGE_UNRECONCILED_METADATA_KEY`) and treat EOF without a terminal event as an error, never success.
3. **Reasoning tokens counted twice.** `output_tokens` includes reasoning tokens
   (`output_tokens_details.reasoning_tokens`); mapping `reasoning_tokens` as an additive field double-prices them
   in the six-field `TokenUsage`. Copy the Chat Completions `map_usage` reconciliation (`openai/adapter.rs:973`)
   and pin it with a vendor-total check.
4. **Pro models unpriced.** The price table is operator-supplied, nothing is bundled, and an unpriced reachable
   model only draws a boot/admission warning (v0.11.1 B4; todo `pricing-coverage-check-at-graph-registration`).
   The pro tier is the most expensive thing Paladin will ever call. Land the pricing check, or fail closed for
   the four pro ids, in the same plan that makes them reachable.
5. **`store` defaults to true.** Every prompt is retained server-side unless the request says `store: false`.
   Send it explicitly for every call. Paladin's loop is client-state (Garrison, Waypoint, fork-as-resume), so do
   not use `previous_response_id`: server-side conversation state breaks replay and fork. With `store: false`,
   multi-turn tool loops on reasoning models need the reasoning items round-tripped, which in turn needs
   `include: ["reasoning.encrypted_content"]` and re-sending the items [LOW, recalled; the snapshot's `include`
   enum predates it]. Probe it; the symptom of getting it wrong is a vendor 400 on the second tool turn.
6. **Parser reuse.** `sse.rs` and the adapter's chunk handling assume `data: {choices[...]}` frames and a
   `[DONE]` terminator. Responses frames are typed by a `type` field; a shared parser that waits for `[DONE]`
   hangs or ends silently on EOF. Text lives in `output[].content[].text` (`output_text`), refusals in a
   separate content type, reasoning in separate `reasoning` items; `choices[0].message.content` does not exist.
7. **Request shape.** `max_completion_tokens` becomes `max_output_tokens`, `reasoning_effort` becomes
   `reasoning: {effort}`, system becomes `instructions`, tools are a flat `function` shape with `call_id`
   round-trips, and sampling parameters pro/reasoning models refuse must stay governed by the exact-or-refuse
   rule (ADR-0062). Do not widen what the profile admits from memory; seed only from a committed, scrubbed probe
   (ADR-0061).
8. **Probe first.** v0.11.0 lesson 1: three of four Phase 50 defects were remembered vendor defaults that had
   changed, found by a probe that ran as plan 17 of 18. The first plan is the dated probe of the four pro ids
   on the operator's key (`live_vendor_smoke --probe` extended to the Responses wire), with a spend ceiling
   because pro calls are costly. The same applies to the z.ai block: the live smoke needs a human-supplied
   `ZAI_API_KEY`, so it is a named `human_needed` item, and until seeded "every z.ai model is unprofiled and
   explicit reasoning effort is refused" (todo), so do not mark z.ai complete on the config block alone.

**Phase to address:** a provider phase whose first plan is the probe; the wire change goes behind the existing
`LlmPort` with a per-model registry flag, so consumers see no API change.

### Pitfall 11: Fixing at-least-once outcome loss without introducing double settlement [HIGH on the defect, MED on the fix]

**The defect (`src/application/services/run/worker.rs`, the completion block near line 1800 and `persist_failure` near line 2090):** the worker
writes `update_status(Running -> Completed)` and then `record_outcome`. If the second write fails, the run is
`nack`ed with a delay and redelivered, but the row is already `Completed`, so the redelivered run cannot be
re-claimed and the output is lost; the status-first order is unchanged per the re-proof in the todo.

**The obvious fixes are traps:**
- **Reverse the order** (outcome first, then status). Now the status write can fail, the run is redelivered
  still `Running`, and the worker re-executes the agent: a second LLM spend and a second Treasurer settlement
  for the same logical run. Settlement is idempotent by key, but a re-execution generates new calls with new keys,
  so the store cannot dedupe it. At-least-once delivery plus non-idempotent side effects is the whole problem.
- **Retry the second write in a loop.** Masks a persistent failure and holds the lease; the lease heartbeat can
  expire and another worker takes the run.
- **Ack anyway.** Loses the retry signal and leaves a terminal row with no outcome, which is today's defect with
  the nack removed.

**Prevent:** make status and outcome one atomic repository operation (a single transaction in SQLite and Postgres,
one compare-and-set in the in-memory adapter), so there is no intermediate state to redeliver into. That is a
change to `RunRepositoryPort` (14-clause contract suite, three adapters): add the clause to the suite first (red
on all three), then the method. A new required trait method is a semver break for downstream implementers; a
default method defeats the atomicity guarantee. Decide which, record it in MIGRATION.md with the allowlist entry
(Pitfall 9). Then make redelivery idempotent: a redelivered run found already terminal is acked without re-execution
and without a second webhook enqueue. Handle legacy rows already `Completed` with no outcome (written by v0.11.x):
a repair path or an explicit "outcome unavailable" terminal reading, not a crash. Test with a fault-injecting
repository that fails the Nth write for every N, and assert (a) at most one agent execution, (b) at most one
ledger settlement, (c) exactly one webhook per terminal state, (d) the outcome is present.

**Related defects in the same area:**
- `AdmissionSettlement::drop` (`submission.rs:219-262`) spawns a task that reads the run row; if the dropped
  future's persist is still in flight, the row does not exist yet, so the guard `abandon`s (refunds) an admission
  for a run that then commits: a free run and a lost notice. Reading the row from `Drop` cannot be made correct.
  Move the persist-and-enqueue into a spawned, cancellation-safe task that settles the admission itself, and keep
  `Drop` as a last-resort log.
- The fence-marker TTL clamp (`redis_fence.rs:45-64`) is documented as accepted by ADR-0058 (g); the todo says "no
  change if ADR-0058 holds". The pitfall is "fixing" it by removing the clamp (unbounded Redis markers) or raising
  it without re-reading the ADR. Decide against the ADR, with the deterministic-node condition the todo names.
- The two timing-racy cancel tests (`cancel_tests.rs:308,366`) and the treasury flake (F-58-03): the todo's own
  fix is a gate the test holds, with the D-09 rule of no fixed sleeps. Widening a timeout or adding a sleep is the
  wrong fix. Prove by running the de-flaked test 20 times in a full-binary run (the v0.11.1 evidence shape).
  `#[serial]` does not protect against concurrent env readers under edition 2024 (todo R-50); a new test that sets
  `ORT_DISABLE_TELEMETRY`-style variables needs its own test binary.

**Phase to address:** a durable-runtime correctness phase, independent of the dependency work; can run in parallel
with it. Its contract-suite plan comes first.

## Moderate Pitfalls

### Pitfall 12: The milestone's first phase is already full [HIGH]

33 of the 45 pending todos are addressed to "v0.12.0 Phase 1" with one recheck date (2026-11-09, already past).
The v0.11.1 retrospective's lesson 3 says the recheck date should be a phase and the next roadmap must honour the
register first. Splitting the todos by theme (gate-script false passes; credential and config hygiene; docs and
first-run; model-id sweep) across several phases is the answer; one hygiene phase of 33 items repeats v0.11.1's
Phase 57 (16 plans, five gap-closure). Do a short triage between plan and execute (lesson 4), not after.
Two of the todos change the semantics of the repair work above and must be sequenced with it:
`migration-allowlist-check-passes-on-missing-heading` and `crate-wide-allow-mirror-blind-spots` (Pitfall 9),
`repin-semver-baseline` (Pitfall 9), and `osv-scanner-alerts-23-25` (Pitfall 5).

### Pitfall 13: Behaviour-change fixes written as hygiene [MED]

`empty-treasurer-webhook-secret-env-wipes-yaml-secret`, `refuse-placeholder-in-treasurer-webhook-secret` and
`worker-pods-mount-full-config-with-admin-keys` change what boots or what is refused for operators. The v0.11.1
retro shows the first-log-line credential probe and the tracked-tree key-shape scan were never added to
`check-gates`; add them before more credential-handling code lands (lesson 2). Each refuse-at-boot change needs an
operator-facing MIGRATION.md note, and a test on the published-crate first-run walk, not only in-tree.

### Pitfall 14: Rehearsal budget and the "one tag, 12/12" record [HIGH]

v0.10.0 published 3 of 12 crates because the local dry run resolved siblings from the workspace overlay (lesson 1);
v0.11.0 and v0.11.1 published 12/12 after the blockers were reproduced offline first (lesson 5). This release
changes the MSRV, adds prerelease optional dependencies, renames a required check and breaks a public struct. Do
the same: reproduce the release blockers offline in the release phase's first plan (MSRV job, Docker builds,
semver with the new allow entries, `check-publish-order`, release-body fit), then a `v0.12.0-rc.N` rehearsal tag,
then the real tag. Merge, tag, ruleset edits and sign-off ticks stay the maintainer's.

### Pitfall 15: Scope creep from the "while we're in there" dependency upgrades [MED]

`serde_yaml`/`unsafe-libyaml` (53 call sites, 15 files), `dotenv`, `rust-s3`'s `quick-xml`, `lopdf`: all have
rows that lapse on 2026-12-31 and none belongs to this milestone's named scope. Re-date them with a reason; do not
let an MSRV bump or a lock regeneration tempt a drive-by migration.

## Minor Pitfalls

- **Docs and `Cargo.toml` prose that names versions** ("`sqlx 0.8`" in `paladin-storage/Cargo.toml:24`, `rmcp 2.1.0`
  comments at `Cargo.toml:133`, the CI comment at `ci.yml:343`, MIGRATION.md section 9.3): update the comments the
  migrations falsify, or the next reader trusts a stale rationale (the v0.8.0 "record's account of itself drifts").
- **`schemars = "1.2"` is kept "the same minor as rmcp resolves"** (`Cargo.toml:131-137`, `paladin-battalion`,
  `paladin-eval`). rmcp 3 requires `schemars ^1.0`; confirm the lock still shows exactly two schemars versions.
- **Snapshot/golden files edited to go green.** `openapi.json`, `api_surface_current.txt`, `.project/current-exports.txt`
  and the Mermaid/DOT export goldens are blessed by a make target. Every regeneration in this milestone needs the
  diff read in the plan summary.
- **`cargo audit` warnings that are not failures** (`event-listener`, `rustix`, `scc`) are easy to misread as
  cleared; read `make audit` output rather than the exit code.
- **docs.rs** has no `[package.metadata.docs.rs]`, so `local::embedding` is invisible on docs.rs. Acceptable;
  do not enable `all-features` there without confirming the build completes offline.

## Technical Debt Patterns

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Hold MSRV at 1.88 and stay on sqlx 0.8 with the exceptions | No consumer-facing break | RUSTSEC-2026-0459 stays; required checks stay on interim rows past review date | Never past this milestone: the todo makes the exceptions interim |
| `#[allow(deprecated)]` on rmcp `ClientInfo`/`ServerInfo` | Green clippy now | Silent breakage at the next rmcp major; repo removed its crate-wide allows in v0.11.1 | Never |
| Enable `auth` or a custom `StreamableHttpClient` "temporarily" | Local test server works | Re-opens RUSTSEC-2026-0457/-0462 | Never without a size-cap and resolved-address policy test |
| `UPDATE_OPENAPI=1` to make the spec test pass | Fast green | Blesses unreviewed drift; the release recipe does this automatically | Only with the diff classified in the plan summary |
| Loosen or regenerate `openapi-v0.9.0.json` | Green golden | Loses the SHIP-02 guarantee for v0.9 clients | Never; add a named, documented strip instead |
| Crate-wide semver `allow` kept after the release | No re-work | Blanket suppression for a whole crate across later milestones | Only until the post-tag re-pin |
| Exact-pinned prerelease deps in a published crate | Reproducible build | Downstream resolution conflicts, stale quickly (7.1.0 vs 7.8.0) | Only behind an off-by-default feature with the pin rationale recorded (the MSRV reason may disappear) |
| Reorder the worker's two writes | One-line change | Re-execution and double Treasurer settlement | Never; make it atomic |
| Re-home a todo again to "v0.13.0" | Milestone closes | Third re-home of the same item (the Codecov upload and section-11 boxes are already at their third close) | Only with a named owner, basis and a phase, not a date |

## Integration Gotchas

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| rmcp Streamable HTTP | Replace the client to add policy; treat 16 MiB as configurable | Keep rmcp's client; if replaced, re-implement the 16 MiB / 64 KiB caps and test with a never-ending body |
| rmcp errors | Map `ServiceError` by `to_string()` and substring match | Match typed variants; redact then bound before embedding text |
| rmcp test server | Edit assertions until the fixtures pass under the new protocol revision | Re-prove each failure fixture red then green; check `legacy_session_mode` semantics |
| sqlx features | Keep `runtime-tokio-rustls`; take the `sqlite` meta-feature | `runtime-tokio` + `tls-rustls-ring`; `sqlite-bundled` explicitly; decide `mysql-rsa` on purpose |
| sqlx lockfile | Assume the bump moves `libsqlite3-sys` | `cargo update -p libsqlite3-sys`, assert >= 0.39.0, add a floor |
| sqlx tooling | `cargo install --locked sqlx-cli` in devcontainers | Install without `--locked` or pin an sqlx-cli release that builds; the Dockerfiles need rustc >= 1.94 |
| utoipa | Regenerate the committed spec and move on | Classify each hunk against the 6.0.0 changelog; keep the v0.9 golden frozen |
| utoipa / swagger-ui | Bump one crate | `utoipa` 6, `utoipa-axum` 0.3, `utoipa-swagger-ui` 10 together; verify locked `zip` >= 9.0.5 |
| `ort` load-dynamic | Rely on CI as proof the adapter loads | CI proves compile + mock seam only; real run is a human-needed UAT with a measured runtime hash |
| `cargo-semver-checks` | Flip to `--release-type major` or an inferred type | Stay at `patch`, one allowlist entry per crate and lint, mirrored in MIGRATION.md |
| GitHub rulesets | Rename a required job in the same PR | Maintainer adds the new context, then the job is renamed, then the old context is removed |
| OpenAI Responses | Reuse the Chat Completions stream parser and retry predicates | Typed-event parser; terminal-event usage on completed/incomplete/failed; no retry-on-timeout for pro |
| z.ai | Declare done when `llm.zai` parses | Live smoke on a real key, seeded registry, docs tables, `provider_swap_matrix` row |

## Performance Traps

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| Local embedder serialised behind one `Mutex` on `spawn_blocking` | Blocking-pool threads parked, tail latency on embedding bursts | Bounded semaphore in front, or a small worker pool of sessions | A few concurrent embedding callers |
| Local embedder load holds model bytes plus the runtime copy | Pod OOM or slow start | Measure peak RSS at load; size the pod limit | Startup budget (30 s) and small memory limits |
| `sqlite-unlock-notify` enabled by the `sqlite` meta-feature | Different lock-wait behaviour under writer contention | Select `sqlite-bundled` only; run the SQLite contract suites with concurrent writers | Concurrent SQLite stores (Waypoint, Run, Treasury) |
| 16 MiB rmcp JSON cap | Large tool results become errors | Document; page or summarise in the tool server | Tool outputs above 16 MiB |
| Pro-tier synchronous calls | Client timeouts and retries billed twice | Per-model timeouts, no retry on timeout, consider background mode | Any pro call longer than the request timeout |
| `--all-features` CI legs with 27 more packages and a C build (`onig_sys`) | Disk exhaustion, long builds (recurring in three milestones) | Keep it out of `full`; cache; budget CI-attributed full-suite runs | Sandbox disk and CI minutes |

## Security Mistakes

| Mistake | Risk | Prevention |
|---------|------|------------|
| Enabling rmcp `auth` and using `new_allowing_private_addresses` or `new_with_oauth_http_client` | RUSTSEC-2026-0457 SSRF returns | Keep `auth` off; if ever on, use the resolving constructor and test the policy |
| Letting a run, tenant or model output name an MCP URL | Unbounded-body DoS and SSRF with operator-trust assumptions gone | Operator-config only; a test that no web DTO carries an MCP URL |
| Custom headers followed through a redirect | Credential forwarded to another origin | No-redirect policy or a wiremock test per `security.instructions.md` |
| rmcp error text (up to 64 KiB of server body) embedded unredacted | Secret or hostile text in logs and run errors | `redact_secret_patterns` then `bounded_excerpt` before embedding |
| Hash-then-`dlopen` of the ONNX Runtime library | Check-then-load window on a writable directory | Document directory ownership/permissions; consider loading from an fd or a root-owned path; name it in the manual review |
| `ORT_DISABLE_TELEMETRY` not set | Vendor telemetry from an "offline" embedder | The adapter refuses; put the variable in manifests and docs |
| Responses `store: true` by default | Prompts retained at the vendor | Send `store: false` explicitly; test the request body |
| Interim exception rows surviving past the fix | Governance theatre; a suppression masking a regression | Remove with the lock change; guard checks locked version |
| zip < 9.0.5 locked via a conservative update | RUSTSEC-2026-0548 remains (build time) | Assert locked version |

## UX Pitfalls

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| Raising MSRV with no notice | Consumers' builds fail with a rustc error | MIGRATION.md row, CHANGELOG entry, README and docs literals updated together |
| `llm.zai` accepted but unprofiled | Effort and params refused with unclear cause | Refusals name the YAML key that unlocks them (existing pattern); seed before announcing |
| `local-embeddings` refusing on non-Linux or when telemetry is not disabled | Opaque load failure | Name the platform limit and `ORT_DISABLE_TELEMETRY` in the error and docs |
| Upgrading consumers that construct `LlmConfig` literally | Compile error | Say so first in MIGRATION.md; offer `..LlmConfig::default()` as the migration |
| MySQL users losing `caching_sha2_password` over plain TCP | Connection failures after upgrade | Call out the `mysql-rsa` decision in MIGRATION.md |

## "Looks Done But Isn't" Checklist

- [ ] **rmcp upgraded:** `cargo tree -e features -i rmcp --all-features` shows no `auth`; a test proves a never-ending
  JSON body fails bounded; error text is redacted; no `#[allow(deprecated)]`; both rmcp rows gone from all three files.
- [ ] **sqlx upgraded:** `cargo tree -i libsqlite3-sys` is >= 0.39.0; `msrv` and all three Dockerfiles use >= 1.94; devcontainer
  `sqlx-cli` install works; a 0.8-era DB file migrates; `rsa` row removed or `mysql-rsa` decision recorded.
- [ ] **utoipa upgraded:** `openapi.json` diff classified and committed in the migration PR; v0.9 golden fixture
  byte-identical; SDK-smoke job green; locked `zip` >= 9.0.5; `paste` row removed with the six `zip` rows.
- [ ] **chrono dispositioned:** exception row re-dated with a concrete trigger; no migration started; `chrono-tz`
  decision recorded separately.
- [ ] **Exceptions:** `make security`, `make check-advisory-register` green with zero interim rows; no row's
  `review_date` earlier than the release date without a recorded reason.
- [ ] **PR #68 incorporated:** rebased on current `main`; `Cargo.lock` regenerated, not merged; sibling path-dependency
  versions are 0.11.1/0.12.0; doc bar (`-D warnings --all-features`) clean; `check-publish-order` green; the claim
  "real ONNX path verified" is backed by a recorded human run, not CI.
- [ ] **z.ai / `LlmConfig`:** allowlist entry exists for both `paladin-llm` and `paladin-ai`; the allowlist gate was proven red on
  a missing heading before use; MIGRATION.md section 12 row present; swap-matrix and roundtrip fixtures include z.ai; live
  smoke evidence committed.
- [ ] **Responses API:** probe transcript committed first; usage settled on completed, incomplete and failed; no retry on a
  pro timeout; `store:false` asserted in the request body; pro ids priced or refused.
- [ ] **Outcome-loss fix:** contract-suite clause red on all three adapters first; fault injection at every write; at most one
  execution and one settlement under redelivery; legacy terminal-without-outcome rows handled.
- [ ] **Release:** semver baseline re-pinned with the ruleset change done by the maintainer; rc rehearsal recorded; 12/12
  crates read back from the registry, not from the workflow log.

## Recovery Strategies

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| MSRV bump discovered after merge | MEDIUM | Revert docs/CI literals in one commit; if consumers are broken, publish a patch with the corrected declared `rust-version` and a MIGRATION note |
| Vulnerable `libsqlite3-sys` left in lock | LOW | `cargo update -p libsqlite3-sys`, delete the row, re-run `make security` |
| Stale exception rows failing the register guard | LOW | Remove the rows named by the guard output in all three files |
| Drifted `openapi.json` blessed at release | MEDIUM | Diff against the pre-migration spec from git, classify, re-release a patch spec; regenerate SDKs |
| Required context renamed without the ruleset | LOW-MEDIUM | Maintainer restores the old context name in the job or edits the ruleset; nothing else merges meanwhile |
| Double settlement from a bad redelivery fix | HIGH | Identify duplicated keys in the ledger by run id and attempt; credit via the Treasurer; ship the atomic completion patch |
| Pro call double-billed by retry | HIGH (money) | Disable the pro wire via registry flag; reconcile against vendor usage |
| `local-embeddings` breaking a consumer's resolution | LOW | Loosen the exact pins in a patch once the MSRV allows a newer `fastembed` |
| Publish stalls mid-workspace | HIGH | v0.10.0 playbook: `scripts/publish-crates.sh` is idempotent by registry state; fix forward with a patch version |

## Pitfall-to-Phase Mapping

Suggested kinds of phase (the roadmapper decides numbering; new phases start at Phase 59):

| Pitfall | Prevention Phase (kind) | Verification |
|---------|------------------------|--------------|
| 1 MSRV 1.94 | Opening decision + gate-edit phase, before sqlx | `msrv` job named and pinned at 1.94; Docker Build green; all literals updated |
| 2 libsqlite3-sys range | sqlx migration | `cargo tree -i libsqlite3-sys` >= 0.39.0; row deleted; floor in place |
| 3 sqlx features | sqlx migration | Contract suites on SQLite and Postgres unchanged; 0.8-era DB migrates; devcontainer builds |
| 4 rmcp | rmcp migration (first in milestone) | Size-cap test; redirect test; no `auth`; typed error mapping; clippy clean |
| 5 Exceptions | each dependency phase + register-guard repair up front | Zero interim rows; guard checks locked version and expiry |
| 6 chrono | Opening decision (ADR) | Exception re-dated; no migration plan exists |
| 7 utoipa | utoipa migration, after sqlx | Classified spec diff; v0.9 golden untouched; SDK smoke green |
| 8 PR #68 | Embeddings phase, after the three majors | Rebased lock; `--all-features` doc/clippy bars; human-run real-weights evidence; publish-order green |
| 9 Semver break and re-pin | Gate-repair (first), provider phase (the break), release phase (retire allow, re-pin) | Allowlist gate proven red on missing heading; `semver` job at the new baseline; maintainer ruleset edit recorded |
| 10 Responses and z.ai | Provider phase, probe as plan 1 | Committed transcripts; drift tests; usage settled on all terminal events |
| 11 Outcome loss, admission refund, fence TTL, races | Durable-runtime correctness phase (parallel to dependency work) | Fault-injection at every write; 20 full-binary runs of the de-flaked tests |
| 12-13 Hygiene tail | Two or three themed hygiene phases | Register verifier derives ids from sources; each todo fixed, waived or re-homed with a phase |
| 14 Release | Final release phase | rc rehearsal; offline reproduction of blockers; registry read-back 12/12 |

**Ordering rationale (from the dependencies above):** decisions and gate repair first (MSRV, chrono, register
guard, R-35/R-36, re-pin sequencing); then rmcp (live exposure, MSRV-neutral); then sqlx (needs the MSRV decision);
then utoipa; then the PR #68 rebase on the settled lockfile; the provider and durable-runtime phases are
independent of the dependency chain and can run alongside it; release last.

**Research flags for phases:**
- sqlx migration: needs a measurement plan (0.8-to-0.9 database upgrade-in-place, MySQL RSA decision).
- utoipa migration: needs the measured spec diff before planning edits.
- Responses API and z.ai: need a live probe first (human-supplied keys, spend ceiling).
- Embeddings: needs a human-run real-weights verification and a platform-scope decision.
- rmcp: standard migration once the checks above are in the plan; redirect behaviour needs a test, not research.
- Durable-runtime fixes: standard patterns (atomic write, idempotent redelivery); the contract-suite change is the design work.

## Sources

Primary, read in this session:
- crates.io API (HIGH): `sqlx` 0.9.1 (`rust_version 1.94.0`, feature map, `sqlx-sqlite` dependency `libsqlite3-sys >=0.30.1, <0.41.0`,
  `sqlx-mysql` optional `rsa ^0.10.0-rc.18`); `rmcp` versions 3.9.0 to 3.12.0 (all `rust_version 1.88`, deps, 3.12.0 `chrono` feature);
  `utoipa` 6.0.0, `utoipa-axum` 0.3.0, `utoipa-swagger-ui` 10.0.2 (`zip ^9.0` build, `utoipa ^6.0.0`); `zip` versions (9.8.0+ declare 1.89);
  `ort` rc.13/rc.14/rc.15 (rc.14+ declare 1.92); `fastembed` 7.1.0 (`ort =2.0.0-rc.13`) and 7.8.0.
- `github.com/launchbadge/sqlx` CHANGELOG (HIGH): 0.9.0 (2026-05-06) and 0.9.1 (2026-11-17) entries cited above (first 100,000 characters read).
- `github.com/modelcontextprotocol/rust-sdk` `crates/rmcp/CHANGELOG.md` (HIGH): 3.0.0-beta.1 through 3.12.0.
- `github.com/juhaku/utoipa` `utoipa`, `utoipa-gen`, `utoipa-axum` CHANGELOGs and `utoipa/src/openapi.rs` (HIGH).
- RustSec advisory-db clone (HIGH): RUSTSEC-2026-0457, -0461, -0462, -0189 (rmcp); -0459 (libsqlite3-sys); -0545, -0546, -0547, -0548 (zip);
  -0543 (chrono), -0555 (chrono-tz). `rustsec.org` itself was unreachable.
- OpenAI OpenAPI snapshot, `github.com/openai/openai-openapi` `manual_spec` (MEDIUM: version 2.3.0, predates current models).
- `gh api repos/DF3NDR/paladin-dev-env/pulls/68` and `git show FETCH_HEAD:<path>` for the PR (no checkout, no merge).

Repository files cited: `.planning/RETROSPECTIVE.md`, `.planning/todos/pending/2026-11-18-security-advisory-upgrade.md`,
`SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml`, `.cargo/semver-checks-allowlist.toml`, `scripts/check-semver.sh`,
`scripts/check-migration-allowlist.sh`, `scripts/check-advisory-register.sh`, `scripts/extract-public-api.sh`, `Cargo.toml`, `Cargo.lock`,
`Makefile`, `.github/workflows/ci.yml`, `.github/rulesets/protect-main-branch.json`, `Dockerfile*`, `.devcontainer/Dockerfile*`,
`src/infrastructure/adapters/arsenal/mcp_protocol.rs`, `tests/integration/mcp_streamable_http_test.rs`,
`crates/paladin-web/src/openapi.rs`, `crates/paladin-web/tests/openapi_golden_v0_9.rs`,
`src/application/services/run/worker.rs`, `src/application/services/run/submission.rs`,
`crates/paladin-llm/src/openai/adapter.rs`, `crates/paladin-llm/src/config/llm.rs`, and the todos named inline.

Not reachable (claims marked LOW or MED accordingly): `platform.openai.com` (Responses guides and API reference), `rustsec.org`.
Not run: any build, test, `cargo audit`, `cargo deny` or `cargo semver-checks` (none installed; no build was attempted), so every
"will fail" above is derived from manifests, locks and changelogs, not observed.

---
*Pitfalls research for: v0.12.0 Hardening, Provider Completion and Local Embeddings*
*Researched: 2026-12-02*
