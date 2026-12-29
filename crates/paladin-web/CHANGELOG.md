# Changelog

All notable changes to `paladin-web` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project follows lockstep workspace versioning.

## [Unreleased]

### Added

- `ApiError::models_unpriced(&[String])` (MODEL-04): a `422` with `error.code` `model_unpriced` and `error.details = {"model": <first>, "models": [<all>]}`, no `Retry-After`; `POST /assistants` and `POST /assistants/{id}/versions` answer with it for a workflow assistant that names an unpriced model while an allowance is configured. MIGRATION 12.2 and 12.6.

### Changed

- `utoipa` 5.5.0 to 6.0.0, `utoipa-axum` 0.2.0 to 0.3.0 and `utoipa-swagger-ui` 9.0.2 to 10.0.2, with no Rust source edit. `agent_openapi_router`, `run_openapi_router` and `thread_openapi_router` return utoipa-axum 0.3's `OpenApiRouter`, and `build_openapi`, `openapi_spec` and `docs_router` carry utoipa 6's `utoipa::openapi::OpenApi`, and the request and response types now implement utoipa 6's `ToSchema`; a consumer that names either type, or lists one of these types or handlers in its own utoipa spec, moves its own `utoipa` and `utoipa-axum` to match. The regenerated `openapi.json` differs only in the member order of nine nullable `oneOf` lists (MIGRATION 12.2, 12.3, 12.8; SEC-13).

- `openapi.json` documents the `422` response on `POST /assistants` and `POST /assistants/{id}/versions` (two added entries), and the `AgentSpec.model` description example is `"gpt-4o-mini"` (it was `"gpt-4"`). No schema or type changed (MODEL-01, MODEL-04).

### Security

- The six `zip` advisories (RUSTSEC-2026-0367, RUSTSEC-2026-0368, RUSTSEC-2026-0369, RUSTSEC-2026-0429, RUSTSEC-2026-0545 and RUSTSEC-2026-0548) are closed: `zip`, the build-dependency of `utoipa-swagger-ui`, moves 3.0.0 to 9.4.1 with the utoipa 6 move (MIGRATION 12.3; SEC-14).

## [0.11.1] - 2026-11-06

### Added

- `JobStore::create_owned` and `JobStore::get_visible` (TENANT-07, Phase 53 plan 53-05): a job's owner
  `(agent id, tenant)` is recorded in the store's private state at enqueue and checked on read.
- `agent_controller::get_job_scoped`: the scoped job-poll handler now routed for
  `GET /v1/agents/{id}/jobs/{job_id}` (same `operation_id`, so `openapi.json` is unchanged). `get_job`
  keeps its signature and is no longer routed; see `MIGRATION.md` section 11.7.

### Security

- Scoped job polls (TENANT-07, Phase 53 plan 53-05; see `MIGRATION.md` section 11.1 `M-B-26`):
  `GET /v1/agents/{id}/jobs/{job_id}` returns a job only to the tenant that enqueued it, under the agent id
  it was enqueued under, or to an Admin; every other poll is the same `404 unknown job '<id>'` as a missing
  or evicted job.

- Corrupt-row redaction by role on the run routes (TENANT-06, Phase 53 plan 53-02; see `MIGRATION.md`
  section 11.1 `M-B-23`): `GET /v1/runs/{run_id}`, `.../stream`, `.../webhook-deliveries` and
  `POST .../cancel` answer a non-admin principal the same `404` as a missing run when the run row
  cannot be read, and an Admin the fixed `500` `run store error`. The detail is logged server-side only.
- Thread visibility gate (TENANT-03, TENANT-06 thread half, Phase 53 plan 53-03; see `MIGRATION.md`
  section 11.1 `M-B-24`): every `/v1/threads/{id}*` route (`GET`, `.../state`, `.../history`,
  `POST .../resume`, `POST .../fork`, `DELETE`) enters one `load_visible_thread` gate. A thread belongs to
  the tenant of its earliest attributed run (Phase 57, D-02: an Admin, schedule or other-tenant run added
  later never moves it; ADR-0063 as amended, `M-B-24`); a thread another tenant owns answers the same `404` as a missing thread
  (on `resume` and `delete` before the admin check), a run-less thread is Admin-only, and a deployment
  without a run store shows non-admin principals no thread. Thread-route store failures render the
  fixed `thread store error` / `run store error` messages instead of backend text.
- Tenant-filtered thread list (TENANT-03, Phase 53 plan 53-04; see `MIGRATION.md` section 11.1
  `M-B-25`): `GET /v1/threads` lists a user-role principal only the threads whose earliest attributed run
  belongs to its tenant (an Admin still lists all; a non-admin without a run store lists none). A page may hold fewer
  than `limit` items with a non-null `next_cursor` because a request examines at most 500 threads; clients
  follow `next_cursor` until `null`. A thread whose owner lookup hits an unreadable run row is skipped and
  logged for a tenant rather than failing the list (see the `### Fixed` entry for the newer-schema case).

### Fixed

- A run row written by a newer build (an unknown schema version) as a thread's owner no longer fails every
  tenant's `GET /v1/threads` with `500`, and no longer reveals that the thread exists (WINDOWS row 85,
  `M-B-25`): the list skips the thread and logs it, and the single-thread routes answer a tenant the
  missing-thread `404` (an Admin still gets the fixed `500`). The thread-only classifier
  `thread_owner_error_for_scope` hides it; `GET /v1/runs/{id}` keeps its `500` for a newer-schema run row
  (T-53-10). ADR-0063 is amended in place (Phase 57, D-02).

### Changed

- `GET /v1/threads/{id}/history` of an unknown thread answers `404` for every role (was `200` with an
  empty page); the operation lists the `404` response in `openapi.json`.

- The `RunResponse.halt_reason` documentation and the matching `openapi.json` description now name `model_unpriced` as a third halt reason. Only that description string changes; no schema, path or response shape changes (`MIGRATION.md` section 11.1 `M-B-31`, section 11.6; FIXES-03, Phase 55 plan 55-02).

## [0.11.0] - 2026-10-26

### Added

- Phase 42 (mid-run halt and terminal status, ALLOW-03, ALLOW-05, PLAT-09; ADR-0057):
  `halt_reason` and `final_waypoint_id` on `RunResponse` (`GET /v1/runs/{id}`, `GET /v1/runs`) and
  `halt_reason` on the `halted` run webhook; the SSE `done` event names `halt_reason` for a spend
  halt and `status: "cancelled"` for a caller cancel on the live, degraded and replay paths;
  `stop_reason: "allowance_halted"` and `ExecuteResponse.halt_reason` on the agent `execute`,
  `execute/stream` and `jobs` routes; `422 model_unpriced` (`ApiError::model_unpriced`) on the
  agent routes and `POST /v1/runs`; `RunEventKind::AllowanceHalted` as an operator-only
  `allowance_halted` event (see `MIGRATION.md` §10.2 and §10.6).

- Phase 41 (allowance admission, ALLOW-02): `429 allowance_exhausted` with a store-clock `Retry-After`
  on `POST /v1/runs`, `POST /v1/threads/{id}/fork` and the agent `execute`, `execute/stream` and
  `jobs` routes; `ApiError::with_retry_after` / `retry_after` / `allowance_exhausted`;
  `AgentApiState.treasurer` / `with_treasurer`; `OPEN_ACCESS_PRINCIPAL_ID`; the `429` response in the
  OpenAPI document (a narrow, tested exception to the frozen v0.9 golden gate).

- `CostDto { nanos, currency, display }` (`run_controller.rs`) — the crate's one wire projection
  of `paladin_core::cost::Cost`, `display` produced by `treasury_ledger::format_cost` (LEDGR-04).
- `RunApiState.treasury_ledger`/`with_treasury_ledger`.

- `Principal.tenant_id: TenantId` (required, derived from `AgentAuthConfig` inside `authenticate()`
  and nowhere else), `Principal::new`, `Principal::read_scope`, `Principal::ledger_scope` and
  `From<&Principal> for PrincipalRef`; `Principal` is now `#[non_exhaustive]` (TENANT-01;
  **breaking** — see root `MIGRATION.md` §10.2).
- `AgentAuthConfig.bearer_tenant: Option<TenantId>` — the tenant every verified bearer principal
  carries; a verified bearer token fails closed (`401`) while it is `None` (TENANT-01).
- `run_controller::load_visible_run` — the single-run half of the tenant read gate and the entry
  point of every `/runs/{run_id}*` route; a hidden run is the missing-run `404`, never `403`
  (PLAT-07).
- `RunAttributionDto { tenant_id, api_key_id }` and `RunResponse.submitted_by:
  Option<RunAttributionDto>` on `GET /runs/{run_id}` and `GET /runs`; `openapi.json` regenerated
  (TENANT-02).

### Changed

- `RunResponse.cost: Option<CostDto>` (`GET /runs/{run_id}` and `GET /runs`) and
  `ExecuteResponse.cost: Option<CostDto>` (`POST /agents/{id}/execute`) are both derived from
  `TreasuryLedgerPort::spend` at read time — one query per request/page, `null` when no ledger
  backend is configured, the run has no settled spend, or its settlements span more than one
  currency (LEDGR-04; see root `MIGRATION.md` §10.2).

- Every repository/backend failure on the `/runs` routes (`GET /runs`, `GET /runs/{run_id}`,
  `/stream`, `/webhook-deliveries`, `POST /runs`, cancel) now renders a fixed `500 internal`
  body (`"run store error"`); the detail is logged server-side with `log::error!` and no longer
  echoed to the client (WR-03/WR-04).
- `GET /runs` lists only the caller's tenant's runs (Admin: all); `GET /runs/{run_id}`, `/stream`,
  `/webhook-deliveries` and `POST /runs/{run_id}/cancel` answer the missing-run `404` for another
  tenant's run and `501` when no run store is configured (PLAT-07).
- `POST /agents/{id}/execute`, `/execute/stream` and `/jobs` settle spend under the calling
  principal's tenant and API key via `RunScope::with_ledger_scope(principal.ledger_scope())`; open
  access settles under `(open-access, anonymous)`, never the `unattributed` sentinel (TENANT-02).

## [0.10.1] - 2026-09-21

Patch release carried by the workspace-wide version bump (0.10.0 -> 0.10.1). No source change in
this crate; the committed `openapi.json` baseline's `info.version` field was regenerated
(`UPDATE_OPENAPI=1 cargo test -p paladin-web openapi_matches_committed_baseline`) to keep
`openapi::tests::openapi_matches_committed_baseline` green, since the spec derives its version
from `CARGO_PKG_VERSION` at build time — a data-file update, not a behavior change. See the root
`CHANGELOG.md`'s `[0.10.1]` section for the two release-pipeline defects this patch fixes.

## [0.10.0] - 2026-09-18

### Added
- `ThreadApiState` gained additive fields `runs: Option<Arc<dyn RunRepositoryPort>>` and
  `run_submission: Option<Arc<dyn RunSubmissionPort>>`, with `with_runs`/`with_run_submission`
  builders (struct is `#[non_exhaustive]`), wiring `GET /threads`, `GET /threads/{id}`,
  `POST /threads/{id}/fork` and `DELETE /threads/{id}` (PLAT-06, PLAT-FR-16).
- `ResumeAcceptedResponse` gained an additive `run_id: Option<String>` field and a new
  `ResumeAcceptedResponse::new(thread_id, state_url, run_id)` constructor (struct is
  `#[non_exhaustive]`) (PLAT-03, PLAT-FR-06).
- New route families answering `501 not_implemented` (never `404`) when their backing
  platform subsystem is disabled, per the v0.9-boots-unchanged contract: `/v1/runs`,
  `/v1/threads/*/history`, `/v1/assistants`, `/v1/schedules` (see root `MIGRATION.md` §9.5,
  §9.6).

### Changed
- `require_authentication` gained a generic type parameter (`pub async fn
  require_authentication<S>(...) where S: HasAgentAuth + Clone + Send + Sync + 'static`), was
  non-generic at v0.9.0 — a deliberate breaking change so `ThreadApiState`'s routes can reuse the
  same authentication middleware `AgentApiState`'s routes already layer (HITL-FR-16).

See root `MIGRATION.md` §9.2 for the full X-10 compatibility register and requirement IDs for
the entries above, in addition to the opaque bearer-token rename already recorded under
0.8.1-rc.4 below.

## [0.9.0] - 2026-09-01

## [0.8.1-rc.5] - 2026-08-31

## [0.8.1-rc.4] - 2026-08-29

### Added
- Crate-level release artifacts for Epic 4 API stabilization.
- Changelog tracking for web adapter and controller surface changes.

### Changed
- **BREAKING: the opaque bearer-token verifier field and the published OpenAPI security scheme
  are renamed.** `AgentAuthConfig`'s optional verifier field is renamed from `jwt` to
  `token_verifier` (same type, `Option<Arc<dyn AuthPort>>`). The OpenAPI security-scheme id served
  at `GET /openapi.json` changes value from `"jwt"` to `"bearer_token"`, and the scheme's
  `bearerFormat: "JWT"` hint is dropped entirely — an opaque token has no registered format, and
  the prior hint incorrectly implied a signed, self-describing token. **Remedy:** update any code
  constructing `AgentAuthConfig` to use `token_verifier` instead of `jwt`, and update any generated
  client that keys its security requirement off the `"jwt"` scheme id to use `"bearer_token"`. See
  [ADR-0040](../../.planning/decisions/0040-opaque-bearer-token-mechanism.md).
- Web API stability documentation aligned with crate-tier stability expectations.

### Fixed
- Crate metadata and README linkage validated for crates.io release preparation.
