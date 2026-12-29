# Changelog

All notable changes to `paladin-storage` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project follows lockstep workspace versioning.

## [Unreleased]

### Security

- `s3_error_code` (behind the `s3` feature) reports the S3 `<Code>` only when the whole token matches
  `[A-Za-z][A-Za-z0-9_.-]*`, is at most 64 bytes and is not shaped like an access-key id; any other
  server text now reads `unknown` in errors, logs and health output instead of being cut to 64
  characters. Real codes such as `AccessDenied`, `NoSuchKey` and `SlowDown` are unchanged (HYG-05).

### Added

- `InMemoryRunRepository`, `SqliteRunRepository` and `PostgresRunRepository` implement
  `RunRepositoryPort::transition_with_outcome` as one compare-and-set step: a single `UPDATE`
  statement whose `WHERE` carries the run id and the expected status in the SQL adapters, one
  write-lock section in memory. The shared contract suite gains seven clauses that all three
  adapters run (FIXES-07, MIGRATION 12.2).

### Changed

- sqlx moves from 0.8.6 to 0.9.1 with `runtime-tokio`, `tls-rustls-ring-webpki`, `sqlite-bundled` and
  `sqlite-unlock-notify`; the MSRV is 1.94 (SEC-10, SEC-11, MIGRATION 12.3).
- The `sqlite`, `mysql` and `postgres` features declare `libsqlite3-sys >= 0.39.0` (RUSTSEC-2026-0459),
  and the workspace bans older versions (SEC-11, MIGRATION 12.3).
- `SqliteStore::from_pool` takes sqlx 0.9's `SqlitePool` and `MySqlContentRepository::from_pool` takes its
  `MySqlPool`; a pool built with sqlx 0.8 no longer type-checks. Breaking; see MIGRATION 12.2 (SEC-11).
- With the MySQL RSA backend off, an account on `caching_sha2_password` or `sha256_password` must connect
  over TLS. Use `ssl-mode=verify_identity` (or `verify_ca` with `ssl-ca`): `required` and `preferred`
  encrypt but accept any server certificate, so they do not protect the password from an active
  man-in-the-middle. See the README section "MySQL connections and TLS" and MIGRATION 12.1 `M-B-60`
  (SEC-11).
- SQLite databases created on sqlx 0.8.6 open unchanged under 0.9 through every SQLite store; no schema
  change and no operator step (MIGRATION 12.4, SEC-12).

### Removed

- The `ContentListRepository` impls on `SqliteStore` (feature `sqlite`) and `MySqlContentRepository`
  (feature `mysql`), with their typed refusals (ADR-0067, D-10). No schema change: the
  `content_lists` and `content_list_items` tables are still created and stay empty, and `from_pool`
  is unchanged. Breaking; see MIGRATION 12.2 (ENTITY-08)

## [0.11.1] - 2026-11-06

### Added

- `InMemoryRunRepository`, `SqliteRunRepository` and `PostgresRunRepository` override
  `RunRepositoryPort::owner_run_for_thread` with a single-row read: the SQL adapters run one
  `ORDER BY (tenant_id IS NULL), submitted_at, run_id LIMIT 1` statement, so a corrupt or
  newer-schema run row that is not the thread's owner no longer fails the lookup (WINDOWS rows 86
  and 87, Phase 57 D-01/D-02). The shared contract suite gains five `owner_run_for_thread_*`
  clauses that all three adapters run.

### Changed

- Every `ContentListRepository` method on `SqliteStore` (feature `sqlite`) and `MySqlContentRepository` (feature `mysql`) now returns `Err(RepositoryError::QueryError("ContentListRepository::<method> is unfinished for the <backend> backend: content lists are not persisted"))` instead of panicking the calling thread. Neither backend persists content lists; a caller that used these methods must handle the `Err` (`MIGRATION.md` section 11.1 `M-B-30`; FIXES-01, Phase 55).

### Fixed

- `MinioAdapter::list_files` (feature `s3`) no longer sends `ListOptions.limit` as the S3 delimiter. It is the page size now: with a `limit` or a `continuation_token` the adapter fetches one page, returns at most `limit` files, and reports `has_more` and `continuation_token` from the store; with neither it lists every page. Keys that contain the limit's digits are no longer dropped from a listing, and `health_check` lists with `max-keys` 1 (45-REVIEW CR-01, WINDOWS row 90, Phase 57 plan 57-06; `MIGRATION.md` section 11.1 `M-B-40`).

- With the `redis-cache` adapter, the node-cache fence marker now lives `clamp(2 x entry ttl, 5 min, 30 min)` (it was at least one hour and unbounded above), so it can no longer outlive the Redis Cadence's fencing counter and refuse every valid `put_fenced` write of a later lock epoch. A late duplicate write of the same node result is accepted once the marker has expired (43-REVIEW WR-01, WINDOWS row 100, Phase 57 plan 57-16; `MIGRATION.md` section 11.1 `M-B-47`). Both fence TTL rules now live in one crate-private module; no public item changes.

### Security

- Every S3 error the adapter raises now carries only the HTTP status and the S3 `<Code>` (for example `HTTP 403 SignatureDoesNotMatch`), or a fixed label for a non-HTTP failure. Before, the raw response body, which can echo the access-key id and request detail, was embedded in `FileStorageError` text (45-REVIEW WR-02, WINDOWS row 91, Phase 57 plan 57-06).

- `RedisQueueConfig.redis_password` (feature `redis-queue`), `RedisNodeCacheConfig.redis_password` (feature `redis-cache`), `MinioConfig.access_key` and `MinioConfig.secret_key` (feature `s3`) are no longer serialised (`#[serde(skip_serializing)]`; loading is unchanged, so `MinioConfig` still requires both keys and the Redis passwords stay optional), and `RedisQueueConfig` and `MinioConfig` now print `<redacted>` for each set secret in `Debug`, where v0.11.0 derived `Debug` and printed them. No field, type or signature changes (`MIGRATION.md` section 11.1 `M-B-51` and `M-B-52`; 56-REVIEW WR-09 and DF-07 classes, Phase 58 plan 58-16).

### Documentation

- `upload_part`, `complete_multipart_upload` and `abort_multipart_upload` no longer claim `rust-s3` aborts a rejected multipart upload. It does not (its `fail-on-err` default returns the error first), so the caller must call `abort_multipart_upload` to release the stored parts (45-REVIEW WR-01, WINDOWS row 92, Phase 57 plan 57-06).

## [0.11.0] - 2026-10-26

### Fixed

- The SQLite and PostgreSQL run repositories read a `runs.halt_reason` that does not decode into a
  `HaltReason` (a variant a newer binary wrote, or a corrupt row) as `None` and log the run id at
  `error`, instead of failing `get`, `list` and the SSE degraded poller for the whole page. The
  write side is unchanged and stays strict (Phase 42 review IN-6). Adds a `log` dependency.

- `MinioAdapter` bucket bootstrap is path-style (`Bucket::create_with_path_style`), so a missing
  bucket is created on RustFS and on MinIO without domain configuration; virtual-hosted creation
  was rejected by both (STORE-01, STORE-02).
- `MinioAdapter::copy_file` no longer double-prefixes the bucket in the copy source, which made
  every copy answer `NoSuchKey` on a real S3 endpoint (STORE-02).

### Added

- Phase 43 (rate pacing, the Cadence; PACE-03..PACE-05; ADR-0058): the `cadence` module with
  `InMemoryCadence` (bounded to `DEFAULT_KEY_CAPACITY` keys, `with_capacity`, `with_multiplier`), the
  `ResilientCadence` composite (serves from a shared backend, degrades to an in-process fallback
  with a stricter multiplier on the first error, never returns `Err`, warns once per outage) and a
  shared `contract_tests` suite every adapter must pass. `RedisCadence` and `RedisCadenceConfig`
  (behind the new `redis-cadence` feature, which shares the optional `redis` dependency and is in
  neither `default` nor `full`) share pacing state across a worker fleet through atomic Lua scripts
  that read the Redis server clock and return relative waits; the connection is lazy with explicit
  timeouts and the URL is redacted in `Debug` and every error. The same adapters implement the
  stampede lock (`try_lock` and `unlock`, with a strictly increasing fencing token), and
  `RedisNodeCache` overrides `NodeCachePort::put_fenced` (behind `redis-cache`) so a write from a
  stale lock holder is ignored. A CI job, `redis-cadence-integration`, runs the live suite.

- `RunTracePort::max_seq` on the in-memory, SQLite and PostgreSQL run-trace stores (an index lookup
  on the `(thread_id, seq)` key), behind a new shared contract clause: a second run that numbers its
  records after the thread's maximum keeps every one of them (Phase 42 review WR-6). No migration.

- Phase 42 (mid-run halt and terminal status, ALLOW-03, PLAT-09; ADR-0057): migration `013`
  (`runs.halt_reason`, nullable, `NULL` for every legacy row) and migration `014`
  (`treasury_notices.notice_kind`, default `'warning'`, with the once-per-window index rebuilt to
  include it), on the SQLite and PostgreSQL backends, with the in-memory, SQLite and PostgreSQL
  run and notice adapters carrying `halt_reason` and the notice kind behind the shared contract
  suites; the webhook adapters accept the `allowance_halted` event kind.

- Phase 41 (allowance admission, ALLOW-01/02/04): `TreasuryLedgerPort::balance` on the in-memory,
  SQLite and PostgreSQL ledgers behind one shared contract suite; the once-per-window
  `TreasuryNoticePort` store (`treasury_notices`, migration `011`) on all three adapters; migration
  `010` (`run_schedules.tenant_id` / `api_key_id`, the schedule creator columns, round-tripped by every
  schedule adapter) and migration `012` (`idx_treasury_ledger_tenant_window`); webhook adapters accept
  the `allowance_warning` event kind.

- `011_create_treasury_notices` migrations (`migrations/{sqlite,postgres}`): the `treasury_notices`
  table with the unique `idx_treasury_notices_once` identity `(scope_kind, tenant_id, api_key_id,
  limit_kind, window_start, ceiling_nanos)`, `api_key_id` `NOT NULL` with `''` for tenant scope and
  the Unix epoch as a lifetime notice's `window_start` (a NULL in a unique key never conflicts), and
  the partial `idx_treasury_notices_run`. The in-memory, SQLite and PostgreSQL treasury adapters
  implement the new `TreasuryNoticePort` (`record` / `notices_for_run` / `discard`) with
  `INSERT ... ON CONFLICT DO NOTHING`; the shared `notice_contract_tests` suite proves first-claim
  wins, tenant-scope and lifetime dedup, re-arm on a raised ceiling, a distinct window, a
  sixteen-way concurrent claim yielding exactly one `Recorded`, per-run read-back and discard
  (ALLOW-04, D-16).
- `012_add_treasury_ledger_tenant_index` migrations: the additive
  `idx_treasury_ledger_tenant_window` index on `treasury_ledger (tenant_id, attributed_at)` for
  tenant-wide allowance balance reads; `007` is untouched.

- `010_add_run_schedule_created_by` migrations (`migrations/{sqlite,postgres}`): nullable
  `run_schedules.tenant_id` / `run_schedules.api_key_id` columns recording the schedule's creating
  principal, plus the PostgreSQL CHECK `run_schedules_created_by_all_or_none`. SQLite numbering
  skips `009` (PostgreSQL-only) and the adapter rejects a half-attributed row on read. The
  in-memory, SQLite and PostgreSQL run schedule repositories round-trip `RunSchedule.created_by`
  and never change it on `update`; the shared schedule contract suite gains
  `created_by_round_trips`, `null_created_by_reads_back_none` and `update_never_changes_created_by`
  (ALLOW-02, D-08).

- The `AdvancedFileStoragePort` multipart trio (`upload_part`, `complete_multipart_upload`,
  `abort_multipart_upload`) is implemented on `MinioAdapter`; the upload id returned by
  `create_multipart_upload` is now an opaque token that callers pass back unchanged
  (STORE-02).

- `treasury` module: `InMemoryTreasuryLedger`, `SqliteTreasuryLedger` (`sqlite` feature) and
  `PostgresTreasuryLedger` (`postgres` feature) — three `TreasuryLedgerPort` adapters passing one
  shared, 21-clause `contract_tests.rs` suite unmodified, including the LEDGR-02 race clause (16
  concurrent reserves against a ceiling of 15) and the LEDGR-03 duplicate-settle idempotency clause
  on every adapter (LEDGR-01, LEDGR-02, LEDGR-03).
- `007_create_treasury_ledger_table` migrations (`migrations/{sqlite,postgres}`): a partial unique
  settlement index on `(run_id, superstep, attempt) WHERE kind = 'settle'`, a scope+window covering
  index, and a `model_breakdown` column folded in Rust so `spend`'s per-model view is identical
  across adapters (LEDGR-01, LEDGR-04).

- `008_add_run_attribution_columns` migrations (`migrations/{sqlite,postgres}`): nullable
  `runs.tenant_id`/`runs.api_key_id` columns plus the non-unique `idx_runs_tenant_submitted` index;
  `RUN_SCHEMA_VERSION` is unchanged and a pre-existing row reads back with no attribution
  (TENANT-02).
- `009_add_run_attribution_check` migration (`migrations/postgres` only): `CHECK ((tenant_id IS NULL)
  = (api_key_id IS NULL))` on `runs`, so the schema itself refuses a half-attributed row. SQLite
  has no counterpart (`ALTER TABLE ... ADD COLUMN` cannot add a cross-column CHECK) and relies on
  the read-time guard in `row_to_run` alone (phase 40 review WR-03).
- The in-memory, SQLite and PostgreSQL run repositories persist and read `Run.submitted_by`, reject
  a half-attributed row, and apply `RunQuery.scope` inside `list` (`WHERE tenant_id = ?`) so a
  tenant-scoped page and its cursor stay a correct keyset walk; the shared run contract suite gains
  the attribution and scoped-list clauses every adapter passes (TENANT-02, PLAT-07).

### Changed

- `redact_connection_url` moved from the Redis run queue to a shared `redis_url` module so the
  queue and the Cadence redact a connection URL identically; the queue's behaviour is unchanged
  (Phase 43 plan 43-07).

## [0.10.1] - 2026-09-21

Patch release carried by the workspace-wide version bump (0.10.0 -> 0.10.1). No source
change in this crate — see the root `CHANGELOG.md`'s `[0.10.1]` section for the two
release-pipeline defects this patch fixes.

## [0.10.0] - 2026-09-18

### Added
- `waypoint` module: `SqliteWaypointStore` and, behind the new `postgres` feature,
  `PostgresWaypointStore` — durable `WaypointPort` backends for the new `WarEngine`/`WarGraph`
  execution path, plus `WaypointRetentionService` (`max_age_days`, `max_waypoints_per_thread`;
  never prunes a thread's latest Waypoint or one with status `AwaitingInput`) (ENG-05, §9.4,
  §9.5).
- `run`, `run_queue`, `cron` modules: SQLite/Postgres run-store repositories, a Redis-backed
  `run_queue` adapter (`redis-queue` feature) and a `tokio-cron-scheduler`-backed `SchedulerPort`
  adapter (`scheduler` feature), landing the `RunStoreConfig`/`RunQueueConfig`/`RunWorkerConfig`
  platform subsystems (PLAT-01…PLAT-06, §9.5).
- `assistant` module: SQLite and Postgres assistant repositories plus an in-memory contract
  suite (PLAT-03).
- `run_schedule` module: run-schedule types, port, migrations, and a three-adapter contract
  suite (`ScheduleServiceOptions`, §9.5).
- `webhook` module: webhook delivery types, port, migrations, three adapters, an SSRF guard
  covering both write-time and send-time checks, HMAC (`X-Paladin-Signature`) signing over the
  exact stored byte buffer, and a no-redirect HTTP client (`WebhooksConfig`, §9.5; see
  `.github/instructions/security.instructions.md` for the SSRF/redirect threat model).
- `run_trace` module: `RunTracePort`, in-memory and SQLite adapters, and a Postgres adapter
  (Tier 2) joined into the retention service (Phase 28 OBS).
- `node_cache` module: a Redis-backed `NodeCachePort` adapter (`redis-cache` feature, shares the
  existing `redis` dependency edge with `redis-queue` — no new crate name) (FT-FR-18…20, D-27).

See root `MIGRATION.md` §9.4 (persistence & schema migrations) and §9.5 (configuration &
environment) for the full list of new tables, migrations, and config surfaces landed above.

## [0.9.0] - 2026-09-01

## [0.8.1-rc.5] - 2026-08-31

## [0.8.1-rc.4] - 2026-08-29

### Added
- Crate-level release artifacts for Epic 4 API stabilization.
- Feature-flag release notes tracking for storage adapters (`sqlite`, `mysql`).

### Changed
- Storage API stability documentation aligned with crate-tier stability expectations.

### Fixed
- Crate metadata and README linkage validated for crates.io release preparation.
