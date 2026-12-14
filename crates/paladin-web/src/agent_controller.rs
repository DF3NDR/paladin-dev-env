//! Axum HTTP controller for the agent-execution API (the HTTP service-host topology).
//!
//! This module defines the wire types, shared state, handlers, and router for running
//! resident agents over HTTP:
//!
//! | Method & path | Description |
//! |---------------|-------------|
//! | `POST /agents/{id}/execute` | Run an agent and return its output |
//! | `POST /agents/{id}/execute/stream` | Run an agent, streaming output over SSE |
//! | `GET /agents` | List registered agents |
//! | `GET /agents/{id}` | Describe a single agent |
//! | `POST /agents` | Register an agent at runtime |
//! | `DELETE /agents/{id}` | Deregister an agent |
//! | `POST /agents/{id}/jobs` | Enqueue an async run (fire-and-poll) |
//! | `GET /agents/{id}/jobs/{job_id}` | Poll an async job's status/result |
//!
//! A success body is the serialized payload; failures use the unified
//! [`ApiError`](crate::error::ApiError) envelope
//! (`{ "error": { "code", "message", "details" } }`).

use std::sync::Arc;

use std::convert::Infallible;
use std::pin::Pin;
use std::time::Duration;

use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response, Sse, sse::Event},
};
use futures::Stream;
use serde::{Deserialize, Serialize};
use serde_json::json;

use paladin_core::platform::container::allowance::{Admission, DerivedTokenBudget, HaltReason};
use paladin_core::platform::container::execution_result::{PaladinResult, StopReason};
use paladin_core::platform::container::paladin::Paladin;
use paladin_core::platform::container::paladin_error::PaladinError;
use paladin_core::platform::container::principal::PrincipalRef;
use paladin_core::platform::container::run_scope::RunScope;
use paladin_core::platform::container::token_usage::TokenUsage;
use paladin_ports::input::allowance_admission_port::{AdmissionError, AllowanceAdmissionPort};
use paladin_ports::output::paladin_port::{PaladinStream, PaladinStreamChunk};

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::agent_auth::{Principal, authorize_invoke, require_admin};
use crate::agent_registry::{AgentEntry, AgentProvisioner, AgentRegistry, AgentSpec};
use crate::error::{ApiError, ApiErrorBody};
use crate::job_store::{JobRecord, JobStore};
use crate::run_controller::CostDto;
use crate::timeout::{TimeoutPolicy, resolve_timeout};

/// Shared state for the agent routes.
///
/// Cloned into every handler by `axum`. The `registry` is always present; the
/// `provisioner` is optional — when it is `None`, runtime registration
/// (`POST /agents`) fails closed rather than panicking, while execution and discovery
/// remain fully functional.
#[derive(Clone)]
pub struct AgentApiState {
    /// The resident agent registry shared across requests.
    pub registry: Arc<AgentRegistry>,
    /// Optional provisioner used to build agents for `POST /agents` (injected by Epic 2).
    pub provisioner: Option<Arc<dyn AgentProvisioner>>,
    /// Server-wide execution timeout policy (default + max).
    pub timeouts: TimeoutPolicy,
    /// In-memory store for async (`POST /agents/{id}/jobs`) execution.
    pub jobs: Arc<JobStore>,
    /// Authentication configuration (disabled = open; see `agent_auth`).
    pub auth: crate::agent_auth::AgentAuthConfig,
    /// The Treasurer's admission port (D-06, C1); `None` -- no allowances configured -- leaves
    /// every route ungated.
    pub treasurer: Option<Arc<dyn AllowanceAdmissionPort>>,
}

impl AgentApiState {
    /// Create state with a registry, no provisioner, the default timeout policy, and a
    /// default-capacity job store.
    pub fn new(registry: Arc<AgentRegistry>) -> Self {
        Self {
            registry,
            provisioner: None,
            timeouts: TimeoutPolicy::default(),
            jobs: Arc::new(JobStore::default()),
            auth: crate::agent_auth::AgentAuthConfig::default(),
            treasurer: None,
        }
    }

    /// Attach a provisioner, enabling runtime registration via `POST /agents`.
    pub fn with_provisioner(mut self, provisioner: Arc<dyn AgentProvisioner>) -> Self {
        self.provisioner = Some(provisioner);
        self
    }

    /// Set the server-wide timeout policy.
    pub fn with_timeouts(mut self, timeouts: TimeoutPolicy) -> Self {
        self.timeouts = timeouts;
        self
    }

    /// Set the authentication configuration.
    pub fn with_auth(mut self, auth: crate::agent_auth::AgentAuthConfig) -> Self {
        self.auth = auth;
        self
    }

    /// Attach the Treasurer's admission port (D-06, C1, C4).
    ///
    /// The agent routes settle spend under the calling principal (Phase 40 D-16), so a caller
    /// refused at `POST /v1/runs` must not be able to spend the same allowance here (D-07):
    /// `execute`, `execute/stream` and `jobs` each ask this port before any work starts. A
    /// state built without it leaves every agent route ungated.
    pub fn with_treasurer(mut self, treasurer: Arc<dyn AllowanceAdmissionPort>) -> Self {
        self.treasurer = Some(treasurer);
        self
    }
}

/// Request body for `POST /agents/{id}/execute`.
///
/// Only `input` is required today; later epics may add optional fields (streaming
/// flags, per-call overrides) without breaking this contract.
#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
pub struct ExecuteRequest {
    /// The task / prompt to run the agent against.
    pub input: String,
    /// Optional per-request timeout (seconds), clamped to the server max. `0` is rejected.
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
}

/// Wire representation of a [`TokenUsage`] on an HTTP response body (D-24).
///
/// Mirrors `TokenUsage`'s six fields field-for-field. `paladin-core` gains no
/// `utoipa` dependency for this: the schema annotation lives here, on the
/// web-layer DTO, and never leaks inward (dependencies flow inward only). The
/// three optional sub-counts are `null` when the provider did not report the
/// figure -- see [`TokenUsage`]'s own docs for what each figure means.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TokenUsageResponse {
    /// Number of tokens in the input prompt (includes any cache read/write tokens).
    pub prompt_tokens: u32,
    /// Number of tokens in the generated completion (includes any reasoning tokens).
    pub completion_tokens: u32,
    /// Total tokens; always `prompt_tokens + completion_tokens`.
    pub total_tokens: u32,
    /// Of `prompt_tokens`, how many were served from a provider-side cache read.
    /// `null` when the provider did not report this figure.
    pub cache_read_tokens: Option<u32>,
    /// Of `prompt_tokens`, how many were written to a provider-side cache for
    /// future reuse. `null` when the provider did not report this figure.
    pub cache_write_tokens: Option<u32>,
    /// Of `completion_tokens`, how many were spent on internal reasoning /
    /// thinking rather than the visible output. `null` when the provider did
    /// not report this figure.
    pub reasoning_tokens: Option<u32>,
}

impl From<TokenUsage> for TokenUsageResponse {
    fn from(usage: TokenUsage) -> Self {
        Self {
            prompt_tokens: usage.prompt_tokens,
            completion_tokens: usage.completion_tokens,
            total_tokens: usage.total_tokens,
            cache_read_tokens: usage.cache_read_tokens,
            cache_write_tokens: usage.cache_write_tokens,
            reasoning_tokens: usage.reasoning_tokens,
        }
    }
}

/// Response body for a successful agent execution.
///
/// Carries the agent output plus the safe execution metadata from
/// [`PaladinResult`]. The `stop_reason` is rendered as a stable lowercase label
/// (`"completed"`, `"max_loops"`, `"stop_word"`, `"timeout"`) rather than the raw
/// serde enum shape, so the wire contract is stable.
// Phase 42 (plain comment, not rustdoc: utoipa copies this type's doc comment into the schema
// `description`, which the frozen v0.9 golden gate compares): `stop_reason` also takes
// `"call_limit"`, `"token_budget"` and `"allowance_halted"`, and this DTO is also the `done`
// event's data on the buffered fallback of `POST /agents/{id}/execute/stream` (an agent with no
// streaming backend), so `halt_reason` reaches a buffered stream's terminal event through this
// one field.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct ExecuteResponse {
    /// The generated output text.
    pub output: String,
    /// Provider-reported token usage for this call (D-24). The three optional
    /// sub-counts are `null` when the provider did not report them.
    pub usage: TokenUsageResponse,
    /// Wall-clock execution time in milliseconds.
    pub execution_time_ms: u64,
    /// Number of reasoning loops executed.
    pub loop_count: u32,
    /// Why execution stopped, as a stable label.
    pub stop_reason: String,
    /// This call's currency cost, from [`PaladinResult::cost`] (D-10, LEDGR-04). `null`
    /// when any model call in the run was unpriced or no pricing is configured --
    /// never a zero stand-in (D-00c).
    pub cost: Option<CostDto>,
    /// Why the allowance ended this call, present only when `stop_reason` is
    /// `"allowance_halted"` (Phase 42, D-12): the same object `GET /runs/{id}` reports as
    /// `halt_reason` -- `reason: "allowance_exhausted"` plus the binding ceiling's `scope`,
    /// `kind`, `balance`, `ceiling`, `window_start` and `window_end`. The key is absent for
    /// every other stop reason, so a response that was not halted is byte-identical to before.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Object>)]
    pub halt_reason: Option<serde_json::Value>,
}

impl From<PaladinResult> for ExecuteResponse {
    fn from(result: PaladinResult) -> Self {
        // D-12: built by the ONE wire builder every surface shares, never a second object.
        let halt_reason = match &result.stop_reason {
            StopReason::AllowanceHalted(refusal) => {
                Some(HaltReason::AllowanceExhausted(refusal.clone()).wire_json())
            }
            _ => None,
        };
        Self {
            output: result.output,
            usage: TokenUsageResponse::from(result.usage),
            cost: result.cost.as_ref().map(CostDto::from),
            execution_time_ms: result.execution_time_ms,
            loop_count: result.loop_count,
            stop_reason: stop_reason_label(&result.stop_reason).to_string(),
            halt_reason,
        }
    }
}

/// Map a [`StopReason`] to a stable, lowercase wire label.
fn stop_reason_label(reason: &StopReason) -> &'static str {
    match reason {
        StopReason::MaxLoops => "max_loops",
        StopReason::StopWord(_) => "stop_word",
        StopReason::Completed => "completed",
        StopReason::Timeout => "timeout",
        StopReason::CallLimit => "call_limit",
        StopReason::TokenBudget => "token_budget",
        StopReason::AllowanceHalted(_) => "allowance_halted",
        _ => "unknown",
    }
}

/// Safe, public-facing summary of an agent for the discovery endpoints.
///
/// Deliberately omits anything sensitive. Note that secrets (API keys, provider
/// credentials) never live on the [`Paladin`] entity in the first place — they are
/// supplied to executors at composition time — so none can leak here. The raw system
/// prompt is reduced to a short `description` preview rather than returned verbatim
/// (see PRD Open Question 1 on whether to omit it entirely).
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct AgentSummary {
    /// Registry id (the `{id}` path segment).
    pub id: String,
    /// Human-friendly display name.
    pub name: String,
    /// LLM model identifier.
    pub model: String,
    /// Short, single-line preview derived from the system prompt.
    pub description: String,
}

impl AgentSummary {
    /// Build a summary from a registry id and its agent.
    ///
    /// This is not a `From` impl because a summary needs the registry id, which lives
    /// in the registry key rather than on the [`Paladin`] itself.
    pub fn from_agent(id: impl Into<String>, paladin: &Paladin) -> Self {
        Self {
            id: id.into(),
            name: paladin.data.name.clone(),
            model: paladin.data.model.clone(),
            description: prompt_preview(&paladin.data.system_prompt),
        }
    }
}

/// Maximum number of characters from the system prompt to expose as a description.
const DESCRIPTION_PREVIEW_LEN: usize = 140;

/// Derive a short, single-line preview of a system prompt for discovery responses.
///
/// Takes the first line, trims it, and truncates to [`DESCRIPTION_PREVIEW_LEN`]
/// characters (on a char boundary), appending an ellipsis when truncated.
fn prompt_preview(system_prompt: &str) -> String {
    let first_line = system_prompt.lines().next().unwrap_or("").trim();
    if first_line.chars().count() <= DESCRIPTION_PREVIEW_LEN {
        return first_line.to_string();
    }
    let truncated: String = first_line.chars().take(DESCRIPTION_PREVIEW_LEN).collect();
    format!("{truncated}…")
}

// --- Response helpers (interim) ---------------------------------------------
//
// These mirror `delivery_controller`'s helpers and are kept local on purpose:
// failures use the unified [`ApiError`] (Epic 4); success bodies use [`ok_body`].

/// JSON response body type used by every agent handler's success path.
pub(crate) type JsonValue = Json<serde_json::Value>;

/// Serialize a successful payload to a JSON body. Serialization of the crate's own DTOs
/// is infallible in practice; on the unreachable error path we emit `null` rather than
/// fabricate an error envelope.
pub(crate) fn ok_body<T: Serialize>(value: &T) -> JsonValue {
    Json(serde_json::to_value(value).unwrap_or(serde_json::Value::Null))
}

// --- Allowance admission ----------------------------------------------------

/// Ask the Treasurer whether `principal` may start spend on `model` (D-06, D-07, D-10, C4).
///
/// The one gate shared by `execute`, `execute/stream` and `jobs`. `model` is the REGISTERED
/// agent's model (`entry.paladin.data.model`), never anything from the request:
///
/// - no Treasurer attached (no allowances configured) -> `Ok(Admission::none())`;
/// - the principal is mapped to its [`RunAttribution`](paladin_core::platform::container::principal::RunAttribution)
///   only -- the role never reaches the Treasurer, so an `Admin` is bound exactly like a
///   `User` (D-09);
/// - an admission is confirmed immediately: unlike a run submission there is no row whose
///   insert could still fail after the check (RESEARCH Pattern 3), so confirm follows admit
///   back to back;
/// - a refusal (including a derived budget of zero) becomes `429 allowance_exhausted`
///   ([`ApiError::allowance_exhausted`]);
/// - a ceilinged principal calling a model with no `treasurer.pricing` row becomes
///   `422 model_unpriced` ([`ApiError::model_unpriced`]) before the agent runs -- spend that
///   cannot be metered cannot be bounded (D-10);
/// - any other error fails closed with a generic `500` (D-10). The detail is logged
///   server-side and carries no key value; the response carries none of it (T-41-21).
async fn admit_principal(
    state: &AgentApiState,
    principal: &Principal,
    model: &str,
) -> Result<Admission, ApiError> {
    let Some(treasurer) = &state.treasurer else {
        return Ok(Admission::none());
    };
    let subject = PrincipalRef::from(principal).attribution();
    match treasurer.admit_for_model(&subject, None, model).await {
        Ok(admission) => {
            treasurer.confirm(&admission).await;
            Ok(admission)
        }
        Err(AdmissionError::Refused(refusal)) => Err(ApiError::allowance_exhausted(&refusal)),
        Err(AdmissionError::ModelUnpriced { model }) => Err(ApiError::model_unpriced(&model)),
        Err(error) => {
            log::error!("agent route allowance check failed: {error}");
            Err(ApiError::internal("allowance check failed"))
        }
    }
}

/// The attributed [`RunScope`] every agent route starts from (D-16, D-18): spend attributed to
/// the authenticated caller (built from the `Principal` only, never the request body) and the
/// warnings the admission won. Each route then adds the admission's derived token budget
/// (`with_derived_token_budget`, D-13) when there is one.
fn attributed_scope(principal: &Principal, admission: &Admission) -> RunScope {
    RunScope::default()
        .with_ledger_scope(principal.ledger_scope())
        .with_allowance_warnings(admission.warnings().cloned().collect())
}

// --- Handlers ---------------------------------------------------------------

/// `POST /agents/{id}/execute` — look the agent up by id and run it.
///
/// Returns:
/// - `200 OK` with [`ExecuteResponse`] on success;
/// - `404 Not Found` if no agent is registered under `id`;
/// - `502 Bad Gateway` if execution fails; `504` on timeout;
/// - `400 Bad Request` (via the `Json` extractor) if the body is missing/invalid.
#[utoipa::path(
    post,
    path = "/agents/{id}/execute",
    tag = "agents",
    params(("id" = String, Path, description = "Registry id of the agent to run")),
    request_body = ExecuteRequest,
    responses(
        (status = 200, description = "Execution result", body = ExecuteResponse),
        (status = 400, description = "Invalid timeout", body = ApiErrorBody),
        (status = 401, description = "Missing/invalid credentials", body = ApiErrorBody),
        (status = 403, description = "Role not permitted for this agent", body = ApiErrorBody),
        (status = 404, description = "Unknown agent", body = ApiErrorBody),
        (status = 422, description = "Unpriced model under an allowance (code model_unpriced): the caller has a configured allowance ceiling and the agent's model has no `treasurer.pricing` row, so its spend cannot be metered; `details.model` names the model; no Retry-After", body = ApiErrorBody),
        (status = 429, description = "Allowance exhausted (code allowance_exhausted): the caller's tenant or API-key allowance is spent; Retry-After carries the seconds until the window resets and is omitted for a lifetime cap", body = ApiErrorBody),
        (status = 502, description = "Upstream execution failure", body = ApiErrorBody),
        (status = 504, description = "Execution timed out", body = ApiErrorBody),
    ),
    security(("api_key" = []), ("bearer_token" = [])),
)]
// Allowance (Phase 41, D-06, D-07, D-10): an exhausted caller is answered `429
// allowance_exhausted` (with `Retry-After` for a window ceiling) and a failing allowance check
// `500`, in both cases before the agent is invoked. This is a plain comment, not rustdoc, on
// purpose: utoipa copies a handler's doc comment into the operation `description`, and the
// frozen v0.9 golden gate (`tests/openapi_golden_v0_9.rs`) compares that text -- the published
// contract for the refusal is the `429` response entry on the `utoipa::path` above.
pub async fn execute_agent(
    State(state): State<AgentApiState>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<String>,
    Json(request): Json<ExecuteRequest>,
) -> Result<(StatusCode, JsonValue), ApiError> {
    let entry = state
        .registry
        .get(&id)
        .ok_or_else(|| ApiError::not_found(format!("unknown agent '{id}'")))?;
    authorize_invoke(&principal, &entry.allowed_roles)?;

    let timeout = resolve_timeout(request.timeout_seconds, entry.timeout_secs, &state.timeouts)
        .map_err(|_| ApiError::bad_request("timeout_seconds must be a positive integer"))?;

    // D-06/D-07: an exhausted (or unverifiable) caller is refused before any work starts, and
    // D-10: so is a ceilinged caller of an unpriced model.
    let admission = admit_principal(&state, &principal, &entry.paladin.data.model).await?;

    // D-16: spend is attributed to the authenticated caller -- the scope is
    // built from the `Principal` only, never from the request body. D-18: the
    // warnings this admission won ride the scope so the execution service emits
    // them once. D-13: so does the derived token budget (the agent loop's cutoff).
    let mut scope = attributed_scope(&principal, &admission);
    if let Some(b) = admission.derived_budget() {
        scope = scope.with_derived_token_budget(b.clone());
    }
    let run = entry
        .executor
        .execute_scoped(entry.paladin.as_ref(), &request.input, &scope);
    match tokio::time::timeout(timeout, run).await {
        Ok(Ok(result)) => Ok((StatusCode::OK, ok_body(&ExecuteResponse::from(result)))),
        Ok(Err(error)) => Err(ApiError::bad_gateway(error.to_string())),
        // The future is dropped on elapse — the in-flight execution is cancelled.
        Err(_elapsed) => Err(ApiError::gateway_timeout(format!(
            "agent '{id}' timed out after {}s",
            timeout.as_secs()
        ))),
    }
}

/// `GET /agents` — list every registered agent as a safe [`AgentSummary`].
///
/// Always returns `200 OK` with a JSON array (empty when no agents are registered).
/// Order is unspecified.
#[utoipa::path(
    get,
    path = "/agents",
    tag = "agents",
    responses(
        (status = 200, description = "Registered agents", body = [AgentSummary]),
        (status = 401, description = "Missing/invalid credentials", body = ApiErrorBody),
    ),
    security(("api_key" = []), ("bearer_token" = [])),
)]
pub async fn list_agents(State(state): State<AgentApiState>) -> (StatusCode, JsonValue) {
    let summaries: Vec<AgentSummary> = state
        .registry
        .list()
        .into_iter()
        .map(|(id, paladin)| AgentSummary::from_agent(id, paladin.as_ref()))
        .collect();
    (StatusCode::OK, ok_body(&summaries))
}

/// `GET /agents/{id}` — describe a single agent.
///
/// Returns `200 OK` with the agent's [`AgentSummary`], or `404 Not Found` with
/// `{ "error": ... }` if no agent is registered under `id`.
#[utoipa::path(
    get,
    path = "/agents/{id}",
    tag = "agents",
    params(("id" = String, Path, description = "Registry id of the agent")),
    responses(
        (status = 200, description = "Agent summary", body = AgentSummary),
        (status = 401, description = "Missing/invalid credentials", body = ApiErrorBody),
        (status = 404, description = "Unknown agent", body = ApiErrorBody),
    ),
    security(("api_key" = []), ("bearer_token" = [])),
)]
pub async fn describe_agent(
    State(state): State<AgentApiState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, JsonValue), ApiError> {
    let entry = state
        .registry
        .get(&id)
        .ok_or_else(|| ApiError::not_found(format!("unknown agent '{id}'")))?;
    Ok((
        StatusCode::OK,
        ok_body(&AgentSummary::from_agent(id, entry.paladin.as_ref())),
    ))
}

/// `POST /agents` — register a new agent at runtime from an [`AgentSpec`].
///
/// Because `paladin-web` cannot build a [`Paladin`] itself, this delegates to the
/// injected [`AgentProvisioner`]. Returns:
/// - `201 Created` with the new agent's [`AgentSummary`] on success;
/// - `409 Conflict` if an agent is already registered under the spec's id;
/// - `422 Unprocessable Entity` if provisioning fails;
/// - `400 Bad Request` (via the `Json` extractor) if the body is missing/invalid;
/// - `501 Not Implemented` if no provisioner is wired (registration disabled).
#[utoipa::path(
    post,
    path = "/agents",
    tag = "agents",
    request_body = AgentSpec,
    responses(
        (status = 201, description = "Agent registered", body = AgentSummary),
        (status = 401, description = "Missing/invalid credentials", body = ApiErrorBody),
        (status = 403, description = "Admin role required", body = ApiErrorBody),
        (status = 409, description = "Agent id already exists", body = ApiErrorBody),
        (status = 422, description = "Provisioning failed", body = ApiErrorBody),
        (status = 501, description = "Runtime registration not enabled", body = ApiErrorBody),
    ),
    security(("api_key" = []), ("bearer_token" = [])),
)]
pub async fn register_agent(
    State(state): State<AgentApiState>,
    Extension(principal): Extension<Principal>,
    Json(spec): Json<AgentSpec>,
) -> Result<(StatusCode, JsonValue), ApiError> {
    require_admin(&principal)?;

    let provisioner = state
        .provisioner
        .as_ref()
        .ok_or_else(|| ApiError::not_implemented("runtime agent registration is not enabled"))?;

    // Cheap early rejection before paying to provision an agent we'd discard.
    if state.registry.contains(&spec.id) {
        return Err(ApiError::conflict(format!(
            "agent '{}' already exists",
            spec.id
        )));
    }

    let provisioned = provisioner
        .provision(&spec)
        .await
        .map_err(|error| ApiError::unprocessable(error.to_string()))?;

    let paladin = Arc::new(provisioned.paladin);
    // Re-check on insert closes the race between the `contains` check and here.
    if !state.registry.insert_entry(
        spec.id.clone(),
        AgentEntry {
            paladin: Arc::clone(&paladin),
            executor: provisioned.executor,
            streamer: provisioned.streamer,
            timeout_secs: spec.timeout_seconds,
            allowed_roles: spec.allowed_roles.clone(),
        },
    ) {
        return Err(ApiError::conflict(format!(
            "agent '{}' already exists",
            spec.id
        )));
    }
    Ok((
        StatusCode::CREATED,
        ok_body(&AgentSummary::from_agent(spec.id, paladin.as_ref())),
    ))
}

/// `DELETE /agents/{id}` — deregister an agent.
///
/// Returns `204 No Content` (empty body) on success, or `404 Not Found` with
/// `{ "error": ... }` if no agent is registered under `id`.
#[utoipa::path(
    delete,
    path = "/agents/{id}",
    tag = "agents",
    params(("id" = String, Path, description = "Registry id of the agent to remove")),
    responses(
        (status = 204, description = "Agent deregistered"),
        (status = 401, description = "Missing/invalid credentials", body = ApiErrorBody),
        (status = 403, description = "Admin role required", body = ApiErrorBody),
        (status = 404, description = "Unknown agent", body = ApiErrorBody),
    ),
    security(("api_key" = []), ("bearer_token" = [])),
)]
pub async fn deregister_agent(
    State(state): State<AgentApiState>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_admin(&principal)?;
    if state.registry.remove(&id) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::not_found(format!("unknown agent '{id}'")))
    }
}

// --- Streaming --------------------------------------------------------------

/// A boxed SSE event stream (the two streaming backends produce different concrete
/// stream types, so both are boxed to one type for the handler's return).
type SseEventStream = Pin<Box<dyn Stream<Item = Result<Event, Infallible>> + Send>>;

/// Render a streaming chunk (or error) as an SSE event.
///
/// Emits `chunk` events with `{ "text": ... }`, a terminal `done` event, and an `error`
/// event for a mid-stream failure (after which the stream closes). The `done` event
/// carries `usage` (D-18/D-24) whenever the final chunk's metadata reports it --
/// `null` when the provider's stream ended without reporting usage (D-17: never a
/// fabricated estimate).
///
/// `derived` is the per-run token budget the admission derived (D-12, option-b): when the
/// final chunk's reported `total_tokens` is strictly greater than its `max_tokens` -- the same
/// strict test `TokenBudget` applies -- the `done` data additionally carries an informational
/// `halt_reason` built by [`HaltReason::wire_json`]. It reports a crossing, not a halt: a true
/// stream is one provider call the server never cuts, so the call has already finished. A
/// stream that did not cross (or reported no usage) is byte-identical to the shape without it.
fn chunk_to_event(
    item: Result<PaladinStreamChunk, PaladinError>,
    derived: Option<&DerivedTokenBudget>,
) -> Event {
    match item {
        Ok(chunk) if chunk.is_final => {
            let reported = chunk
                .metadata
                .as_ref()
                .and_then(|metadata| metadata.usage.clone());
            let crossed = match (derived, &reported) {
                (Some(budget), Some(usage)) if usage.total_tokens > budget.max_tokens => {
                    Some(HaltReason::AllowanceExhausted(budget.halt_figures.clone()).wire_json())
                }
                _ => None,
            };
            let usage = reported.map(TokenUsageResponse::from);
            let mut done = json!({ "done": true, "usage": usage });
            if let (Some(halt_reason), Some(object)) = (crossed, done.as_object_mut()) {
                object.insert("halt_reason".to_string(), halt_reason);
            }
            Event::default().event("done").data(done.to_string())
        }
        Ok(chunk) => Event::default()
            .event("chunk")
            .data(json!({ "text": chunk.text }).to_string()),
        Err(error) => Event::default().event("error").data(
            ApiError::bad_gateway(error.to_string())
                .to_body()
                .to_string(),
        ),
    }
}

/// Adapt an agent [`PaladinStream`] into an SSE event stream bounded by `timeout`.
///
/// Races each chunk against a single deadline: on the deadline it yields a terminal
/// `error` event and stops (dropping the receiver, which cancels the producer). On a
/// final chunk or channel close it stops normally. `derived` is handed to
/// [`chunk_to_event`] for the terminal `done` (the informational crossing report).
fn timed_event_stream(
    rx: PaladinStream,
    timeout: Duration,
    derived: Option<DerivedTokenBudget>,
) -> impl Stream<Item = Result<Event, Infallible>> + Send {
    async_stream::stream! {
        let sleep = tokio::time::sleep(timeout);
        tokio::pin!(sleep);
        let mut rx = rx;
        loop {
            tokio::select! {
                _ = &mut sleep => {
                    yield Ok(Event::default()
                        .event("error")
                        .data(ApiError::gateway_timeout("stream timed out").to_body().to_string()));
                    break;
                }
                item = rx.recv() => match item {
                    Some(result) => {
                        let is_final = matches!(&result, Ok(chunk) if chunk.is_final);
                        yield Ok(chunk_to_event(result, derived.as_ref()));
                        if is_final {
                            break;
                        }
                    }
                    None => break,
                },
            }
        }
    }
}

/// `POST /agents/{id}/execute/stream` — run an agent, streaming its output over SSE.
///
/// Returns a `text/event-stream` of `chunk` events ending with a `done` event. For an
/// agent with a streaming backend these are real incremental LLM tokens; for an agent
/// without one, the buffered result is framed as a single `chunk` + `done` (so the
/// endpoint always works). Execution is bounded by the resolved timeout: on expiry the
/// stream yields a terminal `error` event (streaming) or returns `504` (buffered
/// fallback). Maps unknown id → `404`, invalid `timeout_seconds` → `400`, and an
/// up-front execution failure → `502`.
#[utoipa::path(
    post,
    path = "/agents/{id}/execute/stream",
    tag = "agents",
    params(("id" = String, Path, description = "Registry id of the agent to run")),
    request_body = ExecuteRequest,
    responses(
        (status = 200, description = "Server-Sent Events stream: `chunk` events carry \
            `{ \"text\": ... }`, a terminal `done` event carries the final result, and an \
            `error` event (with the standard error envelope) is emitted on mid-stream \
            failure or timeout.", content_type = "text/event-stream"),
        (status = 400, description = "Invalid timeout", body = ApiErrorBody),
        (status = 401, description = "Missing/invalid credentials", body = ApiErrorBody),
        (status = 403, description = "Role not permitted for this agent", body = ApiErrorBody),
        (status = 404, description = "Unknown agent", body = ApiErrorBody),
        (status = 422, description = "Unpriced model under an allowance (code model_unpriced): the caller has a configured allowance ceiling and the agent's model has no `treasurer.pricing` row, so its spend cannot be metered; `details.model` names the model; no Retry-After", body = ApiErrorBody),
        (status = 429, description = "Allowance exhausted (code allowance_exhausted): the caller's tenant or API-key allowance is spent; Retry-After carries the seconds until the window resets and is omitted for a lifetime cap", body = ApiErrorBody),
        (status = 502, description = "Upstream execution failure", body = ApiErrorBody),
        (status = 504, description = "Execution timed out", body = ApiErrorBody),
    ),
    security(("api_key" = []), ("bearer_token" = [])),
)]
// Allowance (Phase 41): a refusal is a plain JSON `429 allowance_exhausted` (with `Retry-After`
// for a window ceiling) returned BEFORE any stream opens; a failing allowance check is a `500`.
// Neither invokes the agent. Plain comment, not rustdoc -- see `execute_agent` (golden gate).
pub async fn execute_agent_stream(
    State(state): State<AgentApiState>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<String>,
    Json(request): Json<ExecuteRequest>,
) -> Response {
    let Some(entry) = state.registry.get(&id) else {
        return ApiError::not_found(format!("unknown agent '{id}'")).into_response();
    };
    if let Err(error) = authorize_invoke(&principal, &entry.allowed_roles) {
        return error.into_response();
    }

    let timeout =
        match resolve_timeout(request.timeout_seconds, entry.timeout_secs, &state.timeouts) {
            Ok(d) => d,
            Err(_) => {
                return ApiError::bad_request("timeout_seconds must be a positive integer")
                    .into_response();
            }
        };

    // D-06/D-07: refuse before either the streaming or the buffered branch starts work.
    let admission = match admit_principal(&state, &principal, &entry.paladin.data.model).await {
        Ok(admission) => admission,
        Err(error) => return error.into_response(),
    };

    // D-16: spend is attributed to the authenticated caller on both the
    // streamed and the buffered-fallback branch below. D-18: the streamed final
    // chunk's metadata carries the warnings this admission won. D-13: the derived token
    // budget rides the scope on both branches; only the buffered branch's loop enforces it
    // (a true stream is one provider call with no `after_model`, G2), so the true stream's
    // `done` reports a crossing below instead (option-b, ADR-0057 group e).
    let mut scope = attributed_scope(&principal, &admission);
    let derived_budget = admission.derived_budget().cloned();
    if let Some(b) = &derived_budget {
        scope = scope.with_derived_token_budget(b.clone());
    }

    // Real token streaming when the agent has a streaming-capable executor.
    if let Some(streamer) = entry.streamer.clone() {
        return match streamer
            .execute_stream_scoped(entry.paladin.as_ref(), &request.input, &scope)
            .await
        {
            Ok(rx) => {
                let boxed: SseEventStream =
                    Box::pin(timed_event_stream(rx, timeout, derived_budget));
                Sse::new(boxed).into_response()
            }
            Err(error) => ApiError::bad_gateway(error.to_string()).into_response(),
        };
    }

    // Fallback (no streaming backend): run buffered under the timeout, then frame as SSE.
    let run = entry
        .executor
        .execute_scoped(entry.paladin.as_ref(), &request.input, &scope);
    match tokio::time::timeout(timeout, run).await {
        Ok(Ok(result)) => {
            let response = ExecuteResponse::from(result);
            let chunk = Event::default()
                .event("chunk")
                .data(json!({ "text": response.output }).to_string());
            let done = Event::default().event("done").data(
                serde_json::to_string(&response).unwrap_or_else(|_| "{\"done\":true}".to_string()),
            );
            let events: Vec<Result<Event, Infallible>> = vec![Ok(chunk), Ok(done)];
            let boxed: SseEventStream = Box::pin(futures::stream::iter(events));
            Sse::new(boxed).into_response()
        }
        Ok(Err(error)) => ApiError::bad_gateway(error.to_string()).into_response(),
        Err(_elapsed) => ApiError::gateway_timeout(format!(
            "agent '{id}' timed out after {}s",
            timeout.as_secs()
        ))
        .into_response(),
    }
}

// --- Async jobs -------------------------------------------------------------

/// `POST /agents/{id}/jobs` — enqueue an async run and return its job id immediately.
///
/// Spawns a task that runs the agent (buffered) under the resolved timeout, recording
/// the outcome in the job store. Returns `202 Accepted` with `{ "job_id": ... }`. Maps
/// unknown id → `404` and invalid `timeout_seconds` → `400`.
#[utoipa::path(
    post,
    path = "/agents/{id}/jobs",
    tag = "agents",
    params(("id" = String, Path, description = "Registry id of the agent to run")),
    request_body = ExecuteRequest,
    responses(
        (status = 202, description = "Job accepted; body carries `{ \"job_id\": ... }`", body = Object),
        (status = 400, description = "Invalid timeout", body = ApiErrorBody),
        (status = 401, description = "Missing/invalid credentials", body = ApiErrorBody),
        (status = 403, description = "Role not permitted for this agent", body = ApiErrorBody),
        (status = 404, description = "Unknown agent", body = ApiErrorBody),
        (status = 422, description = "Unpriced model under an allowance (code model_unpriced): the caller has a configured allowance ceiling and the agent's model has no `treasurer.pricing` row, so its spend cannot be metered; `details.model` names the model; no Retry-After", body = ApiErrorBody),
        (status = 429, description = "Allowance exhausted (code allowance_exhausted): the caller's tenant or API-key allowance is spent; Retry-After carries the seconds until the window resets and is omitted for a lifetime cap", body = ApiErrorBody),
    ),
    security(("api_key" = []), ("bearer_token" = [])),
)]
// Allowance (Phase 41, C4): a refusal (`429 allowance_exhausted`) or a failing check (`500`) is
// answered synchronously BEFORE `jobs.create()` and the spawn, so the caller is never handed a
// job id for work that would later fail. Plain comment, not rustdoc -- see `execute_agent`.
pub async fn enqueue_job(
    State(state): State<AgentApiState>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<String>,
    Json(request): Json<ExecuteRequest>,
) -> Result<(StatusCode, JsonValue), ApiError> {
    let entry = state
        .registry
        .get(&id)
        .ok_or_else(|| ApiError::not_found(format!("unknown agent '{id}'")))?;
    authorize_invoke(&principal, &entry.allowed_roles)?;

    let timeout = resolve_timeout(request.timeout_seconds, entry.timeout_secs, &state.timeouts)
        .map_err(|_| ApiError::bad_request("timeout_seconds must be a positive integer"))?;

    // C4: refuse before `jobs.create()` and before the spawn -- never a job id for refused work.
    let admission = admit_principal(&state, &principal, &entry.paladin.data.model).await?;

    // D-11 (TENANT-07): record the owner `(agent id, tenant)` so a poll is scoped to it.
    let job_id = state.jobs.create_owned(&id, &principal);
    let jobs = Arc::clone(&state.jobs);
    let jid = job_id.clone();
    let agent_id = id.clone();
    // D-16: resolved from the authenticated caller before the spawn and moved
    // in, so the detached job settles under the submitting principal. D-18: the
    // warnings this admission won ride along, and (D-13) so does the derived token budget, so
    // the job's result records `allowance_halted` and its `halt_reason` through the same
    // `ExecuteResponse` serialization.
    let mut scope = attributed_scope(&principal, &admission);
    if let Some(b) = admission.derived_budget() {
        scope = scope.with_derived_token_budget(b.clone());
    }
    tokio::spawn(async move {
        let run = entry
            .executor
            .execute_scoped(entry.paladin.as_ref(), &request.input, &scope);
        match tokio::time::timeout(timeout, run).await {
            Ok(Ok(result)) => {
                let value = serde_json::to_value(ExecuteResponse::from(result))
                    .unwrap_or_else(|_| json!({}));
                jobs.complete(&jid, value);
            }
            Ok(Err(error)) => jobs.fail(&jid, error.to_string()),
            Err(_elapsed) => jobs.time_out(
                &jid,
                format!("agent '{agent_id}' timed out after {}s", timeout.as_secs()),
            ),
        }
    });

    Ok((StatusCode::ACCEPTED, ok_body(&json!({ "job_id": job_id }))))
}

/// `GET /agents/{id}/jobs/{job_id}` — poll an async job's status and result.
///
/// Returns `200 OK` with the [`JobRecord`], or `404` if no
/// job is found under `job_id` (jobs are ephemeral and may have been evicted).
#[utoipa::path(
    get,
    path = "/agents/{id}/jobs/{job_id}",
    operation_id = "get_job",
    tag = "agents",
    params(
        ("id" = String, Path, description = "Registry id of the agent"),
        ("job_id" = String, Path, description = "Job id returned by enqueue"),
    ),
    responses(
        (status = 200, description = "Job status/result", body = JobRecord),
        (status = 401, description = "Missing/invalid credentials", body = ApiErrorBody),
        (status = 404, description = "Unknown job", body = ApiErrorBody),
    ),
    security(("api_key" = []), ("bearer_token" = [])),
)]
// Scoped poll (D-11, TENANT-07, ADR-0063): a non-Admin principal reads a job only when the
// stored owner is exactly `(agent id in the path, the principal's tenant)`; an Admin reads
// any job. A hidden job, a job under the wrong agent id, an evicted job and an unknown id
// all answer the same `404 unknown job '<id>'` -- never a `403` -- so the route is no
// existence oracle. The scope comes only from `Principal::read_scope()`, never from a
// header, query parameter or body (ADR-0054 rule 1). This handler serves the operation that
// [`get_job`] used to serve, hence the shared `operation_id`; plain comment, not rustdoc, so
// the published OpenAPI text stays byte-identical -- see `enqueue_job`.
pub async fn get_job_scoped(
    State(state): State<AgentApiState>,
    Extension(principal): Extension<Principal>,
    Path((id, job_id)): Path<(String, String)>,
) -> Result<(StatusCode, JsonValue), ApiError> {
    match state
        .jobs
        .get_visible(&job_id, &id, &principal.read_scope())
    {
        Some(record) => Ok((StatusCode::OK, ok_body(&record))),
        None => Err(ApiError::not_found(format!("unknown job '{job_id}'"))),
    }
}

/// Superseded by [`get_job_scoped`]: this handler is **unscoped** and no longer routed by
/// [`agent_openapi_router`] since 0.11.1; embedders that route it themselves should switch.
///
/// It answers any job id to any caller (it neither reads the caller's [`Principal`] nor
/// checks the agent id), so it does not isolate tenants. It keeps its signature, and its
/// `#[utoipa::path]` annotation (which generates a public item), but carries no
/// deprecation attribute yet: a patch release cannot add one (see `MIGRATION.md` §11.7).
///
/// `GET /agents/{id}/jobs/{job_id}` — poll an async job's status and result.
///
/// Returns `200 OK` with the [`JobRecord`], or `404` if no
/// job is found under `job_id` (jobs are ephemeral and may have been evicted).
#[utoipa::path(
    get,
    path = "/agents/{id}/jobs/{job_id}",
    tag = "agents",
    params(
        ("id" = String, Path, description = "Registry id of the agent"),
        ("job_id" = String, Path, description = "Job id returned by enqueue"),
    ),
    responses(
        (status = 200, description = "Job status/result", body = JobRecord),
        (status = 401, description = "Missing/invalid credentials", body = ApiErrorBody),
        (status = 404, description = "Unknown job", body = ApiErrorBody),
    ),
    security(("api_key" = []), ("bearer_token" = [])),
)]
pub async fn get_job(
    State(state): State<AgentApiState>,
    Path((_id, job_id)): Path<(String, String)>,
) -> Result<(StatusCode, JsonValue), ApiError> {
    match state.jobs.get(&job_id) {
        Some(record) => Ok((StatusCode::OK, ok_body(&record))),
        None => Err(ApiError::not_found(format!("unknown job '{job_id}'"))),
    }
}

// --- Router -----------------------------------------------------------------

/// Build the agent-execution sub-router and bind it to its [`AgentApiState`].
///
/// Mounts the five agent routes:
///
/// - `GET    /agents` — list agents
/// - `POST   /agents` — register an agent at runtime
/// - `GET    /agents/{id}` — describe an agent
/// - `DELETE /agents/{id}` — deregister an agent
/// - `POST   /agents/{id}/execute` — run an agent
///
/// The returned `Router` has its state already applied, so it can be `merge`d into the
/// application router alongside the user/auth and delivery routers (see
/// [`create_app_router_with_agents`](crate::app::create_app_router_with_agents)).
///
/// These routes are intentionally **unauthenticated** in Milestone 12, Epic 1;
/// authentication and per-agent authorization are layered on in Epic 5 without changing
/// these handler signatures.
/// Build the agent API as a `utoipa-axum` [`OpenApiRouter`] — the routes and the OpenAPI
/// paths come from one definition (the `#[utoipa::path]` annotations), so the served API
/// and the generated spec cannot drift.
///
/// The authentication middleware is applied here (a no-op when auth is disabled); the
/// unversioned, unauthenticated health probes are mounted separately by [`agent_router`].
/// Paths are declared unprefixed (`/agents/...`); the `/v1` segment is added when this
/// router is nested (see [`agent_router`] / `crate::openapi`).
pub fn agent_openapi_router(state: AgentApiState) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(list_agents, register_agent))
        .routes(routes!(describe_agent, deregister_agent))
        .routes(routes!(execute_agent))
        .routes(routes!(execute_agent_stream))
        .routes(routes!(enqueue_job))
        .routes(routes!(get_job_scoped))
        // Authenticate the agent routes (no-op when auth is disabled). `route_layer`
        // applies only to these routes, so the merged health probes stay open.
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::agent_auth::require_authentication::<AgentApiState>,
        ))
        .with_state(state)
}

/// API version prefix under which the agent routes are served.
pub const API_V1_PREFIX: &str = "/v1";

/// Assemble the agent API nested under [`API_V1_PREFIX`] into an `axum` [`Router`] and its
/// raw OpenAPI document (before [`crate::openapi`] adds info/security schemes).
///
/// This is the single source of the `/v1` nesting, shared by [`agent_router`] (which keeps
/// the router and drops the spec) and the spec builder (which keeps the spec).
pub(crate) fn versioned_agent_parts(state: AgentApiState) -> (Router, utoipa::openapi::OpenApi) {
    OpenApiRouter::new()
        .nest(API_V1_PREFIX, agent_openapi_router(state))
        .split_for_parts()
}

/// Build the agent router as a plain `axum` [`Router`]: the annotated agent API nested under
/// [`API_V1_PREFIX`] (`/v1/agents/...`), plus the unversioned health probes at the root.
///
/// The OpenAPI document produced alongside is discarded here; the binary builds and serves
/// the spec via [`crate::openapi`].
pub fn agent_router(state: AgentApiState) -> Router {
    let (routes, _api) = versioned_agent_parts(state.clone());
    // Mount the liveness/readiness probes alongside (unversioned, unauthenticated).
    routes.merge(crate::health::health_routes(state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use axum::body::Body;
    use axum::http::Request;
    use axum::routing::post;
    use paladin_core::platform::container::paladin::PaladinData;
    use paladin_core::platform::container::user::UserRole;
    use paladin_ports::output::paladin_executor_port::PaladinExecutorPort;
    use tower::ServiceExt; // for `Router::oneshot`

    /// An admin `Principal` extension for direct handler calls (passes all authz checks).
    fn admin() -> Extension<Principal> {
        Extension(Principal::new(
            "test-admin",
            UserRole::Admin,
            paladin_core::platform::container::principal::TenantId::new("test-tenant").unwrap(),
        ))
    }

    /// A non-admin (`User`) `Principal` extension for authz tests.
    fn user() -> Extension<Principal> {
        Extension(Principal::new(
            "test-user",
            UserRole::User,
            paladin_core::platform::container::principal::TenantId::new("test-tenant").unwrap(),
        ))
    }

    /// Configurable in-test executor: succeeds with a fixed output, fails, or stalls
    /// (sleeps far longer than any test timeout, to exercise cancellation).
    enum MockExecutor {
        Succeeds(String),
        Fails(String),
        Slow,
    }

    #[async_trait]
    impl PaladinExecutorPort for MockExecutor {
        async fn execute(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinResult, PaladinError> {
            match self {
                MockExecutor::Succeeds(output) => Ok(PaladinResult::new(
                    output.clone(),
                    TokenUsage::new(5, 0),
                    10,
                    1,
                    StopReason::Completed,
                )),
                MockExecutor::Fails(message) => Err(PaladinError::ExecutionError(message.clone())),
                MockExecutor::Slow => {
                    tokio::time::sleep(Duration::from_secs(60)).await;
                    Ok(PaladinResult::new(
                        "late".to_string(),
                        TokenUsage::default(),
                        0,
                        0,
                        StopReason::Completed,
                    ))
                }
            }
        }
    }

    fn test_agent(name: &str) -> Arc<Paladin> {
        let data = PaladinData {
            system_prompt: "You are a test agent.".to_string(),
            name: name.to_string(),
            model: "gpt-4o-mini".to_string(),
            ..Default::default()
        };
        Arc::new(Paladin::new(data, Some(name.to_string())))
    }

    /// State holding a single agent `id` backed by `executor`.
    fn state_with_agent(id: &str, executor: MockExecutor) -> AgentApiState {
        let registry = AgentRegistry::new();
        registry.insert(id, test_agent(id), Arc::new(executor));
        AgentApiState::new(Arc::new(registry))
    }

    use paladin_ports::output::paladin_port::PaladinStream;
    use paladin_ports::output::streaming_executor_port::StreamingExecutorPort;

    /// In-test streamer that emits the given text chunks then a final marker.
    struct MockStreamer {
        chunks: Vec<String>,
    }

    #[async_trait]
    impl StreamingExecutorPort for MockStreamer {
        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            let (tx, rx) = tokio::sync::mpsc::channel(8);
            let chunks = self.chunks.clone();
            tokio::spawn(async move {
                for c in chunks {
                    let _ = tx
                        .send(Ok(PaladinStreamChunk {
                            text: c,
                            is_final: false,
                            metadata: None,
                        }))
                        .await;
                }
                let _ = tx
                    .send(Ok(PaladinStreamChunk {
                        text: String::new(),
                        is_final: true,
                        metadata: None,
                    }))
                    .await;
            });
            Ok(rx)
        }
    }

    async fn read_body(response: axum::response::Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read body");
        String::from_utf8(bytes.to_vec()).expect("utf8 body")
    }

    fn state_with_streaming_agent(id: &str, chunks: Vec<String>) -> AgentApiState {
        let registry = AgentRegistry::new();
        let streamer: Arc<dyn StreamingExecutorPort> = Arc::new(MockStreamer { chunks });
        registry.insert_with_streaming(
            id,
            test_agent(id),
            Arc::new(MockExecutor::Succeeds("buffered".to_string())),
            Some(streamer),
        );
        AgentApiState::new(Arc::new(registry))
    }

    /// In-test streamer whose final chunk carries `metadata.usage` (CR-01), mirroring
    /// what `PaladinExecutionService`'s real streaming consumer does on the terminal
    /// provider chunk (D-18).
    struct MockStreamerWithUsage {
        text: String,
        usage: Option<TokenUsage>,
    }

    #[async_trait]
    impl StreamingExecutorPort for MockStreamerWithUsage {
        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            let (tx, rx) = tokio::sync::mpsc::channel(8);
            let text = self.text.clone();
            let usage = self.usage.clone();
            tokio::spawn(async move {
                let metadata = usage.map(|u| {
                    paladin_ports::output::paladin_port::ChunkMetadata::new().with_usage(u)
                });
                let _ = tx
                    .send(Ok(PaladinStreamChunk {
                        text,
                        is_final: true,
                        metadata,
                    }))
                    .await;
            });
            Ok(rx)
        }
    }

    // --- 40-04 (D-16, HTTP path): every agent handler hands the executor the
    // calling principal's ledger scope ------------------------------------

    use paladin_core::platform::container::principal::TenantId;
    use paladin_core::platform::container::run_scope::RunScope;
    use paladin_core::platform::container::treasury_ledger::LedgerScope;
    use std::sync::Mutex;

    /// A buffered executor that records the [`RunScope`] handed to
    /// `execute_scoped`, then answers like `MockExecutor::Succeeds`.
    #[derive(Default)]
    struct ScopeRecordingExecutor {
        recorded: Mutex<Option<RunScope>>,
    }

    impl ScopeRecordingExecutor {
        fn recorded_scope(&self) -> Option<RunScope> {
            self.recorded.lock().expect("mutex poisoned").clone()
        }
    }

    #[async_trait]
    impl PaladinExecutorPort for ScopeRecordingExecutor {
        async fn execute(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinResult, PaladinError> {
            Ok(PaladinResult::new(
                "scoped".to_string(),
                TokenUsage::new(5, 0),
                10,
                1,
                StopReason::Completed,
            ))
        }

        async fn execute_scoped(
            &self,
            paladin: &Paladin,
            input: &str,
            scope: &RunScope,
        ) -> Result<PaladinResult, PaladinError> {
            *self.recorded.lock().expect("mutex poisoned") = Some(scope.clone());
            self.execute(paladin, input).await
        }
    }

    /// A streamer that records the [`RunScope`] handed to
    /// `execute_stream_scoped`, then emits one final chunk.
    #[derive(Default)]
    struct ScopeRecordingStreamer {
        recorded: Mutex<Option<RunScope>>,
    }

    impl ScopeRecordingStreamer {
        fn recorded_scope(&self) -> Option<RunScope> {
            self.recorded.lock().expect("mutex poisoned").clone()
        }
    }

    #[async_trait]
    impl StreamingExecutorPort for ScopeRecordingStreamer {
        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            let (tx, rx) = tokio::sync::mpsc::channel(1);
            tokio::spawn(async move {
                let _ = tx
                    .send(Ok(PaladinStreamChunk {
                        text: "scoped".to_string(),
                        is_final: true,
                        metadata: None,
                    }))
                    .await;
            });
            Ok(rx)
        }

        async fn execute_stream_scoped(
            &self,
            paladin: &Paladin,
            input: &str,
            scope: &RunScope,
        ) -> Result<PaladinStream, PaladinError> {
            *self.recorded.lock().expect("mutex poisoned") = Some(scope.clone());
            self.execute_stream(paladin, input).await
        }
    }

    /// The `svc-a` key of tenant `acme` -- the calling principal every
    /// attribution test below expects to see on the ledger scope.
    fn svc_a_of_acme() -> Extension<Principal> {
        Extension(Principal::new(
            "svc-a",
            UserRole::User,
            TenantId::new("acme").unwrap(),
        ))
    }

    fn acme_svc_a_scope() -> LedgerScope {
        LedgerScope::new("acme", "svc-a")
    }

    fn execute_request(input: &str) -> Json<ExecuteRequest> {
        Json(ExecuteRequest {
            input: input.to_string(),
            timeout_seconds: None,
        })
    }

    /// State holding agent `id` backed by a scope-recording executor and,
    /// when `streaming`, a scope-recording streamer; returns both handles.
    fn state_with_scope_recording_agent(
        id: &str,
        streaming: bool,
    ) -> (
        AgentApiState,
        Arc<ScopeRecordingExecutor>,
        Arc<ScopeRecordingStreamer>,
    ) {
        let executor = Arc::new(ScopeRecordingExecutor::default());
        let streamer = Arc::new(ScopeRecordingStreamer::default());
        let registry = AgentRegistry::new();
        let executor_port: Arc<dyn PaladinExecutorPort> = executor.clone();
        let streamer_port: Option<Arc<dyn StreamingExecutorPort>> = if streaming {
            Some(streamer.clone())
        } else {
            None
        };
        registry.insert_with_streaming(id, test_agent(id), executor_port, streamer_port);
        (AgentApiState::new(Arc::new(registry)), executor, streamer)
    }

    /// T-40-16: `POST /agents/{id}/execute` hands the executor a scope whose
    /// `ledger_scope` is exactly the authenticated principal's `(tenant, id)`
    /// -- built from the `Principal`, never from the request body.
    #[tokio::test]
    async fn execute_agent_attributes_spend_to_the_callers_principal() {
        let (state, executor, _) = state_with_scope_recording_agent("a", false);

        let (status, _) = execute_agent(
            State(state),
            svc_a_of_acme(),
            Path("a".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("execute succeeds");
        assert_eq!(status, StatusCode::OK);

        let scope = executor
            .recorded_scope()
            .expect("execute_scoped must have been called");
        assert_eq!(scope.ledger_scope, Some(acme_svc_a_scope()));
        assert!(
            scope.run_id.is_none(),
            "a plain agent call carries no Platform run"
        );
    }

    #[tokio::test]
    async fn execute_agent_stream_attributes_spend_to_the_callers_principal() {
        let (state, executor, streamer) = state_with_scope_recording_agent("s", true);

        let response = execute_agent_stream(
            State(state),
            svc_a_of_acme(),
            Path("s".to_string()),
            execute_request("hi"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let scope = streamer
            .recorded_scope()
            .expect("execute_stream_scoped must have been called");
        assert_eq!(scope.ledger_scope, Some(acme_svc_a_scope()));
        assert!(
            executor.recorded_scope().is_none(),
            "the buffered executor is not consulted when a streamer exists"
        );
    }

    #[tokio::test]
    async fn execute_agent_stream_fallback_attributes_spend_to_the_callers_principal() {
        let (state, executor, streamer) = state_with_scope_recording_agent("f", false);

        let response = execute_agent_stream(
            State(state),
            svc_a_of_acme(),
            Path("f".to_string()),
            execute_request("hi"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let scope = executor
            .recorded_scope()
            .expect("the buffered fallback must call execute_scoped");
        assert_eq!(scope.ledger_scope, Some(acme_svc_a_scope()));
        assert!(streamer.recorded_scope().is_none());
    }

    #[tokio::test]
    async fn enqueue_job_attributes_spend_to_the_callers_principal() {
        let (state, executor, _) = state_with_scope_recording_agent("j", false);

        let (status, _) = enqueue_job(
            State(state),
            svc_a_of_acme(),
            Path("j".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("enqueue succeeds");
        assert_eq!(status, StatusCode::ACCEPTED);

        // The spawned task runs off the handler's future; wait for it.
        let mut recorded = None;
        for _ in 0..200 {
            recorded = executor.recorded_scope();
            if recorded.is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let scope = recorded.expect("the spawned job must call execute_scoped");
        assert_eq!(scope.ledger_scope, Some(acme_svc_a_scope()));
    }

    // --- 41-07 (D-18): the warnings an admission won ride the RunScope ------

    /// Admits every call and wins one allowance notice (a warn threshold was crossed).
    struct WarningAdmission;

    fn won_notice() -> AllowanceNotice {
        use paladin_core::platform::container::allowance::{
            AllowanceLimitKind, AllowanceScopeKind, AllowanceWarning,
        };
        use paladin_core::platform::container::cost::{Cost, CurrencyCode};

        let usd = CurrencyCode::new("USD").expect("USD is a valid currency code");
        AllowanceNotice {
            notice_id: "notice-1".to_string(),
            tenant_id: "acme".to_string(),
            api_key_id: Some("svc-a".to_string()),
            warning: AllowanceWarning {
                scope_kind: AllowanceScopeKind::ApiKey,
                limit_kind: AllowanceLimitKind::Lifetime,
                balance: Cost::new(80, usd.clone()),
                ceiling: Cost::new(100, usd),
                window_start: None,
                window_end: None,
                warn_at: 80,
            },
            run_id: None,
            recorded_at: chrono::Utc::now(),
            kind: Default::default(),
        }
    }

    #[async_trait]
    impl AllowanceAdmissionPort for WarningAdmission {
        async fn admit(
            &self,
            _subject: &RunAttribution,
            _run_id: Option<&RunId>,
        ) -> Result<Admission, AdmissionError> {
            Ok(Admission::none().with_notice(won_notice()))
        }
        async fn confirm(&self, _admission: &Admission) {}
        async fn abandon(&self, _admission: &Admission) {}
    }

    fn expected_warnings() -> Vec<paladin_core::platform::container::allowance::AllowanceWarning> {
        vec![won_notice().warning]
    }

    #[tokio::test]
    async fn execute_agent_threads_the_won_warning_into_the_run_scope() {
        let (state, executor, _) = state_with_scope_recording_agent("w", false);
        let state = state.with_treasurer(Arc::new(WarningAdmission));

        let (status, _) = execute_agent(
            State(state),
            svc_a_of_acme(),
            Path("w".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("execute succeeds");
        assert_eq!(status, StatusCode::OK);

        let scope = executor
            .recorded_scope()
            .expect("execute_scoped was called");
        assert_eq!(scope.allowance_warnings, expected_warnings());
    }

    #[tokio::test]
    async fn execute_agent_stream_threads_the_won_warning_into_the_run_scope() {
        let (state, _, streamer) = state_with_scope_recording_agent("w", true);
        let state = state.with_treasurer(Arc::new(WarningAdmission));

        let response = execute_agent_stream(
            State(state),
            svc_a_of_acme(),
            Path("w".to_string()),
            execute_request("hi"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let scope = streamer
            .recorded_scope()
            .expect("execute_stream_scoped was called");
        assert_eq!(scope.allowance_warnings, expected_warnings());
    }

    #[tokio::test]
    async fn enqueue_job_threads_the_won_warning_into_the_run_scope() {
        let (state, executor, _) = state_with_scope_recording_agent("w", false);
        let state = state.with_treasurer(Arc::new(WarningAdmission));

        let (status, _) = enqueue_job(
            State(state),
            svc_a_of_acme(),
            Path("w".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("enqueue succeeds");
        assert_eq!(status, StatusCode::ACCEPTED);

        let mut recorded = None;
        for _ in 0..200 {
            recorded = executor.recorded_scope();
            if recorded.is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let scope = recorded.expect("the spawned job must call execute_scoped");
        assert_eq!(scope.allowance_warnings, expected_warnings());
    }

    /// No Treasurer (or no warning won): the scope carries no warning, exactly as before.
    #[tokio::test]
    async fn execute_agent_without_a_won_warning_leaves_the_scope_warning_free() {
        let (state, executor, _) = state_with_scope_recording_agent("w", false);

        let (status, _) = execute_agent(
            State(state),
            svc_a_of_acme(),
            Path("w".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("execute succeeds");
        assert_eq!(status, StatusCode::OK);

        let scope = executor
            .recorded_scope()
            .expect("execute_scoped was called");
        assert!(scope.allowance_warnings.is_empty());
    }

    /// D-03/D-16: with auth disabled the middleware attaches the open-access
    /// principal, so spend settles under `(open-access, anonymous)` -- a real
    /// principal, never the unattributed sentinel.
    #[tokio::test]
    async fn open_access_execute_attributes_spend_to_the_open_access_tenant() {
        let (state, executor, _) = state_with_scope_recording_agent("o", false);
        // `AgentApiState::new` carries the default (disabled) auth config.
        let app = agent_router(state);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/agents/o/execute")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"input":"hi"}"#))
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(response.status(), StatusCode::OK);

        let scope = executor
            .recorded_scope()
            .expect("execute_scoped must have been called");
        let ledger_scope = scope
            .ledger_scope
            .expect("open access still carries a scope");
        assert_eq!(
            ledger_scope,
            LedgerScope::new(TenantId::OPEN_ACCESS, "anonymous")
        );
        assert!(!ledger_scope.is_unattributed());
    }

    // --- 41-04 (D-06, D-07, D-10, C4): the three HTTP agent routes that start
    // spend are gated by one admission helper -----------------------------

    use paladin_core::platform::container::allowance::{
        AllowanceLimitKind, AllowanceNotice, AllowanceRefusal,
    };
    use paladin_core::platform::container::principal::RunAttribution;
    use paladin_core::platform::container::run::RunId;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// An executor that counts every call (buffered or scoped) and answers like
    /// `MockExecutor::Succeeds`; a refused caller must leave the count at zero.
    #[derive(Default)]
    struct CountingExecutor {
        calls: AtomicUsize,
    }

    #[async_trait]
    impl PaladinExecutorPort for CountingExecutor {
        async fn execute(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinResult, PaladinError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(PaladinResult::new(
                "counted".to_string(),
                TokenUsage::new(5, 0),
                10,
                1,
                StopReason::Completed,
            ))
        }
    }

    /// A streamer that counts every call and emits one final chunk.
    #[derive(Default)]
    struct CountingStreamer {
        calls: AtomicUsize,
    }

    #[async_trait]
    impl StreamingExecutorPort for CountingStreamer {
        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let (tx, rx) = tokio::sync::mpsc::channel(1);
            tokio::spawn(async move {
                let _ = tx
                    .send(Ok(PaladinStreamChunk {
                        text: "counted".to_string(),
                        is_final: true,
                        metadata: None,
                    }))
                    .await;
            });
            Ok(rx)
        }
    }

    fn window_refusal() -> AllowanceRefusal {
        use chrono::TimeZone;
        use paladin_core::platform::container::allowance::AllowanceScopeKind;
        use paladin_core::platform::container::cost::{Cost, CurrencyCode};
        let usd = CurrencyCode::new("USD").expect("USD");
        let at = |day, hour| {
            chrono::Utc
                .with_ymd_and_hms(2026, 10, day, hour, 0, 0)
                .single()
                .expect("instant")
        };
        AllowanceRefusal {
            scope_kind: AllowanceScopeKind::ApiKey,
            limit_kind: AllowanceLimitKind::Window,
            balance: Cost::new(2_500_000_000, usd.clone()),
            ceiling: Cost::new(2_500_000_000, usd),
            window: Some((at(3, 0), at(4, 0))),
            evaluated_at: at(3, 23),
        }
    }

    /// Admits are refused with a window `allowance_exhausted`.
    struct RefusingAdmission;

    #[async_trait]
    impl AllowanceAdmissionPort for RefusingAdmission {
        async fn admit(
            &self,
            _subject: &RunAttribution,
            _run_id: Option<&RunId>,
        ) -> Result<Admission, AdmissionError> {
            Err(AdmissionError::Refused(window_refusal()))
        }
        async fn confirm(&self, _admission: &Admission) {}
        async fn abandon(&self, _admission: &Admission) {}
    }

    /// The allowance check itself fails (a ledger outage): fail closed (D-10).
    struct FailingAdmission;

    #[async_trait]
    impl AllowanceAdmissionPort for FailingAdmission {
        async fn admit(
            &self,
            _subject: &RunAttribution,
            _run_id: Option<&RunId>,
        ) -> Result<Admission, AdmissionError> {
            Err(AdmissionError::Backend {
                message: "ledger unreachable: secret-detail".to_string(),
            })
        }
        async fn confirm(&self, _admission: &Admission) {}
        async fn abandon(&self, _admission: &Admission) {}
    }

    /// Admits every call and records each `admit` subject / run id and each
    /// `confirm` / `abandon`.
    #[derive(Default)]
    struct RecordingAdmission {
        admits: Mutex<Vec<(RunAttribution, Option<RunId>)>>,
        confirms: AtomicUsize,
        abandons: AtomicUsize,
    }

    #[async_trait]
    impl AllowanceAdmissionPort for RecordingAdmission {
        async fn admit(
            &self,
            subject: &RunAttribution,
            run_id: Option<&RunId>,
        ) -> Result<Admission, AdmissionError> {
            self.admits
                .lock()
                .expect("mutex poisoned")
                .push((subject.clone(), run_id.cloned()));
            Ok(Admission::none())
        }
        async fn confirm(&self, _admission: &Admission) {
            self.confirms.fetch_add(1, Ordering::SeqCst);
        }
        async fn abandon(&self, _admission: &Admission) {
            self.abandons.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// State holding agent `id` backed by a counting executor (and, when `streaming`,
    /// a counting streamer), gated by `treasurer`.
    fn gated_state(
        id: &str,
        streaming: bool,
        treasurer: Arc<dyn AllowanceAdmissionPort>,
    ) -> (AgentApiState, Arc<CountingExecutor>, Arc<CountingStreamer>) {
        let executor = Arc::new(CountingExecutor::default());
        let streamer = Arc::new(CountingStreamer::default());
        let registry = AgentRegistry::new();
        let executor_port: Arc<dyn PaladinExecutorPort> = executor.clone();
        let streamer_port: Option<Arc<dyn StreamingExecutorPort>> = if streaming {
            Some(streamer.clone())
        } else {
            None
        };
        registry.insert_with_streaming(id, test_agent(id), executor_port, streamer_port);
        let state = AgentApiState::new(Arc::new(registry)).with_treasurer(treasurer);
        (state, executor, streamer)
    }

    #[tokio::test]
    async fn execute_refused_by_the_treasurer_is_429_and_never_executes() {
        let (state, executor, _) = gated_state("a", false, Arc::new(RefusingAdmission));

        let err = execute_agent(
            State(state),
            svc_a_of_acme(),
            Path("a".to_string()),
            execute_request("hi"),
        )
        .await
        .expect_err("an exhausted caller is refused");

        assert_eq!(err.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(err.retry_after(), Some(3_600));
        assert_eq!(err.to_body()["error"]["code"], "allowance_exhausted");
        assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn stream_refused_by_the_treasurer_is_429_and_never_executes() {
        for streaming in [true, false] {
            let (state, executor, streamer) =
                gated_state("s", streaming, Arc::new(RefusingAdmission));

            let response = execute_agent_stream(
                State(state),
                svc_a_of_acme(),
                Path("s".to_string()),
                execute_request("hi"),
            )
            .await;

            assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
            assert_eq!(
                response
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok()),
                Some("3600")
            );
            let content_type = response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_string();
            assert!(
                content_type.starts_with("application/json"),
                "a refusal is a plain JSON response, never an SSE stream: {content_type}"
            );
            let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body reads");
            let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json body");
            assert_eq!(body["error"]["code"], "allowance_exhausted");
            assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
            assert_eq!(streamer.calls.load(Ordering::SeqCst), 0);
        }
    }

    #[tokio::test]
    async fn jobs_refused_by_the_treasurer_is_429_without_a_job() {
        let (state, executor, _) = gated_state("j", false, Arc::new(RefusingAdmission));
        let jobs = Arc::clone(&state.jobs);

        let err = enqueue_job(
            State(state),
            svc_a_of_acme(),
            Path("j".to_string()),
            execute_request("hi"),
        )
        .await
        .expect_err("an exhausted caller is refused");

        assert_eq!(err.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(err.to_body()["error"]["code"], "allowance_exhausted");
        assert!(
            err.to_body().to_string().find("job_id").is_none(),
            "a refused caller is never handed a job id"
        );
        assert!(jobs.is_empty(), "no job is created for refused work");
        // Give a (wrongly) spawned task the chance to run before asserting.
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn agent_routes_fail_closed_when_the_allowance_check_fails() {
        let (state, executor, streamer) = gated_state("f", true, Arc::new(FailingAdmission));
        let jobs = Arc::clone(&state.jobs);

        let err = execute_agent(
            State(state.clone()),
            svc_a_of_acme(),
            Path("f".to_string()),
            execute_request("hi"),
        )
        .await
        .expect_err("fail closed");
        assert_eq!(err.status(), StatusCode::INTERNAL_SERVER_ERROR);
        // T-41-21: the backend detail never reaches the client.
        assert!(!err.to_body().to_string().contains("secret-detail"));

        let response = execute_agent_stream(
            State(state.clone()),
            svc_a_of_acme(),
            Path("f".to_string()),
            execute_request("hi"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

        let err = enqueue_job(
            State(state),
            svc_a_of_acme(),
            Path("f".to_string()),
            execute_request("hi"),
        )
        .await
        .expect_err("fail closed");
        assert_eq!(err.status(), StatusCode::INTERNAL_SERVER_ERROR);

        assert!(jobs.is_empty());
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
        assert_eq!(streamer.calls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn admitted_agent_call_passes_the_callers_attribution_and_confirms() {
        let recording = Arc::new(RecordingAdmission::default());
        let (state, executor, _) = gated_state("ok", false, recording.clone());

        let (status, _) = execute_agent(
            State(state),
            svc_a_of_acme(),
            Path("ok".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("an admitted caller runs");

        assert_eq!(status, StatusCode::OK);
        assert_eq!(executor.calls.load(Ordering::SeqCst), 1);
        let admits = recording.admits.lock().expect("mutex poisoned");
        assert_eq!(admits.len(), 1);
        assert_eq!(
            admits[0].0,
            RunAttribution::new(TenantId::new("acme").unwrap(), "svc-a")
        );
        assert_eq!(admits[0].1, None, "the agent path has no run id");
        assert_eq!(recording.confirms.load(Ordering::SeqCst), 1);
        assert_eq!(recording.abandons.load(Ordering::SeqCst), 0);
    }

    fn state_with_streaming_usage_agent(
        id: &str,
        text: &str,
        usage: Option<TokenUsage>,
    ) -> AgentApiState {
        let registry = AgentRegistry::new();
        let streamer: Arc<dyn StreamingExecutorPort> = Arc::new(MockStreamerWithUsage {
            text: text.to_string(),
            usage,
        });
        registry.insert_with_streaming(
            id,
            test_agent(id),
            Arc::new(MockExecutor::Succeeds("buffered".to_string())),
            Some(streamer),
        );
        AgentApiState::new(Arc::new(registry))
    }

    #[tokio::test]
    async fn stream_emits_chunk_events_then_done() {
        let state = state_with_streaming_agent("r", vec!["Hel".to_string(), "lo".to_string()]);
        let response = execute_agent_stream(
            State(state),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = read_body(response).await;
        assert!(
            body.contains("event: chunk"),
            "expected chunk events: {body}"
        );
        assert!(body.contains(r#"{"text":"Hel"}"#), "first chunk: {body}");
        assert!(body.contains(r#"{"text":"lo"}"#), "second chunk: {body}");
        assert!(
            body.contains("event: done"),
            "expected a done event: {body}"
        );
    }

    /// CR-01: D-18 requires the SSE run-stream AND paladin-web streaming responses to
    /// forward the terminal chunk's usage. The `done` event must carry a `usage` object
    /// (same six-key `TokenUsageResponse` shape as the non-streaming `ExecuteResponse`)
    /// when the final chunk's metadata reports it.
    #[tokio::test]
    async fn stream_done_event_carries_usage_when_final_chunk_reports_it() {
        let usage = TokenUsage::new(11, 4).with_reasoning(2);
        let state = state_with_streaming_usage_agent("r", "done text", Some(usage));
        let response = execute_agent_stream(
            State(state),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = read_body(response).await;
        assert!(
            body.contains("event: done"),
            "expected a done event: {body}"
        );
        let data_line = body
            .lines()
            .find(|line| line.starts_with("data:") && line.contains("\"usage\""))
            .unwrap_or_else(|| panic!("expected a data: line with usage: {body}"));
        let payload: serde_json::Value =
            serde_json::from_str(data_line.trim_start_matches("data:").trim())
                .expect("done event data is valid JSON");
        assert_eq!(payload["done"], true);
        let usage = payload.get("usage").expect("usage object present");
        assert_eq!(usage["prompt_tokens"], 11);
        assert_eq!(usage["completion_tokens"], 4);
        assert_eq!(usage["total_tokens"], 15);
        assert_eq!(usage["reasoning_tokens"], 2);
        assert!(usage["cache_read_tokens"].is_null());
        assert!(usage["cache_write_tokens"].is_null());
    }

    /// D-17: a final chunk whose metadata carries no usage must never fabricate one --
    /// the `done` event's `usage` key stays `null`.
    #[tokio::test]
    async fn stream_done_event_usage_is_null_when_final_chunk_has_none() {
        let state = state_with_streaming_usage_agent("r", "done text", None);
        let response = execute_agent_stream(
            State(state),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = read_body(response).await;
        let data_line = body
            .lines()
            .find(|line| line.starts_with("data:") && line.contains("\"done\":true"))
            .unwrap_or_else(|| panic!("expected a done data: line: {body}"));
        let payload: serde_json::Value =
            serde_json::from_str(data_line.trim_start_matches("data:").trim())
                .expect("done event data is valid JSON");
        assert!(payload["usage"].is_null());
    }

    #[tokio::test]
    async fn stream_falls_back_to_buffered_when_no_streamer() {
        // Agent registered without a streaming handle (MockExecutor returns "buffered").
        let state = state_with_agent("r", MockExecutor::Succeeds("buffered".to_string()));
        let response = execute_agent_stream(
            State(state),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = read_body(response).await;
        assert!(
            body.contains(r#"{"text":"buffered"}"#),
            "fallback chunk: {body}"
        );
        assert!(
            body.contains("event: done"),
            "expected a done event: {body}"
        );
    }

    #[tokio::test]
    async fn stream_unknown_id_returns_404() {
        let state = state_with_agent("r", MockExecutor::Succeeds("x".to_string()));
        let response = execute_agent_stream(
            State(state),
            admin(),
            Path("missing".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    /// A streamer that emits one chunk then stalls (never sends a final marker).
    struct StallStreamer;

    #[async_trait]
    impl StreamingExecutorPort for StallStreamer {
        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            let (tx, rx) = tokio::sync::mpsc::channel(8);
            tokio::spawn(async move {
                let _ = tx
                    .send(Ok(PaladinStreamChunk {
                        text: "partial".to_string(),
                        is_final: false,
                        metadata: None,
                    }))
                    .await;
                // Hold the sender open without finalizing, forcing a timeout.
                tokio::time::sleep(Duration::from_secs(60)).await;
            });
            Ok(rx)
        }
    }

    #[tokio::test]
    async fn execute_times_out_with_504() {
        let registry = AgentRegistry::new();
        registry.insert("r", test_agent("r"), Arc::new(MockExecutor::Slow));
        let state = AgentApiState::new(Arc::new(registry));

        let err = execute_agent(
            State(state),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: Some(1), // 1s; the Slow executor sleeps 60s
            }),
        )
        .await
        .unwrap_err();
        assert_eq!(err.status(), StatusCode::GATEWAY_TIMEOUT);
    }

    #[tokio::test]
    async fn execute_zero_timeout_is_400() {
        let state = state_with_agent("r", MockExecutor::Succeeds("ok".to_string()));
        let err = execute_agent(
            State(state),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: Some(0),
            }),
        )
        .await
        .unwrap_err();
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn stream_times_out_with_terminal_error_event() {
        let registry = AgentRegistry::new();
        let streamer: Arc<dyn StreamingExecutorPort> = Arc::new(StallStreamer);
        registry.insert_with_streaming(
            "r",
            test_agent("r"),
            Arc::new(MockExecutor::Succeeds("x".to_string())),
            Some(streamer),
        );
        let state = AgentApiState::new(Arc::new(registry));

        let response = execute_agent_stream(
            State(state),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: Some(1),
            }),
        )
        .await;

        let body = read_body(response).await;
        assert!(
            body.contains("partial"),
            "should emit the partial chunk: {body}"
        );
        assert!(
            body.contains("event: error") && body.contains("timed out"),
            "should emit a terminal timeout error event: {body}"
        );
    }

    /// Poll a job until it leaves `running` (or give up), returning the final record body.
    async fn poll_job(state: &AgentApiState, agent_id: &str, job_id: &str) -> serde_json::Value {
        for _ in 0..50 {
            let (status, Json(body)) = get_job_scoped(
                State(state.clone()),
                admin(),
                Path((agent_id.to_string(), job_id.to_string())),
            )
            .await
            .expect("job lookup ok");
            assert_eq!(status, StatusCode::OK);
            if body["status"] != "running" {
                return body;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("job did not reach a terminal state in time");
    }

    #[tokio::test]
    async fn job_enqueue_completes_with_result() {
        let state = state_with_agent("r", MockExecutor::Succeeds("done".to_string()));

        let (status, Json(body)) = enqueue_job(
            State(state.clone()),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await
        .expect("accepted");
        assert_eq!(status, StatusCode::ACCEPTED);
        let job_id = body["job_id"].as_str().expect("job_id present").to_string();

        let record = poll_job(&state, "r", &job_id).await;
        assert_eq!(record["status"], "completed");
        assert_eq!(record["result"]["output"], "done");
    }

    #[tokio::test]
    async fn job_enqueue_unknown_agent_returns_404() {
        let state = state_with_agent("r", MockExecutor::Succeeds("x".to_string()));
        let err = enqueue_job(
            State(state),
            admin(),
            Path("missing".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await
        .unwrap_err();
        assert_eq!(err.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn get_job_unknown_returns_404() {
        let state = state_with_agent("r", MockExecutor::Succeeds("x".to_string()));
        let err = get_job_scoped(
            State(state),
            admin(),
            Path(("r".to_string(), "no-such-job".to_string())),
        )
        .await
        .unwrap_err();
        assert_eq!(err.status(), StatusCode::NOT_FOUND);
    }

    /// PD-05-3: the unscoped `get_job` is no longer routed but stays published for
    /// embedders that mount it themselves; its behavior is unchanged (any caller, any
    /// agent id, including a job nobody owns).
    #[tokio::test]
    async fn unscoped_get_job_is_kept_for_embedders() {
        let state = state_with_agent("r", MockExecutor::Succeeds("x".to_string()));
        let legacy_id = state.jobs.create();

        let (status, Json(body)) = get_job(
            State(state.clone()),
            Path(("any-agent".to_string(), legacy_id)),
        )
        .await
        .expect("unscoped lookup ok");
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "running");

        let err = get_job(
            State(state),
            Path(("r".to_string(), "no-such-job".to_string())),
        )
        .await
        .unwrap_err();
        assert_eq!(err.status(), StatusCode::NOT_FOUND);
    }

    // --- Scoped job polls (TENANT-07, ADR-0063) -------------------------------------

    /// Tenant-scoped `Principal` (role `User`) for the job-poll router tests.
    fn tenant_user(id: &str, tenant: &str) -> Principal {
        Principal::new(
            id,
            UserRole::User,
            paladin_core::platform::container::principal::TenantId::new(tenant)
                .expect("valid tenant"),
        )
    }

    /// Auth-enabled state with agents `r` and `other-agent`, keys `owner-key` (acme
    /// `svc-a`), `peer-key` (acme `svc-a2`), `foreign-key` (globex) and `admin-key` (Admin),
    /// and a job store retaining `capacity` jobs.
    fn job_poll_state(capacity: usize) -> AgentApiState {
        let registry = AgentRegistry::new();
        for id in ["r", "other-agent"] {
            registry.insert(
                id,
                test_agent(id),
                Arc::new(MockExecutor::Succeeds("done".to_string())),
            );
        }
        let mut api_keys = std::collections::HashMap::new();
        api_keys.insert("owner-key".to_string(), tenant_user("svc-a", "acme"));
        api_keys.insert("peer-key".to_string(), tenant_user("svc-a2", "acme"));
        api_keys.insert("foreign-key".to_string(), tenant_user("svc-g", "globex"));
        api_keys.insert(
            "admin-key".to_string(),
            Principal::new(
                "svc-admin",
                UserRole::Admin,
                paladin_core::platform::container::principal::TenantId::new("ops")
                    .expect("valid tenant"),
            ),
        );
        let mut state =
            AgentApiState::new(Arc::new(registry)).with_auth(crate::agent_auth::AgentAuthConfig {
                enabled: true,
                api_keys,
                token_verifier: None,
                bearer_tenant: None,
            });
        state.jobs = Arc::new(JobStore::new(capacity));
        state
    }

    /// What a client can observe of a response: status, headers (sorted, minus the derived
    /// `content-length`) and body text.
    #[derive(Debug, PartialEq)]
    struct Observed {
        status: StatusCode,
        headers: Vec<(String, String)>,
        body: String,
    }

    async fn observe(response: axum::response::Response) -> Observed {
        let status = response.status();
        let mut headers: Vec<(String, String)> = response
            .headers()
            .iter()
            .filter(|(name, _)| name.as_str() != "content-length")
            .map(|(name, value)| {
                (
                    name.as_str().to_string(),
                    value.to_str().unwrap_or_default().to_string(),
                )
            })
            .collect();
        headers.sort();
        Observed {
            status,
            headers,
            body: read_body(response).await,
        }
    }

    /// Send `method uri` through `app` as `key` with optional extra headers.
    async fn send_as(
        app: &Router,
        method: &str,
        uri: &str,
        key: &str,
        extra: &[(&str, &str)],
    ) -> Observed {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("x-api-key", key)
            .header("content-type", "application/json");
        for (name, value) in extra {
            builder = builder.header(*name, *value);
        }
        let body = if method == "POST" {
            Body::from(r#"{"input":"hi"}"#)
        } else {
            Body::empty()
        };
        let response = app
            .clone()
            .oneshot(builder.body(body).expect("request builds"))
            .await
            .expect("router responds");
        observe(response).await
    }

    /// Enqueue a job on `agent` as `key` and return its id.
    async fn enqueue_as(app: &Router, agent: &str, key: &str) -> String {
        let observed = send_as(app, "POST", &format!("/v1/agents/{agent}/jobs"), key, &[]).await;
        assert_eq!(observed.status, StatusCode::ACCEPTED, "{observed:?}");
        let body: serde_json::Value = serde_json::from_str(&observed.body).expect("json body");
        body["job_id"].as_str().expect("job_id").to_string()
    }

    /// The `404` answer for a poll of a job that does not exist, as `key` under `agent`.
    async fn unknown_job_answer(app: &Router, agent: &str, key: &str) -> Observed {
        send_as(
            app,
            "GET",
            &format!("/v1/agents/{agent}/jobs/no-such-job-9f3a"),
            key,
            &[],
        )
        .await
    }

    /// Assert a poll of `job_id` as `key` under `agent` is byte-for-byte the unknown-job
    /// `404` (status, headers, and body after swapping the job ids).
    async fn assert_poll_is_the_unknown_job_404(
        app: &Router,
        agent: &str,
        job_id: &str,
        key: &str,
        extra: &[(&str, &str)],
    ) {
        let mut hidden = send_as(
            app,
            "GET",
            &format!("/v1/agents/{agent}/jobs/{job_id}"),
            key,
            extra,
        )
        .await;
        assert_eq!(hidden.status, StatusCode::NOT_FOUND, "{hidden:?}");
        hidden.body = hidden.body.replace(job_id, "no-such-job-9f3a");
        let unknown = unknown_job_answer(app, agent, key).await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
        assert_eq!(hidden, unknown, "hidden job must equal unknown job");
        assert!(
            hidden.body.contains("unknown job 'no-such-job-9f3a'"),
            "{hidden:?}"
        );
    }

    #[tokio::test]
    async fn job_poll_is_scoped_to_the_enqueuing_agent_and_tenant() {
        let (app, _api) = versioned_agent_parts(job_poll_state(16));
        let job_id = enqueue_as(&app, "r", "owner-key").await;
        let uri = format!("/v1/agents/r/jobs/{job_id}");

        for key in ["owner-key", "admin-key"] {
            let observed = send_as(&app, "GET", &uri, key, &[]).await;
            assert_eq!(observed.status, StatusCode::OK, "{key}: {observed:?}");
        }
        assert_poll_is_the_unknown_job_404(&app, "r", &job_id, "foreign-key", &[]).await;
    }

    #[tokio::test]
    async fn job_poll_matrix_scopes_by_agent_and_tenant_with_an_admin_bypass() {
        let (app, _api) = versioned_agent_parts(job_poll_state(16));
        let job_id = enqueue_as(&app, "r", "owner-key").await;

        // 200: the enqueuing key, a second key of the owner tenant, and the Admin on
        // both the enqueuing agent and another agent id (full bypass, PD-05-2).
        for (agent, key) in [
            ("r", "owner-key"),
            ("r", "peer-key"),
            ("r", "admin-key"),
            ("other-agent", "admin-key"),
        ] {
            let observed = send_as(
                &app,
                "GET",
                &format!("/v1/agents/{agent}/jobs/{job_id}"),
                key,
                &[],
            )
            .await;
            assert_eq!(
                observed.status,
                StatusCode::OK,
                "{agent}/{key}: {observed:?}"
            );
            let body: serde_json::Value = serde_json::from_str(&observed.body).expect("json");
            assert!(body["status"].is_string(), "{agent}/{key}: {observed:?}");
        }

        // 404 equal to unknown: another tenant, and the owner tenant under another agent.
        for (agent, key) in [("r", "foreign-key"), ("other-agent", "owner-key")] {
            assert_poll_is_the_unknown_job_404(&app, agent, &job_id, key, &[]).await;
        }
    }

    #[tokio::test]
    async fn evicted_job_poll_is_404_for_every_role() {
        let (app, _api) = versioned_agent_parts(job_poll_state(1));
        let first = enqueue_as(&app, "r", "owner-key").await;
        let _second = enqueue_as(&app, "r", "owner-key").await; // evicts `first`

        for key in ["owner-key", "admin-key"] {
            assert_poll_is_the_unknown_job_404(&app, "r", &first, key, &[]).await;
        }
    }

    #[tokio::test]
    async fn job_poll_ignores_tenant_hints() {
        let (app, _api) = versioned_agent_parts(job_poll_state(16));
        let job_id = enqueue_as(&app, "r", "owner-key").await;

        // A foreign key claiming the owner's tenant by header and query is still hidden.
        let hinted = format!("/v1/agents/r/jobs/{job_id}?tenant_id=acme&tenant=acme");
        let mut hidden = send_as(
            &app,
            "GET",
            &hinted,
            "foreign-key",
            &[("x-tenant-id", "acme"), ("x-paladin-tenant", "acme")],
        )
        .await;
        assert_eq!(hidden.status, StatusCode::NOT_FOUND, "{hidden:?}");
        hidden.body = hidden.body.replace(&job_id, "no-such-job-9f3a");

        let unknown = send_as(
            &app,
            "GET",
            "/v1/agents/r/jobs/no-such-job-9f3a",
            "foreign-key",
            &[],
        )
        .await;
        assert_eq!(hidden, unknown);

        // And the owner is not locked out by a contradicting hint.
        let owner = send_as(
            &app,
            "GET",
            &hinted,
            "owner-key",
            &[("x-tenant-id", "globex")],
        )
        .await;
        assert_eq!(owner.status, StatusCode::OK, "{owner:?}");
    }

    #[tokio::test]
    async fn job_times_out() {
        let registry = AgentRegistry::new();
        registry.insert("r", test_agent("r"), Arc::new(MockExecutor::Slow));
        let state = AgentApiState::new(Arc::new(registry));

        let (status, Json(body)) = enqueue_job(
            State(state.clone()),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: Some(1),
            }),
        )
        .await
        .expect("accepted");
        assert_eq!(status, StatusCode::ACCEPTED);
        let job_id = body["job_id"].as_str().unwrap().to_string();

        let record = poll_job(&state, "r", &job_id).await;
        assert_eq!(record["status"], "timed_out");
    }

    #[tokio::test]
    async fn execute_success_returns_200_with_output_and_metadata() {
        let state = state_with_agent("r", MockExecutor::Succeeds("done".to_string()));
        let (status, Json(body)) = execute_agent(
            State(state),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await
        .expect("ok");

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["output"], "done");
        assert_eq!(body["usage"]["total_tokens"], 5);
        assert_eq!(body["execution_time_ms"], 10);
        assert_eq!(body["loop_count"], 1);
        assert_eq!(body["stop_reason"], "completed");
    }

    #[tokio::test]
    async fn execute_unknown_id_returns_404() {
        let state = state_with_agent("r", MockExecutor::Succeeds("done".to_string()));
        let err = execute_agent(
            State(state),
            admin(),
            Path("missing".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await
        .unwrap_err();

        assert_eq!(err.status(), StatusCode::NOT_FOUND);
        assert_eq!(err.to_body()["error"]["code"], "not_found");
    }

    #[tokio::test]
    async fn execute_executor_error_returns_502() {
        let state = state_with_agent("r", MockExecutor::Fails("upstream down".to_string()));
        let err = execute_agent(
            State(state),
            admin(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await
        .unwrap_err();

        assert_eq!(err.status(), StatusCode::BAD_GATEWAY);
        let body = err.to_body();
        assert_eq!(body["error"]["code"], "bad_gateway");
        assert_eq!(body["error"]["message"], "Execution error: upstream down");
    }

    #[tokio::test]
    async fn execute_invalid_body_returns_400_through_router() {
        let state = state_with_agent("r", MockExecutor::Succeeds("done".to_string()));
        // Use the real router so the (default-disabled) auth layer attaches a principal;
        // the malformed body must still be rejected with 400 by the JSON extractor.
        let app = agent_router(state);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/agents/r/execute")
                    .header("content-type", "application/json")
                    .body(Body::from("{ not valid json "))
                    .expect("request builds"),
            )
            .await
            .expect("router responds");

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    use crate::agent_registry::{ProvisionError, ProvisionedAgent};

    /// Configurable in-test provisioner.
    enum MockProvisioner {
        Succeeds,
        Fails(String),
    }

    #[async_trait]
    impl AgentProvisioner for MockProvisioner {
        async fn provision(&self, spec: &AgentSpec) -> Result<ProvisionedAgent, ProvisionError> {
            match self {
                MockProvisioner::Succeeds => {
                    let data = PaladinData {
                        system_prompt: spec.system_prompt.clone(),
                        name: spec.name.clone(),
                        model: spec.model.clone(),
                        ..Default::default()
                    };
                    let paladin = Paladin::new(data, Some(spec.id.clone()));
                    let executor: Arc<dyn PaladinExecutorPort> =
                        Arc::new(MockExecutor::Succeeds("ok".to_string()));
                    Ok(ProvisionedAgent {
                        paladin,
                        executor,
                        streamer: None,
                    })
                }
                MockProvisioner::Fails(message) => Err(ProvisionError::Failed(message.clone())),
            }
        }
    }

    fn sample_spec(id: &str) -> AgentSpec {
        AgentSpec {
            id: id.to_string(),
            name: "Researcher".to_string(),
            model: "gpt-4o-mini".to_string(),
            system_prompt: "You research topics.".to_string(),
            temperature: None,
            stop_words: vec![],
            timeout_seconds: None,
            allowed_roles: vec![],
        }
    }

    /// State with an empty registry and the given provisioner.
    fn state_with_provisioner(provisioner: MockProvisioner) -> AgentApiState {
        AgentApiState::new(Arc::new(AgentRegistry::new())).with_provisioner(Arc::new(provisioner))
    }

    #[tokio::test]
    async fn register_success_returns_201_and_is_retrievable() {
        let state = state_with_provisioner(MockProvisioner::Succeeds);

        let (status, Json(body)) =
            register_agent(State(state.clone()), admin(), Json(sample_spec("new")))
                .await
                .expect("created");
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body["id"], "new");
        assert_eq!(body["name"], "Researcher");

        // The shared registry now resolves the new agent.
        let (status, _) = describe_agent(State(state), Path("new".to_string()))
            .await
            .expect("ok");
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn register_duplicate_id_returns_409() {
        let state = state_with_provisioner(MockProvisioner::Succeeds);
        // First registration succeeds.
        let _ = register_agent(State(state.clone()), admin(), Json(sample_spec("dup"))).await;
        // Second with the same id conflicts.
        let err = register_agent(State(state), admin(), Json(sample_spec("dup")))
            .await
            .unwrap_err();
        assert_eq!(err.status(), StatusCode::CONFLICT);
        assert_eq!(err.to_body()["error"]["code"], "conflict");
    }

    #[tokio::test]
    async fn register_provision_failure_returns_422() {
        let state = state_with_provisioner(MockProvisioner::Fails("no such model".to_string()));
        let err = register_agent(State(state), admin(), Json(sample_spec("x")))
            .await
            .unwrap_err();
        assert_eq!(err.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            err.to_body()["error"]["message"],
            "provisioning failed: no such model"
        );
    }

    #[tokio::test]
    async fn register_without_provisioner_returns_501() {
        // No provisioner wired: registration must fail closed, not panic.
        let state = AgentApiState::new(Arc::new(AgentRegistry::new()));
        let err = register_agent(State(state), admin(), Json(sample_spec("x")))
            .await
            .unwrap_err();
        assert_eq!(err.status(), StatusCode::NOT_IMPLEMENTED);
    }

    #[tokio::test]
    async fn register_invalid_body_returns_400_through_router() {
        let state = state_with_provisioner(MockProvisioner::Succeeds);
        // Use the real router so the (default-disabled) auth layer attaches a principal.
        let app = agent_router(state);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/agents")
                    .header("content-type", "application/json")
                    .body(Body::from("{ not valid json "))
                    .expect("request builds"),
            )
            .await
            .expect("router responds");

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn deregister_known_id_returns_204_then_404() {
        let state = registry_state(vec![("r", test_agent("Researcher"))]);

        let result = deregister_agent(State(state.clone()), admin(), Path("r".to_string())).await;
        match result {
            Ok(status) => assert_eq!(status, StatusCode::NO_CONTENT),
            Err(e) => panic!("expected 204, got {:?}", e.status()),
        }

        // The agent is gone afterward.
        let err = describe_agent(State(state), Path("r".to_string()))
            .await
            .unwrap_err();
        assert_eq!(err.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn deregister_unknown_id_returns_404() {
        let state = AgentApiState::new(Arc::new(AgentRegistry::new()));
        let result = deregister_agent(State(state), admin(), Path("missing".to_string())).await;
        match result {
            Err(e) => assert_eq!(e.status(), StatusCode::NOT_FOUND),
            Ok(other) => panic!("expected 404, got {other:?}"),
        }
    }

    // --- Authorization (per-agent allowed_roles + admin gate) ---

    /// State with one agent restricted to the given roles.
    fn state_with_restricted_agent(id: &str, roles: Vec<UserRole>) -> AgentApiState {
        let registry = AgentRegistry::new();
        registry.insert_entry(
            id.to_string(),
            AgentEntry {
                paladin: test_agent(id),
                executor: Arc::new(MockExecutor::Succeeds("ok".to_string())),
                streamer: None,
                timeout_secs: None,
                allowed_roles: roles,
            },
        );
        AgentApiState::new(Arc::new(registry))
    }

    #[tokio::test]
    async fn execute_forbidden_for_disallowed_role() {
        let state = state_with_restricted_agent("r", vec![UserRole::Admin]);
        let err = execute_agent(
            State(state),
            user(), // role User, not in [Admin]
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await
        .unwrap_err();
        assert_eq!(err.status(), StatusCode::FORBIDDEN);
        assert_eq!(err.to_body()["error"]["code"], "forbidden");
    }

    #[tokio::test]
    async fn execute_allowed_for_listed_role() {
        let state = state_with_restricted_agent("r", vec![UserRole::User]);
        let (status, _) = execute_agent(
            State(state),
            user(),
            Path("r".to_string()),
            Json(ExecuteRequest {
                input: "hi".to_string(),
                timeout_seconds: None,
            }),
        )
        .await
        .expect("ok");
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn register_forbidden_for_non_admin() {
        let state = state_with_provisioner(MockProvisioner::Succeeds);
        let err = register_agent(State(state), user(), Json(sample_spec("x")))
            .await
            .unwrap_err();
        assert_eq!(err.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn deregister_forbidden_for_non_admin() {
        let state = registry_state(vec![("r", test_agent("Researcher"))]);
        let err = deregister_agent(State(state), user(), Path("r".to_string()))
            .await
            .unwrap_err();
        assert_eq!(err.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn agent_router_merges_with_other_routes_without_conflict() {
        let state = registry_state(vec![("r", test_agent("Researcher"))]);
        // A stand-in for the user/auth router, with its own state already applied.
        let other = Router::new().route("/users/login", post(|| async { StatusCode::OK }));
        let app = other.merge(agent_router(state));

        // An agent route resolves.
        let agents = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/v1/agents")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(agents.status(), StatusCode::OK);

        // The merged-in placeholder route also resolves.
        let login = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/users/login")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(login.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn agent_api_is_versioned_under_v1() {
        let state = registry_state(vec![("r", test_agent("Researcher"))]);
        let app = agent_router(state);

        // Versioned path resolves.
        let v1 = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/v1/agents")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(v1.status(), StatusCode::OK);

        // Unversioned path no longer exists.
        let unversioned = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/agents")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(unversioned.status(), StatusCode::NOT_FOUND);

        // Health stays unversioned.
        let health = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(health.status(), StatusCode::OK);
    }

    /// Build an agent with a multi-line prompt whose second line is a leak canary.
    fn agent_with_secret_second_line(name: &str) -> Arc<Paladin> {
        let data = PaladinData {
            system_prompt: "Public first line.\nLEAK_CANARY second line.".to_string(),
            name: name.to_string(),
            model: "gpt-4o-mini".to_string(),
            ..Default::default()
        };
        Arc::new(Paladin::new(data, Some(name.to_string())))
    }

    fn registry_state(agents: Vec<(&str, Arc<Paladin>)>) -> AgentApiState {
        let registry = AgentRegistry::new();
        for (id, paladin) in agents {
            registry.insert(
                id,
                paladin,
                Arc::new(MockExecutor::Succeeds("x".to_string())),
            );
        }
        AgentApiState::new(Arc::new(registry))
    }

    #[tokio::test]
    async fn list_agents_returns_200_with_summaries_and_no_prompt_leak() {
        let state = registry_state(vec![
            ("researcher", agent_with_secret_second_line("Researcher")),
            ("summarizer", test_agent("Summarizer")),
        ]);

        let (status, Json(body)) = list_agents(State(state)).await;
        assert_eq!(status, StatusCode::OK);

        let arr = body.as_array().expect("body is a JSON array");
        assert_eq!(arr.len(), 2);

        let mut ids: Vec<&str> = arr
            .iter()
            .map(|a| a["id"].as_str().expect("id is a string"))
            .collect();
        ids.sort();
        assert_eq!(ids, vec!["researcher", "summarizer"]);

        // The full multi-line prompt must never appear in a discovery response.
        assert!(
            !body.to_string().contains("LEAK_CANARY"),
            "discovery response leaked the raw system prompt"
        );
    }

    #[tokio::test]
    async fn list_agents_empty_registry_returns_empty_array() {
        let state = AgentApiState::new(Arc::new(AgentRegistry::new()));
        let (status, Json(body)) = list_agents(State(state)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.as_array().map(|a| a.len()), Some(0));
    }

    #[tokio::test]
    async fn describe_agent_returns_200_for_known_id_without_prompt_leak() {
        let state = registry_state(vec![("r", agent_with_secret_second_line("Researcher"))]);
        let (status, Json(body)) = describe_agent(State(state), Path("r".to_string()))
            .await
            .expect("ok");

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["id"], "r");
        assert_eq!(body["name"], "Researcher");
        assert_eq!(body["model"], "gpt-4o-mini");
        assert_eq!(body["description"], "Public first line.");
        assert!(!body.to_string().contains("LEAK_CANARY"));
    }

    #[tokio::test]
    async fn describe_agent_unknown_id_returns_404() {
        let state = registry_state(vec![("r", test_agent("Researcher"))]);
        let err = describe_agent(State(state), Path("missing".to_string()))
            .await
            .unwrap_err();
        assert_eq!(err.status(), StatusCode::NOT_FOUND);
        assert_eq!(err.to_body()["error"]["code"], "not_found");
    }

    #[test]
    fn openapi_spec_contains_agent_operation_paths() {
        let state = AgentApiState::new(Arc::new(AgentRegistry::new()));
        let (_router, api) = agent_openapi_router(state).split_for_parts();
        let paths = &api.paths.paths;
        for expected in [
            "/agents",
            "/agents/{id}",
            "/agents/{id}/execute",
            "/agents/{id}/execute/stream",
            "/agents/{id}/jobs",
            "/agents/{id}/jobs/{job_id}",
        ] {
            assert!(paths.contains_key(expected), "spec missing path {expected}");
        }
    }

    #[test]
    fn execute_response_from_paladin_result_maps_fields_and_label() {
        let result = PaladinResult::new(
            "hi".to_string(),
            TokenUsage::new(7, 0),
            42,
            2,
            StopReason::MaxLoops,
        );
        let response = ExecuteResponse::from(result);
        assert_eq!(response.output, "hi");
        assert_eq!(response.usage.total_tokens, 7);
        assert_eq!(response.usage.prompt_tokens, 7);
        assert_eq!(response.usage.completion_tokens, 0);
        assert_eq!(response.execution_time_ms, 42);
        assert_eq!(response.loop_count, 2);
        assert_eq!(response.stop_reason, "max_loops");
    }

    /// D-24: `TokenUsageResponse::from` mirrors every `TokenUsage` field, including the
    /// three optional sub-counts, field-for-field.
    #[test]
    fn token_usage_response_from_token_usage_maps_all_six_fields_unchanged() {
        let usage = TokenUsage::new(1_234, 567)
            .with_cache_read(100)
            .with_cache_write(50)
            .with_reasoning(200);
        let response = TokenUsageResponse::from(usage);
        assert_eq!(response.prompt_tokens, 1_234);
        assert_eq!(response.completion_tokens, 567);
        assert_eq!(response.total_tokens, 1_801);
        assert_eq!(response.cache_read_tokens, Some(100));
        assert_eq!(response.cache_write_tokens, Some(50));
        assert_eq!(response.reasoning_tokens, Some(200));
    }

    /// D-24: the serialized `ExecuteResponse` carries a `usage` object with all six
    /// keys present, the three optional ones `null` when the provider did not report
    /// them -- asserted against the actual serialized JSON, not the type definition.
    #[test]
    fn execute_response_serializes_usage_object_with_six_keys() {
        let result = PaladinResult::new(
            "hi".to_string(),
            TokenUsage::new(7, 3),
            42,
            2,
            StopReason::Completed,
        );
        let value = serde_json::to_value(ExecuteResponse::from(result)).expect("serialize");
        let usage = value.get("usage").expect("usage object present");
        assert_eq!(usage["prompt_tokens"], 7);
        assert_eq!(usage["completion_tokens"], 3);
        assert_eq!(usage["total_tokens"], 10);
        assert!(usage["cache_read_tokens"].is_null());
        assert!(usage["cache_write_tokens"].is_null());
        assert!(usage["reasoning_tokens"].is_null());
    }

    #[test]
    fn stop_reason_labels_are_stable() {
        assert_eq!(stop_reason_label(&StopReason::Completed), "completed");
        assert_eq!(stop_reason_label(&StopReason::MaxLoops), "max_loops");
        assert_eq!(
            stop_reason_label(&StopReason::StopWord("x".to_string())),
            "stop_word"
        );
        assert_eq!(stop_reason_label(&StopReason::Timeout), "timeout");
        // D-07: the two v0.10.0 StopReason variants get their own stable,
        // snake_case labels, not the wildcard's generic string.
        assert_eq!(stop_reason_label(&StopReason::CallLimit), "call_limit");
        assert_eq!(stop_reason_label(&StopReason::TokenBudget), "token_budget");
        // Phase 42 D-12: the allowance halt is labelled, never the wildcard's "unknown".
        assert_eq!(
            stop_reason_label(&StopReason::AllowanceHalted(halt_figures())),
            "allowance_halted"
        );
    }

    #[test]
    fn agent_summary_previews_prompt_and_omits_full_text() {
        let data = paladin_core::platform::container::paladin::PaladinData {
            system_prompt: "First line of behavior.\nSecret second line.".to_string(),
            name: "Researcher".to_string(),
            model: "gpt-4o-mini".to_string(),
            ..Default::default()
        };
        let paladin = Paladin::new(data, Some("researcher".to_string()));
        let summary = AgentSummary::from_agent("researcher", &paladin);

        assert_eq!(summary.id, "researcher");
        assert_eq!(summary.name, "Researcher");
        assert_eq!(summary.model, "gpt-4o-mini");
        // Only the first line is previewed; the second line is not exposed.
        assert_eq!(summary.description, "First line of behavior.");
        assert!(!summary.description.contains("Secret second line"));
    }

    #[test]
    fn long_prompt_preview_is_truncated_with_ellipsis() {
        let long = "a".repeat(DESCRIPTION_PREVIEW_LEN + 50);
        let preview = prompt_preview(&long);
        assert_eq!(preview.chars().count(), DESCRIPTION_PREVIEW_LEN + 1); // +1 for the ellipsis
        assert!(preview.ends_with('…'));
    }

    /// D-10, T-38-23: Phase 38 deferred exposing `PaladinResult.cost` on this response
    /// to "Phase 39 LEDGR-04" by name (its own regression test asserted the opposite --
    /// `execute_response_carries_no_cost_field`). Phase 39 D-10 is that phase: a priced
    /// result's serialized `ExecuteResponse` now carries `cost` as a `CostDto`.
    #[test]
    fn execute_response_carries_cost_when_priced() {
        use paladin_core::platform::container::cost::{Cost, CurrencyCode};

        let usd = CurrencyCode::new("USD").unwrap();
        let mut result = PaladinResult::new(
            "priced output".to_string(),
            TokenUsage::new(10, 5),
            42,
            1,
            StopReason::Completed,
        );
        result.cost = Some(Cost::new(1_500_000, usd));

        let response = ExecuteResponse::from(result);

        let json = serde_json::to_value(&response).unwrap();
        assert_eq!(json["cost"]["nanos"], 1_500_000);
        assert_eq!(json["cost"]["currency"], "USD");
        assert_eq!(json["cost"]["display"], "0.0015 USD");
    }

    /// D-10: an unpriced `PaladinResult` (`cost: None`) serializes `cost` as `null` --
    /// never a zero stand-in (D-00c).
    #[test]
    fn execute_response_cost_is_null_when_unpriced() {
        let result = PaladinResult::new(
            "unpriced output".to_string(),
            TokenUsage::new(10, 5),
            42,
            1,
            StopReason::Completed,
        );
        assert!(result.cost.is_none());

        let response = ExecuteResponse::from(result);

        let json = serde_json::to_value(&response).unwrap();
        assert!(json["cost"].is_null());
    }
    // --- Phase 42 (42-08): the derived budget, allowance_halted and model_unpriced -----------

    use paladin_core::platform::container::allowance::AllowanceScopeKind;
    use paladin_core::platform::container::cost::{Cost, CurrencyCode};

    /// A binding-ceiling refusal: the figures a derived budget reports when it ends a run.
    fn halt_figures() -> AllowanceRefusal {
        use chrono::{TimeZone, Utc};
        let usd = CurrencyCode::new("USD").expect("USD is a valid currency code");
        AllowanceRefusal {
            scope_kind: AllowanceScopeKind::ApiKey,
            limit_kind: AllowanceLimitKind::Lifetime,
            balance: Cost::new(5_000, usd.clone()),
            ceiling: Cost::new(5_000, usd),
            window: None,
            evaluated_at: Utc
                .with_ymd_and_hms(2026, 10, 6, 12, 0, 0)
                .single()
                .expect("valid instant"),
        }
    }

    fn derived(max_tokens: u32) -> DerivedTokenBudget {
        DerivedTokenBudget::new(max_tokens, halt_figures())
    }

    /// The `data:` payload of the SSE event named `event` in `body`.
    fn sse_data(body: &str, event: &str) -> String {
        let marker = format!("event: {event}\n");
        let start = body
            .find(&marker)
            .unwrap_or_else(|| panic!("no `{event}` event in: {body}"));
        body[start + marker.len()..]
            .lines()
            .find_map(|line| line.strip_prefix("data:"))
            .unwrap_or_else(|| panic!("no data line after `{event}` in: {body}"))
            .trim()
            .to_string()
    }

    /// An admission port that knows models: it derives `budget` for every priced model, refuses
    /// as unpriced when `unpriced`, and records the model each `admit_for_model` was asked about.
    #[derive(Default)]
    struct ModelAwareAdmission {
        budget: Option<DerivedTokenBudget>,
        unpriced: bool,
        seen_models: Mutex<Vec<String>>,
    }

    #[async_trait]
    impl AllowanceAdmissionPort for ModelAwareAdmission {
        async fn admit(
            &self,
            _subject: &RunAttribution,
            _run_id: Option<&RunId>,
        ) -> Result<Admission, AdmissionError> {
            Ok(Admission::none())
        }
        async fn admit_for_model(
            &self,
            _subject: &RunAttribution,
            _run_id: Option<&RunId>,
            model: &str,
        ) -> Result<Admission, AdmissionError> {
            self.seen_models
                .lock()
                .expect("mutex poisoned")
                .push(model.to_string());
            if self.unpriced {
                return Err(AdmissionError::ModelUnpriced {
                    model: model.to_string(),
                });
            }
            Ok(match &self.budget {
                Some(budget) => Admission::none().with_derived_budget(budget.clone()),
                None => Admission::none(),
            })
        }
        async fn confirm(&self, _admission: &Admission) {}
        async fn abandon(&self, _admission: &Admission) {}
    }

    /// A buffered executor whose result is a fixed `AllowanceHalted` stop with partial output.
    struct HaltedExecutor;

    #[async_trait]
    impl PaladinExecutorPort for HaltedExecutor {
        async fn execute(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinResult, PaladinError> {
            Ok(PaladinResult::new(
                "partial answer".to_string(),
                TokenUsage::new(150, 60),
                10,
                2,
                StopReason::AllowanceHalted(halt_figures()),
            ))
        }
    }

    #[test]
    fn stop_reason_label_names_the_allowance_halt() {
        assert_eq!(
            stop_reason_label(&StopReason::AllowanceHalted(halt_figures())),
            "allowance_halted"
        );
    }

    /// D-12: `halt_reason` is the one `wire_json` object for an allowance halt and the key is
    /// absent for every other stop reason, so a non-halt response is byte-identical to before.
    #[test]
    fn execute_response_carries_halt_reason_only_on_allowance_halted() {
        let halted = ExecuteResponse::from(PaladinResult::new(
            "partial".to_string(),
            TokenUsage::new(10, 5),
            1,
            1,
            StopReason::AllowanceHalted(halt_figures()),
        ));
        assert_eq!(halted.stop_reason, "allowance_halted");
        assert_eq!(
            halted.halt_reason,
            Some(HaltReason::AllowanceExhausted(halt_figures()).wire_json())
        );
        let json = serde_json::to_value(&halted).expect("serializes");
        assert_eq!(json["halt_reason"]["reason"], "allowance_exhausted");

        for stop in [
            StopReason::Completed,
            StopReason::MaxLoops,
            StopReason::Timeout,
            StopReason::CallLimit,
            StopReason::TokenBudget,
        ] {
            let response = ExecuteResponse::from(PaladinResult::new(
                "out".to_string(),
                TokenUsage::new(1, 1),
                1,
                1,
                stop,
            ));
            assert!(response.halt_reason.is_none());
            let wire = serde_json::to_string(&response).expect("serializes");
            assert!(
                !wire.contains("halt_reason"),
                "a non-halt response must not carry the key: {wire}"
            );
        }
    }

    /// D-10: a ceilinged principal calling an unpriced model is refused `422 model_unpriced`
    /// on all three routes, before the agent runs, with the model named and no `Retry-After`.
    #[tokio::test]
    async fn unpriced_model_is_refused_422_on_execute_stream_and_jobs() {
        let admission = Arc::new(ModelAwareAdmission {
            unpriced: true,
            ..Default::default()
        });
        for streaming in [true, false] {
            let (state, executor, streamer) = gated_state("u", streaming, admission.clone());

            let err = execute_agent(
                State(state.clone()),
                svc_a_of_acme(),
                Path("u".to_string()),
                execute_request("hi"),
            )
            .await
            .expect_err("an unpriced model is refused");
            assert_eq!(err.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(err.retry_after(), None);
            let body = err.to_body();
            assert_eq!(body["error"]["code"], "model_unpriced");
            assert_eq!(body["error"]["details"]["model"], "gpt-4o-mini");

            let response = execute_agent_stream(
                State(state.clone()),
                svc_a_of_acme(),
                Path("u".to_string()),
                execute_request("hi"),
            )
            .await;
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert!(response.headers().get("retry-after").is_none());
            let raw = read_body(response).await;
            let body: serde_json::Value = serde_json::from_str(&raw).expect("json body");
            assert_eq!(body["error"]["code"], "model_unpriced");
            assert_eq!(body["error"]["details"]["model"], "gpt-4o-mini");
            assert!(!raw.contains("svc-a"), "no key id in the body: {raw}");
            assert!(!raw.contains("acme"), "no tenant in the body: {raw}");

            let jobs = Arc::clone(&state.jobs);
            let err = enqueue_job(
                State(state),
                svc_a_of_acme(),
                Path("u".to_string()),
                execute_request("hi"),
            )
            .await
            .expect_err("an unpriced model is refused");
            assert_eq!(err.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(err.to_body()["error"]["code"], "model_unpriced");
            assert!(jobs.is_empty(), "no job for refused work");

            tokio::time::sleep(Duration::from_millis(50)).await;
            assert_eq!(executor.calls.load(Ordering::SeqCst), 0);
            assert_eq!(streamer.calls.load(Ordering::SeqCst), 0);
        }
        let seen = admission.seen_models.lock().expect("mutex poisoned");
        assert!(
            seen.iter().all(|model| model == "gpt-4o-mini"),
            "admission is asked about the registered agent's model: {seen:?}"
        );
        assert_eq!(seen.len(), 6, "three routes x two registrations");
    }

    /// D-13: execute, the true stream, the buffered fallback and jobs each hand the executor a
    /// `RunScope` whose derived budget equals the admission's.
    #[tokio::test]
    async fn every_agent_route_carries_the_derived_budget_on_its_run_scope() {
        let admission = || {
            Arc::new(ModelAwareAdmission {
                budget: Some(derived(1_234)),
                ..Default::default()
            })
        };

        let (state, executor, _) = state_with_scope_recording_agent("d", false);
        let state = state.with_treasurer(admission());
        let _ = execute_agent(
            State(state.clone()),
            svc_a_of_acme(),
            Path("d".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("execute succeeds");
        let scope = executor.recorded_scope().expect("execute_scoped called");
        assert_eq!(scope.derived_token_budget, Some(derived(1_234)));

        // The buffered fallback of execute/stream (no streamer on this agent).
        let (state, executor, _) = state_with_scope_recording_agent("d", false);
        let state = state.with_treasurer(admission());
        let response = execute_agent_stream(
            State(state.clone()),
            svc_a_of_acme(),
            Path("d".to_string()),
            execute_request("hi"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let scope = executor.recorded_scope().expect("execute_scoped called");
        assert_eq!(scope.derived_token_budget, Some(derived(1_234)));

        // The true stream.
        let (state, _, streamer) = state_with_scope_recording_agent("d", true);
        let state = state.with_treasurer(admission());
        let response = execute_agent_stream(
            State(state.clone()),
            svc_a_of_acme(),
            Path("d".to_string()),
            execute_request("hi"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let scope = streamer
            .recorded_scope()
            .expect("execute_stream_scoped called");
        assert_eq!(scope.derived_token_budget, Some(derived(1_234)));

        // Jobs.
        let (state, executor, _) = state_with_scope_recording_agent("d", false);
        let state = state.with_treasurer(admission());
        let _ = enqueue_job(
            State(state),
            svc_a_of_acme(),
            Path("d".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("enqueue succeeds");
        let mut recorded = None;
        for _ in 0..200 {
            recorded = executor.recorded_scope();
            if recorded.is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let scope = recorded.expect("the spawned job must call execute_scoped");
        assert_eq!(scope.derived_token_budget, Some(derived(1_234)));
    }

    /// An admission that derives nothing leaves the scope's budget unset (a principal with no
    /// ceiling is unaffected).
    #[tokio::test]
    async fn no_derived_budget_leaves_the_run_scope_budget_unset() {
        let (state, executor, _) = state_with_scope_recording_agent("n", false);
        let state = state.with_treasurer(Arc::new(ModelAwareAdmission::default()));
        let _ = execute_agent(
            State(state),
            svc_a_of_acme(),
            Path("n".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("execute succeeds");
        let scope = executor.recorded_scope().expect("execute_scoped called");
        assert!(scope.derived_token_budget.is_none());
    }

    fn state_with_halted_agent(id: &str, streaming: bool) -> AgentApiState {
        let registry = AgentRegistry::new();
        let streamer: Option<Arc<dyn StreamingExecutorPort>> = if streaming {
            Some(Arc::new(MockStreamer { chunks: vec![] }))
        } else {
            None
        };
        registry.insert_with_streaming(id, test_agent(id), Arc::new(HaltedExecutor), streamer);
        AgentApiState::new(Arc::new(registry))
    }

    /// `POST /agents/{id}/execute` answers 200 with the halt label and the `wire_json` object.
    #[tokio::test]
    async fn execute_answers_allowance_halted_with_the_halt_reason() {
        let state = state_with_halted_agent("h", false);
        let (status, body) = execute_agent(
            State(state),
            svc_a_of_acme(),
            Path("h".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("a halted call still answers 200");
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.0["stop_reason"], "allowance_halted");
        assert_eq!(body.0["output"], "partial answer");
        assert_eq!(
            body.0["halt_reason"],
            HaltReason::AllowanceExhausted(halt_figures()).wire_json()
        );
    }

    /// D-12 stream clause, buffered fallback: the `done` event IS the serialized
    /// `ExecuteResponse`, so it carries the halt label and the same `halt_reason` object; a
    /// non-halt fallback `done` carries no `halt_reason` key and is byte-identical to before.
    #[tokio::test]
    async fn execute_stream_buffered_fallback_done_carries_the_halt_reason() {
        let state = state_with_halted_agent("h", false);
        let response = execute_agent_stream(
            State(state),
            svc_a_of_acme(),
            Path("h".to_string()),
            execute_request("hi"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_body(response).await;
        let done: serde_json::Value =
            serde_json::from_str(&sse_data(&body, "done")).expect("done data is JSON");
        assert_eq!(done["stop_reason"], "allowance_halted");
        assert_eq!(done["output"], "partial answer");
        assert_eq!(
            done["halt_reason"],
            HaltReason::AllowanceExhausted(halt_figures()).wire_json()
        );

        // A non-halt buffered fallback: no halt_reason key at all.
        let state = state_with_agent("c", MockExecutor::Succeeds("buffered".to_string()));
        let response = execute_agent_stream(
            State(state),
            svc_a_of_acme(),
            Path("c".to_string()),
            execute_request("hi"),
        )
        .await;
        let body = read_body(response).await;
        let data = sse_data(&body, "done");
        assert!(!data.contains("halt_reason"), "{data}");
        assert!(
            data.ends_with(r#""stop_reason":"completed","cost":null}"#),
            "the non-halt done keeps its exact shape: {data}"
        );
    }

    /// `POST /agents/{id}/jobs` records the halt on the job result.
    #[tokio::test]
    async fn jobs_record_allowance_halted_on_the_job_result() {
        let state = state_with_halted_agent("h", false);
        let jobs = Arc::clone(&state.jobs);
        let (status, body) = enqueue_job(
            State(state),
            svc_a_of_acme(),
            Path("h".to_string()),
            execute_request("hi"),
        )
        .await
        .expect("enqueue succeeds");
        assert_eq!(status, StatusCode::ACCEPTED);
        let job_id = body.0["job_id"].as_str().expect("job id").to_string();

        let mut record = None;
        for _ in 0..200 {
            let current = serde_json::to_value(jobs.get(&job_id).expect("job exists"))
                .expect("job serializes");
            if current["result"].is_object() {
                record = Some(current);
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let record = record.expect("the job completes");
        assert_eq!(record["result"]["stop_reason"], "allowance_halted");
        assert_eq!(
            record["result"]["halt_reason"],
            HaltReason::AllowanceExhausted(halt_figures()).wire_json()
        );
    }

    fn streaming_state_with_budget(
        usage: Option<TokenUsage>,
        budget: Option<DerivedTokenBudget>,
    ) -> AgentApiState {
        let state = state_with_streaming_usage_agent("t", "streamed", usage);
        match budget {
            Some(budget) => state.with_treasurer(Arc::new(ModelAwareAdmission {
                budget: Some(budget),
                ..Default::default()
            })),
            None => state,
        }
    }

    async fn stream_done_data(state: AgentApiState) -> String {
        let response = execute_agent_stream(
            State(state),
            svc_a_of_acme(),
            Path("t".to_string()),
            execute_request("hi"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        sse_data(&read_body(response).await, "done")
    }

    /// Option-b, no crossing: usage at or below the derived figure (the test is strict `>`)
    /// leaves the true stream's `done` byte-identical to a stream with no budget at all.
    #[tokio::test]
    async fn execute_stream_true_stream_done_is_byte_identical_without_a_crossing() {
        let usage = TokenUsage::new(11, 4); // total 15
        let baseline =
            stream_done_data(streaming_state_with_budget(Some(usage.clone()), None)).await;
        assert!(
            baseline.starts_with(r#"{"done":true,"usage":"#),
            "{baseline}"
        );
        assert!(!baseline.contains("halt_reason"));

        // Well under the figure, and exactly at it (strict `>`: a tie does not cross).
        for max_tokens in [1_000, 15] {
            let with_budget = stream_done_data(streaming_state_with_budget(
                Some(usage.clone()),
                Some(derived(max_tokens)),
            ))
            .await;
            assert_eq!(with_budget, baseline, "max_tokens {max_tokens}");
        }

        // No reported usage is never a crossing (D-17: nothing is fabricated).
        let no_usage = stream_done_data(streaming_state_with_budget(None, Some(derived(1)))).await;
        assert!(!no_usage.contains("halt_reason"), "{no_usage}");
    }

    /// Option-b, crossing: a terminal chunk whose total tokens exceed the derived figure adds
    /// the informational `halt_reason` (the one `wire_json`) beside `done` and `usage`; the
    /// stream is not cut and the rest of the shape is unchanged.
    #[tokio::test]
    async fn execute_stream_true_stream_done_carries_halt_reason_when_usage_crossed() {
        let usage = TokenUsage::new(11, 4); // total 15 > 14
        let data =
            stream_done_data(streaming_state_with_budget(Some(usage), Some(derived(14)))).await;
        let done: serde_json::Value = serde_json::from_str(&data).expect("done data is JSON");
        assert_eq!(done["done"], true);
        assert_eq!(done["usage"]["total_tokens"], 15);
        assert_eq!(
            done["halt_reason"],
            HaltReason::AllowanceExhausted(halt_figures()).wire_json()
        );
        assert_eq!(done["halt_reason"]["reason"], "allowance_exhausted");
        assert!(
            done.get("stop_reason").is_none(),
            "a true stream names no stop reason"
        );
    }
}
