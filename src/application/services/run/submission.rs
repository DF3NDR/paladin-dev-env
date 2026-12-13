//! `RunSubmissionService` — the facade [`RunSubmissionPort`](paladin_ports::input::run_submission_port::RunSubmissionPort) implementation
//! (D-12).
//!
//! Resolves the assistant reference, builds a `Run`, inserts it, enqueues a
//! `QueuedRun`, and returns — one resolve, one insert, one enqueue, no
//! engine type named anywhere in this file. That absence is the 250 ms p99
//! architectural claim (27-CONTEXT `<specifics>`): `POST /runs` cannot
//! consume worker time because nothing on this path can reach the engine.

use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;

use paladin_core::platform::container::allowance::Admission;
use paladin_core::platform::container::assistant::AssistantSource;
use paladin_core::platform::container::principal::{PrincipalRef, RunReadScope};
use paladin_core::platform::container::run::{ForkSpec, Run, RunId};
use paladin_core::platform::container::user::UserRole;
use paladin_core::platform::container::waypoint::ThreadId;
use paladin_ports::input::allowance_admission_port::{AdmissionError, AllowanceAdmissionPort};
use paladin_ports::input::run_submission_port::{
    CancelOutcome, ForkRun, RunAccepted, RunSubmissionError, RunSubmissionPort, SubmitRun,
};
use paladin_ports::output::run_queue_port::{QueueError, QueuedRun, RunQueuePort};
use paladin_ports::output::run_repository_port::{RunQuery, RunRepositoryError, RunRepositoryPort};
use paladin_ports::output::waypoint_port::WaypointPort;

use super::cancel::LocalRunTokens;
use super::resolver::{AssistantResolver, ResolveError, Runnable};
use super::webhook::SsrfGuard;

/// Generate a fresh [`ThreadId`] from a UUIDv7 string.
///
/// A UUIDv7 string is always non-empty and free of whitespace, so
/// `ThreadId::new` can never reject it here -- looped rather than
/// `.expect()`ed so this file stays free of `unwrap`/`expect` (CLAUDE.md)
/// while remaining provably total (the loop body always returns on its
/// first iteration).
fn generate_thread_id() -> ThreadId {
    loop {
        if let Ok(id) = ThreadId::new(uuid::Uuid::now_v7().to_string()) {
            return id;
        }
    }
}

impl From<ResolveError> for RunSubmissionError {
    fn from(err: ResolveError) -> Self {
        match err {
            ResolveError::UnknownAssistant { assistant_id } => {
                RunSubmissionError::UnknownAssistant { assistant_id }
            }
            ResolveError::UnknownVersion {
                assistant_id,
                version,
            } => RunSubmissionError::UnknownVersion {
                assistant_id,
                version,
            },
        }
    }
}

// `RunRepositoryError` and `RunSubmissionError` are both foreign types
// (declared in `paladin-ports`), so a `From` impl between them here would
// violate the orphan rule -- unlike `ResolveError` above, which is local to
// this crate. Plain mapping functions instead, applied at each call site
// with `.map_err(...)`.
fn map_repository_error(err: RunRepositoryError) -> RunSubmissionError {
    match err {
        RunRepositoryError::ThreadBusy { thread_id } => {
            RunSubmissionError::ThreadBusy { thread_id }
        }
        RunRepositoryError::UnknownAssistant { assistant_id } => {
            RunSubmissionError::UnknownAssistant { assistant_id }
        }
        other => RunSubmissionError::Backend {
            message: other.to_string(),
        },
    }
}

fn map_queue_error(err: QueueError) -> RunSubmissionError {
    RunSubmissionError::Backend {
        message: err.to_string(),
    }
}

/// The models the resolved assistant can call, which admission checks against the Treasurer's
/// price table (Phase 42 D-09/D-10, Phase 67 D-09/D-12). Private to this module: it is derived
/// from the resolved assistant, never from the request.
enum AdmissionModels<'a> {
    /// Nothing to check beyond the allowance itself: plain `admit`.
    None,
    /// An agent-kind assistant's one model: `admit_for_model` (derives a per-run token budget).
    Agent(&'a str),
    /// A workflow graph's node models, sorted and de-duplicated: `admit_for_models` (coverage
    /// only; engine nodes are guarded per superstep).
    Workflow(Vec<&'a str>),
}

impl<'a> AdmissionModels<'a> {
    /// What admission checks for `runnable`.
    fn for_runnable(runnable: &'a Runnable) -> Self {
        match runnable {
            Runnable::Agent(paladin) => Self::Agent(paladin.data.model.as_str()),
            Runnable::Workflow(graph) => Self::Workflow(graph.node_models().into_iter().collect()),
        }
    }
}

/// Map an [`AllowanceAdmissionPort::admit`] failure (Phase 41): a refusal is the typed
/// [`RunSubmissionError::AllowanceExhausted`]; a backend failure stays a `Backend` error (the
/// request is not admitted -- fail closed, D-10). An unpriced model under a ceiling (Phase 42,
/// D-10) is the typed [`RunSubmissionError::ModelUnpriced`]. `AdmissionError` is a foreign
/// `#[non_exhaustive]` enum, so any future variant falls back to its display text.
fn map_admission_error(err: AdmissionError) -> RunSubmissionError {
    match err {
        AdmissionError::Refused(refusal) => RunSubmissionError::AllowanceExhausted(refusal),
        AdmissionError::ModelUnpriced { model } => RunSubmissionError::ModelUnpriced { model },
        AdmissionError::Backend { message } => RunSubmissionError::Backend { message },
        other => RunSubmissionError::Backend {
            message: other.to_string(),
        },
    }
}

/// Map a [`RunRepositoryPort::request_cancel`] failure specifically:
/// [`RunRepositoryError::NotFound`] and [`RunRepositoryError::AlreadyTerminal`]
/// carry their own typed [`RunSubmissionError`] counterparts (the terminal
/// case is the documented `cancel` behavior, not a generic backend failure);
/// everything else falls through to the same generic `Backend` wrap
/// [`map_repository_error`] uses.
fn map_cancel_error(err: RunRepositoryError) -> RunSubmissionError {
    match err {
        RunRepositoryError::NotFound { run_id } => RunSubmissionError::NotFound { run_id },
        RunRepositoryError::AlreadyTerminal { run_id, status } => {
            RunSubmissionError::AlreadyTerminal { run_id, status }
        }
        other => map_repository_error(other),
    }
}

/// Implements [`RunSubmissionPort`] over a [`RunRepositoryPort`], a
/// [`RunQueuePort`] and an [`AssistantResolver`] (D-11, D-12).
///
/// # Examples
///
/// Constructing a `RunSubmissionService` from its port dependencies: the
/// shipped in-memory run repository, the shipped in-memory run queue, and
/// the shipped [`CodeWorkflowResolver`](super::resolver::CodeWorkflowResolver)
/// -- no separate `AssistantResolver` implementation needs writing here,
/// since this slice's own code-registered resolver already satisfies the
/// constructor's third argument.
///
/// ```
/// use std::sync::Arc;
///
/// use paladin::application::services::run::{CodeWorkflowResolver, RunSubmissionService};
/// use paladin_ports::input::run_submission_port::{RunSubmissionError, RunSubmissionPort, SubmitRun};
/// use paladin_storage::run::in_memory::InMemoryRunRepository;
/// use paladin_storage::run_queue::in_memory::InMemoryRunQueue;
///
/// #[tokio::main]
/// async fn main() {
///     let repository = Arc::new(InMemoryRunRepository::new());
///     let queue = Arc::new(InMemoryRunQueue::new());
///     let resolver = Arc::new(CodeWorkflowResolver::new());
///     let service = RunSubmissionService::new(repository, queue, resolver);
///
///     // No assistant is registered with the resolver, so `submit` fails
///     // fast at the resolve step -- proving the service is fully wired
///     // without a live backend.
///     let err = service
///         .submit(SubmitRun {
///             assistant_id: "unregistered-assistant".to_string(),
///             version: None,
///             thread_id: None,
///             input: serde_json::json!({}),
///             webhook: None,
///             requested_by: None,
///             attributed_to: None,
///         })
///         .await
///         .unwrap_err();
///     assert!(matches!(err, RunSubmissionError::UnknownAssistant { .. }));
/// }
/// ```
pub struct RunSubmissionService {
    repository: Arc<dyn RunRepositoryPort>,
    queue: Arc<dyn RunQueuePort>,
    resolver: Arc<dyn AssistantResolver>,
    local_tokens: LocalRunTokens,
    /// The write-time SSRF guard (D-42) `submit` runs a caller-supplied
    /// `webhook.url` through before ever persisting the run. Defaults to
    /// `SsrfGuard::new(false)` -- private/loopback/link-local addresses
    /// rejected unless a deployment explicitly opts in via
    /// [`RunSubmissionService::with_ssrf_guard`].
    ssrf_guard: SsrfGuard,
    /// Validates a `fork`'s `from_waypoint_id` actually exists on the
    /// target thread (D-45), wired via [`RunSubmissionService::with_waypoints`].
    /// `None` (the default) means [`RunSubmissionService::fork`] answers
    /// [`RunSubmissionError::NotWired`] -- fork cannot correctly validate
    /// its own precondition without this collaborator, so failing closed
    /// (a genuine 501) is the honest answer, not a silently skipped check.
    waypoints: Option<Arc<dyn WaypointPort>>,
    /// The Treasurer's admission check (Phase 41, D-06), wired via
    /// [`RunSubmissionService::with_treasurer`]. `None` (the default) means admission is a
    /// no-op.
    treasurer: Option<Arc<dyn AllowanceAdmissionPort>>,
}

/// The last-resort guard over a won admission (41-REVIEW WR-01 and 57-REVIEW IN-03).
///
/// Armed when `admit` returns and disarmed by [`AdmissionSettlement::settle`]. The detached
/// task of [`persist_enqueue_and_settle`] owns the settlement: it writes the run row, enqueues
/// the run and settles in one task the caller's disconnect cannot cancel, so a dropped caller can
/// no longer stop the sequence part-way and this guard never has to guess from the row. That
/// task settles from the outcome of its two writes: `confirm` when both succeeded, `abandon`
/// when either failed. It does not compensate a failure between them: if the insert commits and
/// the enqueue then fails, the caller gets the error, the admission is given back, and a
/// `Queued` row stays behind with no queue message (a window that predates this guard). The
/// guard is dropped armed
/// only when that task never ran or panicked; `Drop` then gives the admission back with
/// `abandon` on the current runtime and logs at error level, naming the run id only. It reads
/// no run row: a read racing the insert is what let a dropped submission give back the notice
/// of a run that then committed. A possible second notice is preferred to a lost one. With no
/// runtime there is nothing to drive the async `abandon`, and blocking inside `Drop` under a
/// foreign executor can deadlock, so `Drop` logs at error level that the admission could not be
/// given back and does not panic. The guard settles only through [`AllowanceAdmissionPort`],
/// never a Treasurer internal.
struct AdmissionSettlement {
    treasurer: Arc<dyn AllowanceAdmissionPort>,
    run_id: RunId,
    admission: Option<Admission>,
}

impl AdmissionSettlement {
    /// Arm a guard over a freshly won `admission`.
    fn new(
        treasurer: Arc<dyn AllowanceAdmissionPort>,
        run_id: RunId,
        admission: Admission,
    ) -> Self {
        Self {
            treasurer,
            run_id,
            admission: Some(admission),
        }
    }

    /// Disarm the guard and settle the admission: `confirm` when the run was `persisted`,
    /// otherwise `abandon`.
    async fn settle(mut self, persisted: bool) {
        if let Some(admission) = self.admission.take() {
            if persisted {
                self.treasurer.confirm(&admission).await;
            } else {
                self.treasurer.abandon(&admission).await;
            }
        }
    }
}

impl Drop for AdmissionSettlement {
    fn drop(&mut self) {
        let Some(admission) = self.admission.take() else {
            return;
        };
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            log::error!("{}", no_runtime_message(&self.run_id));
            return;
        };
        log::error!("{}", giving_back_message(&self.run_id));
        let treasurer = Arc::clone(&self.treasurer);
        handle.spawn(async move {
            treasurer.abandon(&admission).await;
        });
    }
}

/// The error-level line for a guard dropped armed inside a runtime. It names the run id only:
/// never the admission, a notice id, a tenant or an API key (the allowance identity is private).
fn giving_back_message(run_id: &RunId) -> String {
    format!(
        "the allowance admission for run {run_id} was dropped before it was settled; giving it back"
    )
}

/// The error-level line for a guard dropped armed with no runtime to give the admission back on.
fn no_runtime_message(run_id: &RunId) -> String {
    format!("the allowance admission for run {run_id} could not be given back: no runtime")
}

/// Insert `run` (freezing `latest` when `use_latest`), enqueue it, then settle its admission
/// (`confirm` when both writes succeeded, `abandon` otherwise), all in one future.
///
/// `admit_and_persist` runs this on a spawned task, so a caller that drops its submission
/// future detaches the task instead of cancelling it (D-06): the row write, the enqueue and the
/// settlement all run to the end, and the admission is settled exactly once. A dropped caller
/// therefore no longer leaves a row with no enqueue attempt, but this does not make the two
/// writes atomic: if the insert commits and the enqueue then fails, the error is returned, the
/// admission is given back, and a `Queued` row remains with no queue message (a window that
/// predates this task, and one this function does not compensate). The task owns the `Run` and
/// hands the resolved one back, because `insert_with_latest` rewrites `assistant.version`.
async fn persist_enqueue_and_settle(
    repository: Arc<dyn RunRepositoryPort>,
    queue: Arc<dyn RunQueuePort>,
    mut run: Run,
    use_latest: bool,
    settlement: Option<AdmissionSettlement>,
) -> (Run, Result<(), RunSubmissionError>) {
    let result = persist_and_enqueue(&*repository, &*queue, &mut run, use_latest).await;
    if let Some(settlement) = settlement {
        settlement.settle(result.is_ok()).await;
    }
    (run, result)
}

/// The two writes a submission makes after admission: insert the run, then enqueue it.
async fn persist_and_enqueue(
    repository: &dyn RunRepositoryPort,
    queue: &dyn RunQueuePort,
    run: &mut Run,
    use_latest: bool,
) -> Result<(), RunSubmissionError> {
    if use_latest {
        let resolved_version = repository
            .insert_with_latest(run)
            .await
            .map_err(map_repository_error)?;
        run.assistant.version = resolved_version;
    } else {
        repository.insert(run).await.map_err(map_repository_error)?;
    }
    queue
        .enqueue(QueuedRun {
            run_id: run.run_id.clone(),
            thread_id: run.thread_id.clone(),
            attempt: run.attempt,
            enqueued_at: Utc::now(),
        })
        .await
        .map_err(map_queue_error)?;
    Ok(())
}

impl RunSubmissionService {
    /// Construct a service over the given repository, queue and resolver.
    ///
    /// `cancel`'s `was_local` always reports `false` until
    /// [`RunSubmissionService::with_local_tokens`] shares the SAME
    /// [`LocalRunTokens`] registry a [`super::worker::RunWorkerPool`]
    /// dispatching this service's runs also holds -- correct default for a
    /// service instance that never itself runs a worker pool.
    pub fn new(
        repository: Arc<dyn RunRepositoryPort>,
        queue: Arc<dyn RunQueuePort>,
        resolver: Arc<dyn AssistantResolver>,
    ) -> Self {
        Self {
            repository,
            queue,
            resolver,
            local_tokens: LocalRunTokens::new(),
            ssrf_guard: SsrfGuard::new(false),
            waypoints: None,
            treasurer: None,
        }
    }

    /// Share `local_tokens` with the [`super::worker::RunWorkerPool`]
    /// instance(s) executing runs this service submits/cancels (D-16), so
    /// `cancel` can observe whether THIS process instance is locally
    /// dispatching the target run.
    pub fn with_local_tokens(mut self, local_tokens: LocalRunTokens) -> Self {
        self.local_tokens = local_tokens;
        self
    }

    /// Override the default write-time [`SsrfGuard`] (D-42) -- e.g. to
    /// enable `allow_private` for an internal-network deployment, or to
    /// inject a stubbed resolver in tests.
    pub fn with_ssrf_guard(mut self, ssrf_guard: SsrfGuard) -> Self {
        self.ssrf_guard = ssrf_guard;
        self
    }

    /// Attach the Treasurer's admission check (Phase 41, D-06): `submit` asks it whether the
    /// caller's allowance is exhausted after the SSRF guard, `resolve`, role authorization and
    /// thread-visibility check, and before any run row is written. `None` (the default) means
    /// admission is a no-op; production wiring attaches one only when `treasurer.allowance` has
    /// entries.
    ///
    /// A request with no principal (`requested_by: None`) is never gated (D-07).
    pub fn with_treasurer(mut self, treasurer: Arc<dyn AllowanceAdmissionPort>) -> Self {
        self.treasurer = Some(treasurer);
        self
    }

    /// Wire a [`WaypointPort`] so [`RunSubmissionService::fork`] can
    /// validate that `from_waypoint_id` actually exists on the target
    /// thread before enqueuing a forked run (D-45).
    pub fn with_waypoints(mut self, waypoints: Arc<dyn WaypointPort>) -> Self {
        self.waypoints = Some(waypoints);
        self
    }

    /// Tenant guard for a caller-supplied Thread (phase 40 review WR-01).
    ///
    /// A thread carries no tenant of its own, but runs on it carry
    /// `submitted_by`. When `requested_by` is `Some`, the thread's owner run
    /// (its earliest attributed run -- earliest by `submitted_at`, `run_id` as
    /// tiebreak, among the runs that carry an attribution; read through
    /// [`RunRepositoryPort::owner_run_for_thread`], an internal authorization
    /// read that is not scoped to the caller) must be permitted by the
    /// principal's [`RunReadScope`] under the one thread-owner rule,
    /// [`RunReadScope::permits_thread`]; otherwise the caller is answered
    /// [`RunSubmissionError::UnknownThread`], the same value a `fork` against a
    /// thread with no runs yields, so a hidden thread is not distinguishable
    /// from a missing one on this path. A thread with no runs stays open, and a
    /// `None` principal (an internal caller) or an `All` scope (Admin) skips
    /// the lookup entirely.
    ///
    /// Known limitation: `submit` accepts a caller-chosen id for a thread that
    /// has no runs, so a Quest submit against an unused id still succeeds while
    /// a hidden thread is refused -- thread ids are unguessable in practice
    /// (UUIDv7 by default) and full tenant-namespacing of threads is the
    /// deferred thread-tenancy work (40-CONTEXT D-14).
    ///
    /// Thread birth is why this calls `permits_thread` only with `Some(&owner)`:
    /// asking it about "no run" would refuse every first submit by a non-admin.
    /// A later run -- an Admin's, a schedule's or another tenant's -- never moves
    /// the owner. A corrupt owner-run row surfaces as the redacted `500 "run store error"`
    /// (a repository error, no backend text); the role-dependent `404` mapping
    /// is confined to the read-path load helpers.
    async fn ensure_thread_visible(
        &self,
        thread_id: &ThreadId,
        requested_by: &Option<PrincipalRef>,
    ) -> Result<(), RunSubmissionError> {
        let Some(principal_ref) = requested_by else {
            return Ok(());
        };
        let scope = RunReadScope::for_principal(principal_ref.role, &principal_ref.tenant_id);
        if scope == RunReadScope::All {
            return Ok(());
        }
        let owner = self
            .repository
            .owner_run_for_thread(thread_id)
            .await
            .map_err(map_repository_error)?;
        match owner {
            Some(owner) if !scope.permits_thread(Some(&owner)) => {
                Err(RunSubmissionError::UnknownThread {
                    thread_id: thread_id.clone(),
                })
            }
            // An owner run the scope permits, or no run row at all (thread birth).
            _ => Ok(()),
        }
    }

    /// D-46: authorize an invocation-shaped request (`submit`/`cancel`/
    /// `fork`) against `allowed_roles` -- empty means any authenticated
    /// caller, `None` `requested_by` skips the check entirely (an
    /// internal/same-process caller with no principal to authorize
    /// against). Shared by all three call sites so the rule is expressed
    /// exactly once.
    fn authorize_invocation(
        requested_by: &Option<PrincipalRef>,
        allowed_roles: &[UserRole],
    ) -> Result<(), RunSubmissionError> {
        let Some(principal_ref) = requested_by else {
            return Ok(());
        };
        if allowed_roles.is_empty() || allowed_roles.contains(&principal_ref.role) {
            Ok(())
        } else {
            Err(RunSubmissionError::Forbidden {
                reason: "role not permitted for this assistant".to_string(),
            })
        }
    }

    /// The one admission lifecycle `submit` and `fork` share (Phase 41, D-06, D-07, D-10):
    /// ask the Treasurer BEFORE any row is written, persist, then `confirm` on success or
    /// `abandon` on a persistence failure, so a run that was admitted but never enqueued does
    /// not hold an allowance notice.
    ///
    /// The row write, the enqueue and the settlement run in one task spawned on the current
    /// runtime ([`persist_enqueue_and_settle`], D-06). A caller that drops its submission future
    /// (a client disconnect) detaches that task instead of cancelling it, so the run is still
    /// persisted, enqueued and settled, the row and its queue entry agree, and the admission is
    /// confirmed exactly when the run exists: the old read-then-abandon race is gone
    /// (57-REVIEW IN-03). With no runtime the same work runs inline. A drop inside `admit`
    /// itself, before it returns the `Admission`, is the one window no guard covers, and a
    /// process crash between claim and settlement stays the documented residual.
    ///
    /// A request with no principal (`run.submitted_by` is `None`, an internal caller) or a
    /// service without a Treasurer is never gated and never touches `confirm` / `abandon`.
    /// A refusal returns [`RunSubmissionError::AllowanceExhausted`]; any other admission error
    /// returns [`RunSubmissionError::Backend`] (fail closed) -- in both cases nothing is
    /// persisted. Admission is a check only (D-05): the role never reaches the Treasurer, so an
    /// `Admin` principal is bound exactly like a `User` (D-09).
    ///
    /// `models` is what the resolved assistant can call (Phase 42 D-09/D-10, Phase 67 D-09/D-12),
    /// never anything from the request:
    ///
    /// - [`AdmissionModels::Agent`]: admission goes through `admit_for_model`, so an unpriced
    ///   model under a ceiling is [`RunSubmissionError::ModelUnpriced`] and a derived budget of
    ///   zero is `AllowanceExhausted`, both before any row is written.
    /// - [`AdmissionModels::Workflow`]: admission goes through `admit_for_models`, so a graph
    ///   naming any unpriced model under a ceiling is [`RunSubmissionError::ModelUnpriced`]
    ///   before any row is written. No budget is derived (engine nodes are guarded per
    ///   superstep).
    /// - [`AdmissionModels::None`]: today's plain `admit`.
    async fn admit_and_persist(
        &self,
        run: &mut Run,
        use_latest: bool,
        models: AdmissionModels<'_>,
    ) -> Result<(), RunSubmissionError> {
        // The guard is armed the moment the admission exists. The persistence task disarms it
        // by settling; dropped armed (the task never ran or panicked) it gives the admission
        // back as a last resort.
        let settlement = match (&self.treasurer, &run.submitted_by) {
            (Some(treasurer), Some(subject)) => {
                let admission = match &models {
                    AdmissionModels::Agent(model) => {
                        treasurer
                            .admit_for_model(subject, Some(&run.run_id), model)
                            .await
                    }
                    AdmissionModels::Workflow(models) => {
                        treasurer
                            .admit_for_models(subject, Some(&run.run_id), models)
                            .await
                    }
                    AdmissionModels::None => treasurer.admit(subject, Some(&run.run_id)).await,
                }
                .map_err(map_admission_error)?;
                Some(AdmissionSettlement::new(
                    Arc::clone(treasurer),
                    run.run_id.clone(),
                    admission,
                ))
            }
            _ => None,
        };

        let work = persist_enqueue_and_settle(
            Arc::clone(&self.repository),
            Arc::clone(&self.queue),
            run.clone(),
            use_latest,
            settlement,
        );
        // Spawn so the caller's disconnect cannot cancel the write, the enqueue or the
        // settlement. There is no await between `admit` returning and this spawn. With no
        // runtime (a foreign executor) run the same future inline.
        let (resolved, result) = match tokio::runtime::Handle::try_current() {
            Ok(handle) => handle
                .spawn(work)
                .await
                .map_err(|_| RunSubmissionError::Backend {
                    message: format!(
                        "the run submission task ended abnormally for run {}",
                        run.run_id
                    ),
                })?,
            Err(_) => work.await,
        };
        *run = resolved;
        result
    }
}

#[async_trait]
impl RunSubmissionPort for RunSubmissionService {
    async fn submit(&self, request: SubmitRun) -> Result<RunAccepted, RunSubmissionError> {
        // D-42: the write-time half of the SSRF guard -- checked BEFORE
        // any resolve/insert/enqueue work, so a rejected URL never
        // persists a run at all.
        if let Some(webhook) = &request.webhook
            && let Err(rejection) = self.ssrf_guard.check_url(&webhook.url).await
        {
            return Err(RunSubmissionError::WebhookRejected {
                reason: rejection.to_string(),
            });
        }

        let resolved = self
            .resolver
            .resolve(&request.assistant_id, request.version)
            .await?;

        // D-46: invocation-shaped -- authorize against the assistant's own
        // `allowed_roles` before ANY resolve-consequent work (insert/
        // enqueue). `paladin-web` has no visibility into `allowed_roles`
        // at all (ADR-0031), so this is the only layer that can perform
        // this check.
        Self::authorize_invocation(&request.requested_by, &resolved.allowed_roles)?;

        // D-30: only a `version: None` submission against a STORED
        // assistant freezes `latest` inside the repository's own atomic
        // insert. A pinned `version: Some(v)` uses a plain `insert` with
        // the caller's own reference; a code-registered assistant is
        // always frozen at version 1 by `CodeWorkflowResolver` itself, so
        // `insert_with_latest` would only ever fail `UnknownAssistant`
        // there (no `assistants` row for a code id).
        let use_latest = request.version.is_none() && resolved.source == AssistantSource::Stored;

        // WR-01: a caller-supplied thread must not belong to another tenant.
        if let Some(supplied) = &request.thread_id {
            self.ensure_thread_visible(supplied, &request.requested_by)
                .await?;
        }

        let thread_id = request.thread_id.unwrap_or_else(generate_thread_id);
        let mut run = Run::new(
            RunId::new_v7(),
            thread_id.clone(),
            resolved.reference,
            request.input,
        );
        if let Some(webhook) = request.webhook {
            run = run.with_webhook(webhook);
        }
        // D-08: stamp the effective attribution onto the run BEFORE it is ever inserted.
        // The submitting principal wins; `attributed_to` (a schedule-fired run's creator,
        // Phase 41 D-08) applies only when there is no principal. `None` for both (an
        // internal/same-process caller) leaves `submitted_by` `None` (D-10). The role check
        // and the thread-visibility guard above read `requested_by` alone: `attributed_to`
        // is identity only and never grants or implies a role (C13).
        if let Some(attribution) = request
            .requested_by
            .as_ref()
            .map(PrincipalRef::attribution)
            .or(request.attributed_to)
        {
            run = run.with_submitted_by(attribution);
        }

        // Phase 41 D-06/D-07: the allowance check, BEFORE any row is written, with confirm /
        // abandon on the persistence result -- the lifecycle `fork` shares.
        //
        // Phase 42 D-09/D-10: an agent-kind assistant is admitted WITH its model, so an
        // unpriced model under a ceiling is refused here (422) and a zero derived budget is a
        // 429, instead of surfacing later as a run that cannot be metered. Phase 67 D-09: a
        // workflow assistant is admitted with every model its graph names, so an unpriced node
        // model under a ceiling is refused the same way (schedule-fired runs take this path).
        let models = AdmissionModels::for_runnable(&resolved.runnable);
        self.admit_and_persist(&mut run, use_latest, models).await?;

        Ok(RunAccepted {
            run_id: run.run_id,
            thread_id: run.thread_id,
        })
    }

    /// D-16: durability first. `request_cancel` persists the flag through
    /// the repository BEFORE `cancel_if_local` ever runs -- so a crash
    /// between the two steps still leaves the durable flag written, which
    /// is all a [`super::cancel::DbCancellationProbe`] on any instance
    /// needs to see the run halt at its next superstep boundary. The local
    /// signal below is a latency optimization only, never load-bearing for
    /// correctness.
    ///
    /// D-46: when `requested_by` is `Some`, authorizes against the run's
    /// own assistant `allowed_roles` (resolved fresh -- `allowed_roles` is
    /// not itself persisted on the run row) BEFORE the durable flag is
    /// ever written; a mismatch returns [`RunSubmissionError::Forbidden`]
    /// and touches nothing.
    async fn cancel(
        &self,
        run_id: &RunId,
        requested_by: Option<PrincipalRef>,
    ) -> Result<CancelOutcome, RunSubmissionError> {
        if requested_by.is_some() {
            let run = self
                .repository
                .get(run_id)
                .await
                .map_err(map_repository_error)?
                .ok_or_else(|| RunSubmissionError::NotFound {
                    run_id: run_id.clone(),
                })?;
            // WR-02: enforce the tenant scope here, not only in the HTTP
            // controller -- any other adapter or embedder passing a fully
            // attributed principal gets the same isolation. A run the principal
            // may not see is answered exactly like a missing one.
            if let Some(principal_ref) = &requested_by
                && !RunReadScope::for_principal(principal_ref.role, &principal_ref.tenant_id)
                    .permits(&run)
            {
                return Err(RunSubmissionError::NotFound {
                    run_id: run_id.clone(),
                });
            }
            let resolved = self
                .resolver
                .resolve(&run.assistant.assistant_id, Some(run.assistant.version))
                .await?;
            Self::authorize_invocation(&requested_by, &resolved.allowed_roles)?;
        }

        let status = self
            .repository
            .request_cancel(run_id)
            .await
            .map_err(map_cancel_error)?;

        let was_local = self.local_tokens.cancel_if_local(run_id).await;

        Ok(CancelOutcome {
            run_id: run_id.clone(),
            status,
            was_local,
        })
    }

    /// D-45: validates the fork point exists (via the wired
    /// [`WaypointPort`]), copies the assistant reference from the thread's
    /// most recent run, then inserts and enqueues a NEW run carrying
    /// `fork_from`. Subject to the same busy-thread and SSRF checks
    /// [`RunSubmissionPort::submit`] enforces, and to the same Treasurer allowance check
    /// (Phase 41, D-06): an exhausted principal is refused with
    /// [`RunSubmissionError::AllowanceExhausted`] before the fork's run row is written.
    async fn fork(&self, request: ForkRun) -> Result<RunAccepted, RunSubmissionError> {
        // D-42: same write-time SSRF guard `submit` runs.
        if let Some(webhook) = &request.webhook
            && let Err(rejection) = self.ssrf_guard.check_url(&webhook.url).await
        {
            return Err(RunSubmissionError::WebhookRejected {
                reason: rejection.to_string(),
            });
        }

        // WR-01: run the tenant guard first, so neither the busy-thread nor the
        // waypoint checks below can confirm another tenant's thread exists.
        self.ensure_thread_visible(&request.thread_id, &request.requested_by)
            .await?;

        // D-17/D-18: a thread with an active run cannot accept a fork
        // either -- the busy invariant is thread-wide, not run-specific.
        if self
            .repository
            .active_run_for_thread(&request.thread_id)
            .await
            .map_err(map_repository_error)?
            .is_some()
        {
            return Err(RunSubmissionError::ThreadBusy {
                thread_id: request.thread_id.clone(),
            });
        }

        // D-45: validate the fork point exists on this thread. Failing
        // closed (`NotWired`) when no `WaypointPort` is wired is the
        // honest answer -- this service cannot correctly skip the check
        // and still claim to have performed it.
        let waypoints = self
            .waypoints
            .as_ref()
            .ok_or(RunSubmissionError::NotWired)?;
        waypoints
            .get(&request.thread_id, &request.from_waypoint_id)
            .await
            .map_err(|e| RunSubmissionError::Backend {
                message: e.to_string(),
            })?
            .ok_or_else(|| RunSubmissionError::UnknownWaypoint {
                thread_id: request.thread_id.clone(),
                waypoint_id: request.from_waypoint_id.to_string(),
            })?;

        // Copy the assistant reference from the thread's most recent run
        // (submitted_at DESC, so `limit: 1` is the latest one).
        let page = self
            .repository
            .list(RunQuery {
                thread_id: Some(request.thread_id.clone()),
                limit: 1,
                ..Default::default()
            })
            .await
            .map_err(map_repository_error)?;
        let Some(latest) = page.items.into_iter().next() else {
            return Err(RunSubmissionError::UnknownThread {
                thread_id: request.thread_id.clone(),
            });
        };

        // D-46: same invocation-shaped authorization `submit`/`cancel`
        // enforce, resolved fresh from the copied assistant reference.
        let resolved = self
            .resolver
            .resolve(
                &latest.assistant.assistant_id,
                Some(latest.assistant.version),
            )
            .await?;
        Self::authorize_invocation(&request.requested_by, &resolved.allowed_roles)?;

        let fork_spec = ForkSpec {
            from_waypoint_id: request.from_waypoint_id.to_string(),
            edit: request.edit,
        };
        let mut run = Run::new(
            RunId::new_v7(),
            request.thread_id.clone(),
            latest.assistant.clone(),
            serde_json::json!({}),
        )
        .with_fork_from(fork_spec);
        if let Some(principal_ref) = &request.requested_by {
            run = run.with_submitted_by(principal_ref.attribution());
        }
        if let Some(webhook) = request.webhook {
            run = run.with_webhook(webhook);
        }

        // Phase 41 D-06/D-07: a fork starts spend exactly like a submit, so it runs the same
        // admit -> insert -> enqueue -> confirm / abandon lifecycle. The fork's run row pins the
        // assistant version it copied, so `use_latest` is `false` (a plain `insert`).
        //
        // Phase 67 D-12: a workflow fork is held to the same node-model check as a submit; any
        // other runnable keeps the plain `admit` a fork has always used.
        let models = match &resolved.runnable {
            Runnable::Workflow(_) => AdmissionModels::for_runnable(&resolved.runnable),
            _ => AdmissionModels::None,
        };
        self.admit_and_persist(&mut run, false, models).await?;

        Ok(RunAccepted {
            run_id: run.run_id,
            thread_id: run.thread_id,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::services::run::resolver::{
        AssistantResolver, CodeWorkflowResolver, ResolveError, ResolvedAssistant, Runnable,
    };
    use async_trait::async_trait;
    use paladin_battalion::engine::{EngineLimits, WarGraph};
    use paladin_core::platform::container::assistant::{
        AssistantDefinition, AssistantId, AssistantKind, NewAssistantVersion,
    };
    use paladin_core::platform::container::battlefield::BattlefieldSchema;
    use paladin_ports::output::assistant_repository_port::AssistantRepositoryPort;
    use paladin_storage::assistant::in_memory::InMemoryAssistantRepository;
    use paladin_storage::run::in_memory::InMemoryRunRepository;
    use paladin_storage::run_queue::in_memory::InMemoryRunQueue;

    fn empty_graph() -> Arc<WarGraph> {
        Arc::new(WarGraph::new(
            BattlefieldSchema::new(vec![]),
            EngineLimits::default(),
        ))
    }

    /// A graph with one Paladin node per entry of `models`, registered in the given order
    /// (Phase 67 D-09: workflow admission reads the models the graph names).
    pub(super) fn graph_on_models(models: &[&str]) -> Arc<WarGraph> {
        use paladin_battalion::engine::{InputMapping, NodeSpec};
        use paladin_core::base::entity::Entity;
        use paladin_core::platform::container::battlefield::FieldName;
        use paladin_core::platform::container::paladin::PaladinData;
        use paladin_core::platform::container::waypoint::NodeId;

        let mut graph = WarGraph::new(BattlefieldSchema::new(vec![]), EngineLimits::default());
        for (index, model) in models.iter().enumerate() {
            let name = format!("node-{index}");
            graph.add_node(
                NodeId::new(name.clone()),
                NodeSpec::paladin(
                    Entity::new(
                        PaladinData {
                            name: name.clone(),
                            system_prompt: "system".to_string(),
                            model: (*model).to_string(),
                            ..Default::default()
                        },
                        Some(name),
                    ),
                    InputMapping::new("hi"),
                    FieldName::new("result").unwrap(),
                ),
            );
        }
        Arc::new(graph)
    }

    fn service_with(
        resolver: CodeWorkflowResolver,
    ) -> (
        RunSubmissionService,
        Arc<dyn RunRepositoryPort>,
        Arc<dyn RunQueuePort>,
    ) {
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let service =
            RunSubmissionService::new(repository.clone(), queue.clone(), Arc::new(resolver));
        (service, repository, queue)
    }

    #[tokio::test]
    async fn submit_inserts_and_enqueues_exactly_once() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, queue) = service_with(resolver);

        let accepted = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap();

        let stored = repository.get(&accepted.run_id).await.unwrap();
        assert!(stored.is_some());
        assert_eq!(queue.depth().await.unwrap(), 1);
    }

    // --- D-42: write-time SSRF guard ---------------------------------------

    #[tokio::test]
    async fn submit_with_a_loopback_webhook_url_is_rejected_and_touches_nothing() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, _repository, queue) = service_with(resolver);

        let err = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: Some(paladin_core::platform::container::run::WebhookSpec {
                    url: "http://127.0.0.1/hook".to_string(),
                    secret: None,
                    events: vec![],
                }),
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap_err();

        assert!(matches!(err, RunSubmissionError::WebhookRejected { .. }));
        assert_eq!(
            queue.depth().await.unwrap(),
            0,
            "a rejected webhook URL must never enqueue a run"
        );
    }

    #[tokio::test]
    async fn submit_with_allow_private_guard_accepts_a_loopback_webhook_url() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);
        let service = service.with_ssrf_guard(super::super::webhook::SsrfGuard::new(true));

        let accepted = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: Some(paladin_core::platform::container::run::WebhookSpec {
                    url: "http://127.0.0.1/hook".to_string(),
                    secret: None,
                    events: vec![],
                }),
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap();

        assert!(repository.get(&accepted.run_id).await.unwrap().is_some());
    }

    #[tokio::test]
    async fn submit_generates_a_thread_id_when_none_supplied() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, _repository, _queue) = service_with(resolver);

        let accepted = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap();
        assert!(!accepted.thread_id.as_str().is_empty());
    }

    #[tokio::test]
    async fn submit_unknown_assistant_errors_and_touches_nothing() {
        let resolver = CodeWorkflowResolver::new();
        let (service, _repository, queue) = service_with(resolver);

        let err = service
            .submit(SubmitRun {
                assistant_id: "nope".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(err, RunSubmissionError::UnknownAssistant { .. }));
        assert_eq!(queue.depth().await.unwrap(), 0);
    }

    #[tokio::test]
    async fn submit_second_run_on_busy_thread_returns_thread_busy() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, _repository, _queue) = service_with(resolver);
        let thread_id = ThreadId::new("shared-thread").unwrap();

        service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: Some(thread_id.clone()),
                input: serde_json::json!({}),
                webhook: None,
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap();

        let err = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: Some(thread_id),
                input: serde_json::json!({}),
                webhook: None,
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(err, RunSubmissionError::ThreadBusy { .. }));
    }

    // --- D-30: `insert_with_latest` freezes a stored assistant's version ---

    /// A minimal `AssistantResolver` test double that always resolves
    /// `assistant_id` to the empty graph at whatever version is requested
    /// (or `1` when `None`), with `source: AssistantSource::Stored` --
    /// proving `submit`'s own routing decision (`use_latest`) rather than
    /// re-testing `StoredAssistantResolver` itself (owned by
    /// `services::assistant::resolver`).
    struct StubStoredResolver;

    #[async_trait]
    impl AssistantResolver for StubStoredResolver {
        async fn resolve(
            &self,
            assistant_id: &str,
            version: Option<u32>,
        ) -> Result<ResolvedAssistant, ResolveError> {
            Ok(ResolvedAssistant {
                reference: paladin_core::platform::container::run::AssistantRef {
                    assistant_id: assistant_id.to_string(),
                    version: version.unwrap_or(1),
                },
                runnable: Runnable::Workflow(empty_graph()),
                allowed_roles: Vec::new(),
                source: AssistantSource::Stored,
            })
        }
    }

    #[tokio::test]
    async fn submit_without_version_against_a_stored_assistant_freezes_latest() {
        let assistants = Arc::new(InMemoryAssistantRepository::new());
        let id = AssistantId::new("stored-wf").unwrap();
        assistants
            .create(
                &id,
                NewAssistantVersion {
                    definition: AssistantDefinition {
                        kind: AssistantKind::Workflow,
                        body: serde_json::json!({}),
                    },
                    created_by: None,
                    note: None,
                },
            )
            .await
            .unwrap();
        // Publish a second version so `latest` (2) differs from the
        // resolver's own hardcoded fallback (1) -- proving the run's
        // persisted version comes from the REPOSITORY's atomic freeze, not
        // from whatever the resolver happened to return.
        assistants
            .append_version(
                &id,
                NewAssistantVersion {
                    definition: AssistantDefinition {
                        kind: AssistantKind::Workflow,
                        body: serde_json::json!({}),
                    },
                    created_by: None,
                    note: None,
                },
            )
            .await
            .unwrap();

        let repository: Arc<dyn RunRepositoryPort> =
            Arc::new(InMemoryRunRepository::new().with_assistants(Arc::clone(&assistants)));
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let service =
            RunSubmissionService::new(Arc::clone(&repository), queue, Arc::new(StubStoredResolver));

        let accepted = service
            .submit(SubmitRun {
                assistant_id: "stored-wf".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap();

        let stored = repository.get(&accepted.run_id).await.unwrap().unwrap();
        assert_eq!(
            stored.assistant.version, 2,
            "the run must be frozen at the repository's own latest (2), not the \
             resolver's hardcoded fallback (1)"
        );
    }

    #[tokio::test]
    async fn submit_with_explicit_version_uses_a_pinned_insert_not_latest() {
        let assistants = Arc::new(InMemoryAssistantRepository::new());
        let id = AssistantId::new("stored-wf-pinned").unwrap();
        assistants
            .create(
                &id,
                NewAssistantVersion {
                    definition: AssistantDefinition {
                        kind: AssistantKind::Workflow,
                        body: serde_json::json!({}),
                    },
                    created_by: None,
                    note: None,
                },
            )
            .await
            .unwrap();
        assistants
            .append_version(
                &id,
                NewAssistantVersion {
                    definition: AssistantDefinition {
                        kind: AssistantKind::Workflow,
                        body: serde_json::json!({}),
                    },
                    created_by: None,
                    note: None,
                },
            )
            .await
            .unwrap();

        let repository: Arc<dyn RunRepositoryPort> =
            Arc::new(InMemoryRunRepository::new().with_assistants(Arc::clone(&assistants)));
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let service =
            RunSubmissionService::new(Arc::clone(&repository), queue, Arc::new(StubStoredResolver));

        let accepted = service
            .submit(SubmitRun {
                assistant_id: "stored-wf-pinned".to_string(),
                version: Some(1),
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap();

        let stored = repository.get(&accepted.run_id).await.unwrap().unwrap();
        assert_eq!(
            stored.assistant.version, 1,
            "a pinned version: Some(1) must be inserted verbatim, ignoring the \
             assistant's later-published latest (2)"
        );
    }

    // --- Phase 40 (TENANT-01/02, D-08): principal attribution stamped on submit ---

    fn principal_ref(tenant: &str, api_key_id: &str, role: UserRole) -> PrincipalRef {
        PrincipalRef::new(
            api_key_id,
            paladin_core::platform::container::principal::TenantId::new(tenant).unwrap(),
            role,
        )
    }

    #[tokio::test]
    async fn submit_records_the_requesting_principal_attribution() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);

        let accepted = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: Some(principal_ref("acme", "svc-a", UserRole::User)),
                attributed_to: None,
            })
            .await
            .unwrap();

        let stored = repository.get(&accepted.run_id).await.unwrap().unwrap();
        assert_eq!(
            stored.submitted_by,
            Some(
                paladin_core::platform::container::principal::RunAttribution::new(
                    paladin_core::platform::container::principal::TenantId::new("acme").unwrap(),
                    "svc-a",
                )
            )
        );
    }

    #[tokio::test]
    async fn submit_without_a_principal_records_no_attribution() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);

        let accepted = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: None,
                attributed_to: None,
            })
            .await
            .unwrap();

        let stored = repository.get(&accepted.run_id).await.unwrap().unwrap();
        assert!(stored.submitted_by.is_none());
    }

    #[tokio::test]
    async fn two_submissions_by_one_principal_carry_identical_attribution() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);
        let principal = principal_ref("acme", "svc-a", UserRole::User);

        let first = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: Some(principal.clone()),
                attributed_to: None,
            })
            .await
            .unwrap();
        let second = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: Some(principal),
                attributed_to: None,
            })
            .await
            .unwrap();

        let first_stored = repository.get(&first.run_id).await.unwrap().unwrap();
        let second_stored = repository.get(&second.run_id).await.unwrap().unwrap();
        assert_eq!(first_stored.submitted_by, second_stored.submitted_by);
    }

    #[tokio::test]
    async fn submit_forbidden_role_is_read_from_the_principal_ref() {
        struct StubRoleRestrictedResolver;

        #[async_trait]
        impl AssistantResolver for StubRoleRestrictedResolver {
            async fn resolve(
                &self,
                assistant_id: &str,
                version: Option<u32>,
            ) -> Result<ResolvedAssistant, ResolveError> {
                Ok(ResolvedAssistant {
                    reference: paladin_core::platform::container::run::AssistantRef {
                        assistant_id: assistant_id.to_string(),
                        version: version.unwrap_or(1),
                    },
                    runnable: Runnable::Workflow(empty_graph()),
                    allowed_roles: vec![UserRole::Admin],
                    source: AssistantSource::Code,
                })
            }
        }

        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let service =
            RunSubmissionService::new(repository, queue, Arc::new(StubRoleRestrictedResolver));

        let err = service
            .submit(SubmitRun {
                assistant_id: "wf1".to_string(),
                version: None,
                thread_id: None,
                input: serde_json::json!({}),
                webhook: None,
                requested_by: Some(principal_ref("acme", "svc-a", UserRole::User)),
                attributed_to: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(err, RunSubmissionError::Forbidden { .. }));
    }

    // --- Phase 40 review-fix (WR-01/WR-02): tenant isolation on the write paths ---

    fn submit_on_thread(thread: &str, requested_by: Option<PrincipalRef>) -> SubmitRun {
        SubmitRun {
            assistant_id: "wf1".to_string(),
            version: None,
            thread_id: Some(ThreadId::new(thread).unwrap()),
            input: serde_json::json!({}),
            webhook: None,
            requested_by,
            attributed_to: None,
        }
    }

    /// WR-01: a `User` principal of another tenant must not be able to run
    /// against a Thread whose owner run belongs to a different tenant, and the
    /// rejection is the SAME `UnknownThread` a fork against a thread with no
    /// runs answers -- never `ThreadBusy`, which would confirm the thread
    /// exists.
    #[tokio::test]
    async fn submit_on_another_tenants_thread_is_rejected_as_unknown_thread() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, queue) = service_with(resolver);

        service
            .submit(submit_on_thread(
                "acme-thread",
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap();

        let err = service
            .submit(submit_on_thread(
                "acme-thread",
                Some(principal_ref("globex", "svc-b", UserRole::User)),
            ))
            .await
            .unwrap_err();
        assert!(
            matches!(err, RunSubmissionError::UnknownThread { .. }),
            "cross-tenant thread submit must look like an unknown thread, got {err:?}"
        );
        assert_eq!(queue.depth().await.unwrap(), 1, "nothing may be enqueued");
        let all = repository
            .list(RunQuery {
                limit: 10,
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(all.items.len(), 1, "nothing may be inserted");
    }

    /// WR-01 controls: the owning tenant, an Admin, an internal (`None`)
    /// caller, and a thread with no runs are all NOT blocked by the tenant
    /// guard (the owner and Admin reach the ordinary busy-thread check).
    #[tokio::test]
    async fn submit_thread_tenant_guard_admits_owner_admin_internal_and_fresh_threads() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, _repository, _queue) = service_with(resolver);

        service
            .submit(submit_on_thread(
                "acme-thread",
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap();

        for requester in [
            Some(principal_ref("acme", "svc-a2", UserRole::User)),
            Some(principal_ref("ops-tenant", "ops", UserRole::Admin)),
            None,
        ] {
            let err = service
                .submit(submit_on_thread("acme-thread", requester))
                .await
                .unwrap_err();
            assert!(
                matches!(err, RunSubmissionError::ThreadBusy { .. }),
                "owner/admin/internal must pass the tenant guard and reach the busy check, got {err:?}"
            );
        }

        // A thread with no runs stays open to any principal.
        service
            .submit(submit_on_thread(
                "fresh-thread",
                Some(principal_ref("globex", "svc-b", UserRole::User)),
            ))
            .await
            .unwrap();
    }

    /// D-02 (WINDOWS rows 86/87, T-57-09): the submit guard reads the thread's **owner
    /// run** (its earliest attributed run), not its newest. acme owns the thread; a later
    /// globex run is the newest. An acme principal is admitted and a globex principal is
    /// refused as an unknown thread, so a tenant that only touched the thread later cannot
    /// submit onto it.
    #[tokio::test]
    async fn submit_guard_reads_the_owner_run_not_the_newest_run() {
        use paladin_core::platform::container::run::RunStatus;

        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, queue) = service_with(resolver);

        let accepted = service
            .submit(submit_on_thread(
                "acme-thread",
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap();
        let acme_run = repository.get(&accepted.run_id).await.unwrap().unwrap();
        let mut globex_run = Run::new(
            RunId::new_v7(),
            acme_run.thread_id.clone(),
            acme_run.assistant.clone(),
            serde_json::json!({}),
        )
        .with_submitted_by(principal_ref("globex", "svc-b", UserRole::User).attribution());
        globex_run.submitted_at = acme_run.submitted_at + chrono::Duration::seconds(1);

        // Finish acme's run so the next insert is not `ThreadBusy`, add globex's run as the
        // newest, and finish that too: the thread is idle, owned by acme, newest run globex's.
        for (run, insert) in [(&acme_run, false), (&globex_run, true)] {
            if insert {
                repository.insert(run).await.unwrap();
            }
            repository
                .update_status(
                    &run.run_id,
                    RunStatus::Queued,
                    RunStatus::Running,
                    Utc::now(),
                )
                .await
                .unwrap();
            repository
                .update_status(
                    &run.run_id,
                    RunStatus::Running,
                    RunStatus::Completed,
                    Utc::now(),
                )
                .await
                .unwrap();
        }
        let depth_before = queue.depth().await.unwrap();

        let err = service
            .submit(submit_on_thread(
                "acme-thread",
                Some(principal_ref("globex", "svc-b", UserRole::User)),
            ))
            .await
            .unwrap_err();
        assert!(
            matches!(err, RunSubmissionError::UnknownThread { .. }),
            "the newest run's tenant does not own the thread, got {err:?}"
        );
        assert_eq!(
            queue.depth().await.unwrap(),
            depth_before,
            "a refused submit enqueues nothing"
        );

        service
            .submit(submit_on_thread(
                "acme-thread",
                Some(principal_ref("acme", "svc-a2", UserRole::User)),
            ))
            .await
            .expect("the owner tenant is admitted although the newest run is globex's");
    }

    /// WR-01 (fork): a `User` of another tenant forking a thread whose owner
    /// run is not theirs gets the uniform `UnknownThread`, before the
    /// busy-thread / waypoint checks can confirm the thread exists.
    #[tokio::test]
    async fn fork_on_another_tenants_thread_is_rejected_as_unknown_thread() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, _repository, queue) = service_with(resolver);

        service
            .submit(submit_on_thread(
                "acme-thread",
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap();

        let fork_as = |requested_by: Option<PrincipalRef>| ForkRun {
            thread_id: ThreadId::new("acme-thread").unwrap(),
            from_waypoint_id: paladin_core::platform::container::waypoint::WaypointId::new(),
            edit: None,
            webhook: None,
            requested_by,
        };

        let err = service
            .fork(fork_as(Some(principal_ref(
                "globex",
                "svc-b",
                UserRole::User,
            ))))
            .await
            .unwrap_err();
        assert!(
            matches!(err, RunSubmissionError::UnknownThread { .. }),
            "cross-tenant fork must look like an unknown thread, got {err:?}"
        );
        assert_eq!(queue.depth().await.unwrap(), 1, "nothing may be enqueued");

        // Control: the owning tenant passes the guard and reaches the ordinary
        // busy-thread check (the thread's only run is still active).
        let err = service
            .fork(fork_as(Some(principal_ref(
                "acme",
                "svc-a2",
                UserRole::User,
            ))))
            .await
            .unwrap_err();
        assert!(matches!(err, RunSubmissionError::ThreadBusy { .. }));
    }

    /// WR-02: `cancel` enforces the tenant scope itself -- another tenant's
    /// `User` gets the same `NotFound` a missing run yields, and the durable
    /// cancel flag is never written.
    #[tokio::test]
    async fn cancel_of_another_tenants_run_is_not_found_and_writes_nothing() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);

        let accepted = service
            .submit(submit_on_thread(
                "acme-thread",
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap();

        let err = service
            .cancel(
                &accepted.run_id,
                Some(principal_ref("globex", "svc-b", UserRole::User)),
            )
            .await
            .unwrap_err();
        assert!(
            matches!(&err, RunSubmissionError::NotFound { run_id } if *run_id == accepted.run_id),
            "cross-tenant cancel must look like a missing run, got {err:?}"
        );
        let stored = repository.get(&accepted.run_id).await.unwrap().unwrap();
        assert!(
            !stored.cancel_requested,
            "a rejected cancel must not persist the cancel flag"
        );
    }

    /// WR-02 controls: the owning tenant and an Admin can cancel.
    #[tokio::test]
    async fn cancel_admits_the_owning_tenant_and_admin() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);

        let first = service
            .submit(submit_on_thread(
                "t-own",
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap();
        service
            .cancel(
                &first.run_id,
                Some(principal_ref("acme", "svc-a2", UserRole::User)),
            )
            .await
            .unwrap();
        assert!(
            repository
                .get(&first.run_id)
                .await
                .unwrap()
                .unwrap()
                .cancel_requested
        );

        let second = service
            .submit(submit_on_thread(
                "t-admin",
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap();
        service
            .cancel(
                &second.run_id,
                Some(principal_ref("ops-tenant", "ops", UserRole::Admin)),
            )
            .await
            .unwrap();
    }

    // --- Phase 41 (41-01): the Treasurer admission slot --------------------

    use paladin_core::platform::container::allowance::{
        Admission, AllowanceLimitKind, AllowanceRefusal, AllowanceScopeKind,
    };
    use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    use std::sync::Mutex;

    /// What a [`RecordingTreasurer`] answers to `admit`.
    enum Script {
        Admit,
        Refuse,
        Backend,
    }

    /// An `AllowanceAdmissionPort` double that returns a scripted result and records every
    /// `admit` / `confirm` / `abandon` call.
    struct RecordingTreasurer {
        script: Script,
        /// When set, `admit` first does a real `yield_now` (a genuine `Pending`) and only then
        /// counts the call, so a future dropped while parked there never counts it.
        yielding: bool,
        /// One permit gained at the end of each `confirm` and `abandon` (level-triggered, so a
        /// test awaiting it never misses a settlement that already happened).
        settled: Arc<tokio::sync::Semaphore>,
        admits: Mutex<u32>,
        confirms: Mutex<u32>,
        abandons: Mutex<u32>,
        last_run_id: Mutex<Option<RunId>>,
        last_subject: Mutex<Option<paladin_core::platform::container::principal::RunAttribution>>,
    }

    impl RecordingTreasurer {
        fn new(script: Script) -> Arc<Self> {
            Self::build(script, false)
        }

        /// Like [`RecordingTreasurer::new`], with `admit` yielding first (the drop-loop shim).
        fn yielding(script: Script) -> Arc<Self> {
            Self::build(script, true)
        }

        fn build(script: Script, yielding: bool) -> Arc<Self> {
            Arc::new(Self {
                script,
                yielding,
                settled: Arc::new(tokio::sync::Semaphore::new(0)),
                admits: Mutex::new(0),
                confirms: Mutex::new(0),
                abandons: Mutex::new(0),
                last_run_id: Mutex::new(None),
                last_subject: Mutex::new(None),
            })
        }

        /// The subject the most recent `admit` was called with.
        fn last_subject(
            &self,
        ) -> Option<paladin_core::platform::container::principal::RunAttribution> {
            self.last_subject.lock().unwrap().clone()
        }

        /// The run id the most recent `admit` was called with.
        fn last_run_id(&self) -> Option<RunId> {
            self.last_run_id.lock().unwrap().clone()
        }

        /// Wait for one settlement (a `confirm` or an `abandon`) that has finished.
        async fn wait_settled(&self) {
            self.settled
                .acquire()
                .await
                .expect("the settled semaphore is never closed")
                .forget();
        }

        fn counts(&self) -> (u32, u32, u32) {
            (
                *self.admits.lock().unwrap(),
                *self.confirms.lock().unwrap(),
                *self.abandons.lock().unwrap(),
            )
        }
    }

    #[async_trait]
    impl AllowanceAdmissionPort for RecordingTreasurer {
        async fn admit(
            &self,
            subject: &paladin_core::platform::container::principal::RunAttribution,
            run_id: Option<&RunId>,
        ) -> Result<Admission, AdmissionError> {
            if self.yielding {
                tokio::task::yield_now().await;
            }
            *self.admits.lock().unwrap() += 1;
            *self.last_subject.lock().unwrap() = Some(subject.clone());
            *self.last_run_id.lock().unwrap() = run_id.cloned();
            match self.script {
                Script::Admit => Ok(Admission::none()),
                Script::Refuse => {
                    let usd = CurrencyCode::new("USD").unwrap();
                    Err(AdmissionError::Refused(AllowanceRefusal {
                        scope_kind: AllowanceScopeKind::ApiKey,
                        limit_kind: AllowanceLimitKind::Lifetime,
                        balance: Cost::new(10, usd.clone()),
                        ceiling: Cost::new(10, usd),
                        window: None,
                        evaluated_at: Utc::now(),
                    }))
                }
                Script::Backend => Err(AdmissionError::Backend {
                    message: "ledger down".to_string(),
                }),
            }
        }

        async fn confirm(&self, _admission: &Admission) {
            *self.confirms.lock().unwrap() += 1;
            self.settled.add_permits(1);
        }

        async fn abandon(&self, _admission: &Admission) {
            *self.abandons.lock().unwrap() += 1;
            self.settled.add_permits(1);
        }
    }

    fn submit_as(thread: Option<&str>, requested_by: Option<PrincipalRef>) -> SubmitRun {
        SubmitRun {
            assistant_id: "wf1".to_string(),
            version: None,
            thread_id: thread.map(|t| ThreadId::new(t).unwrap()),
            input: serde_json::json!({}),
            webhook: None,
            requested_by,
            attributed_to: None,
        }
    }

    // --- Phase 41 (41-05, D-08): attributed_to for principal-less (schedule-fired) runs ---

    fn acme_ops() -> paladin_core::platform::container::principal::RunAttribution {
        paladin_core::platform::container::principal::RunAttribution::new(
            paladin_core::platform::container::principal::TenantId::new("acme").unwrap(),
            "ops",
        )
    }

    #[tokio::test]
    async fn attributed_to_attributes_and_admits_a_principal_less_submission() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let service = service.with_treasurer(treasurer.clone());

        let mut request = submit_as(None, None);
        request.attributed_to = Some(acme_ops());
        let accepted = service.submit(request).await.unwrap();

        let stored = repository.get(&accepted.run_id).await.unwrap().unwrap();
        assert_eq!(stored.submitted_by, Some(acme_ops()));
        assert_eq!(treasurer.last_subject(), Some(acme_ops()));
        assert_eq!(treasurer.counts(), (1, 1, 0));
    }

    #[tokio::test]
    async fn requested_by_takes_precedence_over_attributed_to() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let service = service.with_treasurer(treasurer.clone());

        let principal = principal_ref("globex", "svc-b", UserRole::User);
        let mut request = submit_as(None, Some(principal.clone()));
        request.attributed_to = Some(acme_ops());
        let accepted = service.submit(request).await.unwrap();

        let stored = repository.get(&accepted.run_id).await.unwrap().unwrap();
        assert_eq!(stored.submitted_by, Some(principal.attribution()));
        assert_eq!(treasurer.last_subject(), Some(principal.attribution()));
    }

    #[tokio::test]
    async fn attributed_to_never_triggers_the_role_check() {
        struct RestrictedToUsers;

        #[async_trait]
        impl AssistantResolver for RestrictedToUsers {
            async fn resolve(
                &self,
                assistant_id: &str,
                version: Option<u32>,
            ) -> Result<ResolvedAssistant, ResolveError> {
                Ok(ResolvedAssistant {
                    reference: paladin_core::platform::container::run::AssistantRef {
                        assistant_id: assistant_id.to_string(),
                        version: version.unwrap_or(1),
                    },
                    runnable: Runnable::Workflow(empty_graph()),
                    allowed_roles: vec![UserRole::User],
                    source: AssistantSource::Code,
                })
            }
        }

        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let service =
            RunSubmissionService::new(repository.clone(), queue, Arc::new(RestrictedToUsers));

        // Written decision (D-08, C13): the attribution is identity only. A submission that
        // carries nothing but `attributed_to` is still an internal caller as far as the
        // invocation role check goes, so the restricted assistant accepts it.
        let mut request = submit_as(None, None);
        request.attributed_to = Some(acme_ops());
        let accepted = service.submit(request).await.unwrap();
        let stored = repository.get(&accepted.run_id).await.unwrap().unwrap();
        assert_eq!(stored.submitted_by, Some(acme_ops()));

        // Control: a real principal whose role is not allowed is still refused.
        let err = service
            .submit(submit_as(
                None,
                Some(principal_ref("acme", "ops", UserRole::Admin)),
            ))
            .await
            .unwrap_err();
        assert!(matches!(err, RunSubmissionError::Forbidden { .. }));
    }

    // --- 41-REVIEW WR-01 (plan 57-14): a dropped submission settles its admission ---------

    /// A repository whose `insert` signals `entered` and then parks until `release` gains a
    /// permit, so a test can drop a submission after admission and while its run row is being
    /// written. Every call is delegated to an in-memory repository.
    struct ParkingRepository {
        inner: InMemoryRunRepository,
        entered: Arc<tokio::sync::Notify>,
        release: Arc<tokio::sync::Semaphore>,
    }

    #[async_trait]
    impl RunRepositoryPort for ParkingRepository {
        async fn insert(&self, run: &Run) -> Result<(), RunRepositoryError> {
            self.entered.notify_one();
            self.release
                .acquire()
                .await
                .expect("the release semaphore is never closed")
                .forget();
            self.inner.insert(run).await
        }

        async fn get(&self, run_id: &RunId) -> Result<Option<Run>, RunRepositoryError> {
            self.inner.get(run_id).await
        }

        async fn update_status(
            &self,
            run_id: &RunId,
            from: paladin_core::platform::container::run::RunStatus,
            to: paladin_core::platform::container::run::RunStatus,
            at: chrono::DateTime<Utc>,
        ) -> Result<(), RunRepositoryError> {
            self.inner.update_status(run_id, from, to, at).await
        }

        async fn record_outcome(
            &self,
            run_id: &RunId,
            outcome: paladin_ports::output::run_repository_port::RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            self.inner.record_outcome(run_id, outcome).await
        }

        async fn transition_with_outcome(
            &self,
            run_id: &RunId,
            from: paladin_core::platform::container::run::RunStatus,
            to: paladin_core::platform::container::run::RunStatus,
            at: chrono::DateTime<Utc>,
            outcome: paladin_ports::output::run_repository_port::RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            self.inner
                .transition_with_outcome(run_id, from, to, at, outcome)
                .await
        }

        async fn list(
            &self,
            query: RunQuery,
        ) -> Result<paladin_ports::output::run_repository_port::RunPage, RunRepositoryError>
        {
            self.inner.list(query).await
        }

        async fn active_run_for_thread(
            &self,
            thread_id: &ThreadId,
        ) -> Result<Option<Run>, RunRepositoryError> {
            self.inner.active_run_for_thread(thread_id).await
        }

        async fn request_cancel(
            &self,
            run_id: &RunId,
        ) -> Result<paladin_core::platform::container::run::RunStatus, RunRepositoryError> {
            self.inner.request_cancel(run_id).await
        }

        async fn is_cancel_requested(
            &self,
            thread_id: &ThreadId,
        ) -> Result<bool, RunRepositoryError> {
            self.inner.is_cancel_requested(thread_id).await
        }

        async fn bump_attempt(&self, run_id: &RunId) -> Result<u32, RunRepositoryError> {
            self.inner.bump_attempt(run_id).await
        }

        async fn record_resume(
            &self,
            run_id: &RunId,
            responses: Vec<paladin_core::platform::container::parley::ParleyResponse>,
        ) -> Result<u32, RunRepositoryError> {
            self.inner.record_resume(run_id, responses).await
        }

        async fn clear_pending_responses(&self, run_id: &RunId) -> Result<(), RunRepositoryError> {
            self.inner.clear_pending_responses(run_id).await
        }
    }

    /// A queue whose `enqueue` signals `entered` and then parks until `release` gains a permit,
    /// so a test can drop a submission after its run row is written and while it is queued.
    struct ParkingQueue {
        inner: InMemoryRunQueue,
        entered: Arc<tokio::sync::Notify>,
        release: Arc<tokio::sync::Semaphore>,
    }

    #[async_trait]
    impl RunQueuePort for ParkingQueue {
        async fn enqueue(&self, run: QueuedRun) -> Result<(), QueueError> {
            self.entered.notify_one();
            self.release
                .acquire()
                .await
                .expect("the release semaphore is never closed")
                .forget();
            self.inner.enqueue(run).await
        }

        async fn dequeue(
            &self,
            lease: std::time::Duration,
        ) -> Result<Option<paladin_ports::output::run_queue_port::LeasedRun>, QueueError> {
            self.inner.dequeue(lease).await
        }

        async fn extend_lease(
            &self,
            _token: &paladin_ports::output::run_queue_port::LeaseToken,
            _lease: std::time::Duration,
        ) -> Result<(), QueueError> {
            Ok(())
        }

        async fn ack(
            &self,
            _token: &paladin_ports::output::run_queue_port::LeaseToken,
        ) -> Result<(), QueueError> {
            Ok(())
        }

        async fn nack(
            &self,
            _token: &paladin_ports::output::run_queue_port::LeaseToken,
            _requeue_delay: std::time::Duration,
        ) -> Result<(), QueueError> {
            Ok(())
        }

        async fn depth(&self) -> Result<u64, QueueError> {
            self.inner.depth().await
        }
    }

    /// Park-and-release test rig: a submit by an `acme` user, a service over doubles that park
    /// in `insert` (or `enqueue`) until released.
    fn parked_rig_service(
        repository: Arc<dyn RunRepositoryPort>,
        queue: Arc<dyn RunQueuePort>,
        treasurer: &Arc<RecordingTreasurer>,
    ) -> Arc<RunSubmissionService> {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        Arc::new(
            RunSubmissionService::new(repository, queue, Arc::new(resolver))
                .with_treasurer(treasurer.clone()),
        )
    }

    fn user_submit() -> SubmitRun {
        submit_as(None, Some(principal_ref("acme", "svc-a", UserRole::User)))
    }

    #[tokio::test]
    async fn a_submission_dropped_while_its_row_is_written_still_persists_and_confirms() {
        let entered = Arc::new(tokio::sync::Notify::new());
        let release = Arc::new(tokio::sync::Semaphore::new(0));
        let inner_repository = Arc::new(ParkingRepository {
            inner: InMemoryRunRepository::new(),
            entered: entered.clone(),
            release: release.clone(),
        });
        let repository: Arc<dyn RunRepositoryPort> = inner_repository.clone();
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let service = parked_rig_service(repository.clone(), queue.clone(), &treasurer);

        let caller = {
            let service = Arc::clone(&service);
            tokio::spawn(async move { service.submit(user_submit()).await })
        };
        entered.notified().await;
        caller.abort();
        let _ = caller.await;
        release.add_permits(1);
        treasurer.wait_settled().await;

        assert_eq!(
            treasurer.counts(),
            (1, 1, 0),
            "the detached task wrote the row, so its admission is confirmed, never given back"
        );
        assert_eq!(
            repository
                .list(RunQuery::default())
                .await
                .unwrap()
                .items
                .len(),
            1,
            "the run is persisted although its caller disconnected"
        );
        assert_eq!(queue.depth().await.unwrap(), 1, "and it is enqueued");
    }

    #[tokio::test]
    async fn a_submission_dropped_while_it_is_enqueued_still_enqueues_and_confirms() {
        let entered = Arc::new(tokio::sync::Notify::new());
        let release = Arc::new(tokio::sync::Semaphore::new(0));
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(ParkingQueue {
            inner: InMemoryRunQueue::new(),
            entered: entered.clone(),
            release: release.clone(),
        });
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let service = parked_rig_service(repository.clone(), queue.clone(), &treasurer);

        let caller = {
            let service = Arc::clone(&service);
            tokio::spawn(async move { service.submit(user_submit()).await })
        };
        entered.notified().await;
        caller.abort();
        let _ = caller.await;
        release.add_permits(1);
        treasurer.wait_settled().await;

        assert_eq!(
            treasurer.counts(),
            (1, 1, 0),
            "the row exists, so the admission is confirmed"
        );
        assert_eq!(
            repository
                .list(RunQuery::default())
                .await
                .unwrap()
                .items
                .len(),
            1
        );
        assert_eq!(
            queue.depth().await.unwrap(),
            1,
            "the detached task finished the enqueue: no Queued row is stranded without its entry"
        );
    }

    #[tokio::test]
    async fn an_armed_settlement_dropped_in_a_runtime_gives_the_admission_back() {
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let guard = AdmissionSettlement::new(treasurer.clone(), RunId::new_v7(), Admission::none());

        drop(guard);
        treasurer.wait_settled().await;

        assert_eq!(
            treasurer.counts(),
            (0, 0, 1),
            "a guard dropped armed gives the admission back exactly once and never confirms"
        );
    }

    #[test]
    fn an_armed_settlement_dropped_without_a_runtime_does_not_panic() {
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let guard = AdmissionSettlement::new(treasurer.clone(), RunId::new_v7(), Admission::none());

        drop(guard);

        assert_eq!(
            treasurer.counts(),
            (0, 0, 0),
            "with no runtime nothing can be driven: neither confirm nor abandon happened"
        );
    }

    #[tokio::test]
    async fn a_settled_guard_dropping_does_nothing() {
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let guard = AdmissionSettlement::new(treasurer.clone(), RunId::new_v7(), Admission::none());

        guard.settle(true).await;
        tokio::task::yield_now().await;

        assert_eq!(
            treasurer.counts(),
            (0, 1, 0),
            "settle confirms once and disarms the guard, so its Drop gives nothing back"
        );
    }

    #[test]
    fn the_guard_error_lines_name_only_the_run_id() {
        let run_id = RunId::new_v7();
        for message in [giving_back_message(&run_id), no_runtime_message(&run_id)] {
            assert!(message.contains(&run_id.to_string()), "{message}");
            for forbidden in ["Admission", "notice", "tenant", "api_key", "ApiKey"] {
                assert!(
                    !message.contains(forbidden),
                    "the line must not carry allowance identity ({forbidden}): {message}"
                );
            }
        }
    }

    // --- 57-REVIEW IN-03 (plan 61-05, D-09): drop the submission at every await ----------

    /// Wraps a repository so the calls a submission or fork awaits before its spawn make a real
    /// `Pending` (`yield_now`) first and count themselves only when they complete, and so
    /// `insert` yields too. A future dropped while parked at a yield never counts the call.
    struct YieldingRepository {
        inner: Arc<dyn RunRepositoryPort>,
        owner_reads: Arc<std::sync::atomic::AtomicU32>,
    }

    #[async_trait]
    impl RunRepositoryPort for YieldingRepository {
        async fn insert(&self, run: &Run) -> Result<(), RunRepositoryError> {
            tokio::task::yield_now().await;
            self.inner.insert(run).await
        }

        async fn get(&self, run_id: &RunId) -> Result<Option<Run>, RunRepositoryError> {
            tokio::task::yield_now().await;
            self.inner.get(run_id).await
        }

        async fn update_status(
            &self,
            run_id: &RunId,
            from: paladin_core::platform::container::run::RunStatus,
            to: paladin_core::platform::container::run::RunStatus,
            at: chrono::DateTime<Utc>,
        ) -> Result<(), RunRepositoryError> {
            self.inner.update_status(run_id, from, to, at).await
        }

        async fn record_outcome(
            &self,
            run_id: &RunId,
            outcome: paladin_ports::output::run_repository_port::RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            self.inner.record_outcome(run_id, outcome).await
        }

        async fn transition_with_outcome(
            &self,
            run_id: &RunId,
            from: paladin_core::platform::container::run::RunStatus,
            to: paladin_core::platform::container::run::RunStatus,
            at: chrono::DateTime<Utc>,
            outcome: paladin_ports::output::run_repository_port::RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            self.inner
                .transition_with_outcome(run_id, from, to, at, outcome)
                .await
        }

        async fn list(
            &self,
            query: RunQuery,
        ) -> Result<paladin_ports::output::run_repository_port::RunPage, RunRepositoryError>
        {
            tokio::task::yield_now().await;
            self.inner.list(query).await
        }

        async fn active_run_for_thread(
            &self,
            thread_id: &ThreadId,
        ) -> Result<Option<Run>, RunRepositoryError> {
            tokio::task::yield_now().await;
            self.inner.active_run_for_thread(thread_id).await
        }

        async fn owner_run_for_thread(
            &self,
            thread_id: &ThreadId,
        ) -> Result<Option<Run>, RunRepositoryError> {
            tokio::task::yield_now().await;
            let owner = self.inner.owner_run_for_thread(thread_id).await;
            self.owner_reads
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            owner
        }

        async fn request_cancel(
            &self,
            run_id: &RunId,
        ) -> Result<paladin_core::platform::container::run::RunStatus, RunRepositoryError> {
            self.inner.request_cancel(run_id).await
        }

        async fn is_cancel_requested(
            &self,
            thread_id: &ThreadId,
        ) -> Result<bool, RunRepositoryError> {
            self.inner.is_cancel_requested(thread_id).await
        }

        async fn bump_attempt(&self, run_id: &RunId) -> Result<u32, RunRepositoryError> {
            self.inner.bump_attempt(run_id).await
        }

        async fn record_resume(
            &self,
            run_id: &RunId,
            responses: Vec<paladin_core::platform::container::parley::ParleyResponse>,
        ) -> Result<u32, RunRepositoryError> {
            self.inner.record_resume(run_id, responses).await
        }

        async fn clear_pending_responses(&self, run_id: &RunId) -> Result<(), RunRepositoryError> {
            self.inner.clear_pending_responses(run_id).await
        }
    }

    /// Wraps a queue so `enqueue` yields first and gains an `enqueued` permit once the entry is
    /// in (level-triggered: a test awaiting it never misses an enqueue that already happened).
    struct YieldingQueue {
        inner: Arc<dyn RunQueuePort>,
        enqueued: Arc<tokio::sync::Semaphore>,
    }

    #[async_trait]
    impl RunQueuePort for YieldingQueue {
        async fn enqueue(&self, run: QueuedRun) -> Result<(), QueueError> {
            tokio::task::yield_now().await;
            self.inner.enqueue(run).await?;
            self.enqueued.add_permits(1);
            Ok(())
        }

        async fn dequeue(
            &self,
            lease: std::time::Duration,
        ) -> Result<Option<paladin_ports::output::run_queue_port::LeasedRun>, QueueError> {
            self.inner.dequeue(lease).await
        }

        async fn extend_lease(
            &self,
            token: &paladin_ports::output::run_queue_port::LeaseToken,
            lease: std::time::Duration,
        ) -> Result<(), QueueError> {
            self.inner.extend_lease(token, lease).await
        }

        async fn ack(
            &self,
            token: &paladin_ports::output::run_queue_port::LeaseToken,
        ) -> Result<(), QueueError> {
            self.inner.ack(token).await
        }

        async fn nack(
            &self,
            token: &paladin_ports::output::run_queue_port::LeaseToken,
            requeue_delay: std::time::Duration,
        ) -> Result<(), QueueError> {
            self.inner.nack(token, requeue_delay).await
        }

        async fn depth(&self) -> Result<u64, QueueError> {
            self.inner.depth().await
        }
    }

    /// The fork's waypoint check, made to yield before it answers.
    struct YieldingWaypoints {
        inner: Arc<dyn WaypointPort>,
    }

    #[async_trait]
    impl WaypointPort for YieldingWaypoints {
        async fn save(
            &self,
            wp: &paladin_core::platform::container::waypoint::Waypoint,
        ) -> Result<(), paladin_ports::output::waypoint_port::WaypointError> {
            self.inner.save(wp).await
        }

        async fn latest(
            &self,
            thread: &ThreadId,
        ) -> Result<
            Option<paladin_core::platform::container::waypoint::Waypoint>,
            paladin_ports::output::waypoint_port::WaypointError,
        > {
            self.inner.latest(thread).await
        }

        async fn get(
            &self,
            thread: &ThreadId,
            id: &paladin_core::platform::container::waypoint::WaypointId,
        ) -> Result<
            Option<paladin_core::platform::container::waypoint::Waypoint>,
            paladin_ports::output::waypoint_port::WaypointError,
        > {
            tokio::task::yield_now().await;
            self.inner.get(thread, id).await
        }

        async fn history(
            &self,
            thread: &ThreadId,
            limit: Option<u32>,
            before: Option<paladin_core::platform::container::waypoint::WaypointId>,
        ) -> Result<
            Vec<paladin_ports::output::waypoint_port::WaypointSummary>,
            paladin_ports::output::waypoint_port::WaypointError,
        > {
            self.inner.history(thread, limit, before).await
        }

        async fn list_threads(
            &self,
            limit: Option<u32>,
            before: Option<chrono::DateTime<Utc>>,
        ) -> Result<
            Vec<paladin_ports::output::waypoint_port::ThreadSummary>,
            paladin_ports::output::waypoint_port::WaypointError,
        > {
            self.inner.list_threads(limit, before).await
        }

        async fn delete_thread(
            &self,
            thread: &ThreadId,
        ) -> Result<u64, paladin_ports::output::waypoint_port::WaypointError> {
            self.inner.delete_thread(thread).await
        }

        async fn delete_waypoint(
            &self,
            thread: &ThreadId,
            id: &paladin_core::platform::container::waypoint::WaypointId,
        ) -> Result<bool, paladin_ports::output::waypoint_port::WaypointError> {
            self.inner.delete_waypoint(thread, id).await
        }
    }

    /// A service wired over yield shims around `repository` / `queue` (the inner, observable
    /// stores), plus the handles a drop test reads.
    struct DropRig {
        service: RunSubmissionService,
        repository: Arc<dyn RunRepositoryPort>,
        queue: Arc<dyn RunQueuePort>,
        treasurer: Option<Arc<RecordingTreasurer>>,
        enqueued: Arc<tokio::sync::Semaphore>,
        owner_reads: Arc<std::sync::atomic::AtomicU32>,
        runs_before: usize,
        depth_before: u64,
    }

    impl DropRig {
        async fn new(
            repository: Arc<dyn RunRepositoryPort>,
            queue: Arc<dyn RunQueuePort>,
            resolver: Arc<dyn AssistantResolver>,
            waypoints: Option<Arc<dyn WaypointPort>>,
            treasurer: Option<Arc<RecordingTreasurer>>,
        ) -> Self {
            let enqueued = Arc::new(tokio::sync::Semaphore::new(0));
            let owner_reads = Arc::new(std::sync::atomic::AtomicU32::new(0));
            let mut service = RunSubmissionService::new(
                Arc::new(YieldingRepository {
                    inner: repository.clone(),
                    owner_reads: owner_reads.clone(),
                }),
                Arc::new(YieldingQueue {
                    inner: queue.clone(),
                    enqueued: enqueued.clone(),
                }),
                resolver,
            );
            if let Some(waypoints) = waypoints {
                service = service.with_waypoints(Arc::new(YieldingWaypoints { inner: waypoints }));
            }
            if let Some(treasurer) = &treasurer {
                service = service.with_treasurer(treasurer.clone());
            }
            let runs_before = repository
                .list(RunQuery::default())
                .await
                .unwrap()
                .items
                .len();
            let depth_before = queue.depth().await.unwrap();
            Self {
                service,
                repository,
                queue,
                treasurer,
                enqueued,
                owner_reads,
                runs_before,
                depth_before,
            }
        }

        /// A fresh rig over empty in-memory stores with the `wf1` code workflow.
        async fn for_submit(treasurer: Option<Arc<RecordingTreasurer>>) -> Self {
            Self::new(
                Arc::new(InMemoryRunRepository::new()),
                Arc::new(InMemoryRunQueue::new()),
                Arc::new(CodeWorkflowResolver::new().register("wf1", empty_graph())),
                None,
                treasurer,
            )
            .await
        }

        /// A rig over the stores, waypoints and resolver of a [`ForkFixture`] (a thread with one
        /// completed, unattributed run and a saved Waypoint).
        async fn for_fork(
            fixture: ForkFixture,
            treasurer: Option<Arc<RecordingTreasurer>>,
        ) -> Self {
            Self::new(
                fixture.repository,
                fixture.queue,
                fixture.resolver,
                Some(fixture.waypoints),
                treasurer,
            )
            .await
        }

        /// Whether the detached persistence task exists: there is no await between the point
        /// that decides it and the spawn, so a counter read from the dropped future's doubles
        /// says so exactly (the Treasurer's completed `admit`, else the completed owner read).
        fn task_exists(&self) -> bool {
            match &self.treasurer {
                Some(treasurer) => treasurer.counts().0 == 1,
                None => self.owner_reads.load(std::sync::atomic::Ordering::SeqCst) == 1,
            }
        }

        async fn run_count(&self) -> usize {
            self.repository
                .list(RunQuery::default())
                .await
                .unwrap()
                .items
                .len()
        }

        /// Wait for the detached task (when it exists) and assert the drop at poll `n` left the
        /// row, the queue entry and the admission in agreement.
        async fn assert_consistent_after_drop(&self, n: usize) {
            if self.task_exists() {
                match &self.treasurer {
                    Some(treasurer) => {
                        treasurer.wait_settled().await;
                        assert_eq!(
                            treasurer.counts(),
                            (1, 1, 0),
                            "drop after poll {n}: admission confirmed once, never given back"
                        );
                    }
                    None => {
                        self.enqueued
                            .acquire()
                            .await
                            .expect("the enqueued semaphore is never closed")
                            .forget();
                    }
                }
                assert_eq!(
                    self.run_count().await,
                    self.runs_before + 1,
                    "drop after poll {n}: the run row exists"
                );
                assert_eq!(
                    self.queue.depth().await.unwrap(),
                    self.depth_before + 1,
                    "drop after poll {n}: a row exists iff its queue entry exists"
                );
            } else {
                if let Some(treasurer) = &self.treasurer {
                    assert_eq!(
                        treasurer.counts(),
                        (0, 0, 0),
                        "drop after poll {n}: no admission was won, nothing to settle"
                    );
                }
                assert_eq!(
                    self.run_count().await,
                    self.runs_before,
                    "drop after poll {n}: no row"
                );
                assert_eq!(
                    self.queue.depth().await.unwrap(),
                    self.depth_before,
                    "drop after poll {n}: no queue entry"
                );
            }
        }
    }

    /// Poll `future` `polls` times (letting the runtime run the detached task once between
    /// polls), then drop it. Returns whether it completed within the budget.
    async fn poll_then_drop<F: std::future::Future>(future: F, polls: usize) -> bool {
        let mut task = tokio_test::task::spawn(future);
        for _ in 0..polls {
            if task.poll().is_ready() {
                return true;
            }
            tokio::task::yield_now().await;
        }
        false
    }

    /// Drive `attempt` over n = 0, 1, 2, ... fresh rigs, dropping its future after n polls,
    /// until the future completes; returns (poll points exercised, drops after admission/spawn).
    async fn drop_at_every_poll<B, Fut, A>(mut build: B, mut attempt: A) -> (usize, usize)
    where
        B: FnMut() -> Fut,
        Fut: std::future::Future<Output = DropRig>,
        A: for<'a> FnMut(
            &'a DropRig,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + 'a>>,
    {
        const BOUND: usize = 200;
        let mut drops_with_task = 0;
        for n in 0..BOUND {
            let rig = build().await;
            let completed = poll_then_drop(attempt(&rig), n).await;
            if rig.task_exists() && !completed {
                drops_with_task += 1;
            }
            rig.assert_consistent_after_drop(n).await;
            if completed {
                return (n + 1, drops_with_task);
            }
        }
        panic!("the submission future never completed within {BOUND} polls");
    }

    #[tokio::test]
    async fn dropping_a_submit_at_every_poll_never_gives_back_a_committed_runs_admission() {
        let (points, with_task) = drop_at_every_poll(
            || DropRig::for_submit(Some(RecordingTreasurer::yielding(Script::Admit))),
            |rig| {
                Box::pin(async move {
                    let request = submit_as(
                        Some("drop-thread"),
                        Some(principal_ref("acme", "svc-a", UserRole::User)),
                    );
                    let _ = rig.service.submit(request).await;
                })
            },
        )
        .await;
        assert!(
            with_task >= 1,
            "the loop must drop at least once after admission (not vacuous): {points} points"
        );
    }

    #[tokio::test]
    async fn dropping_a_submit_without_a_treasurer_never_strands_a_queued_row() {
        // No Treasurer: the persistence task exists exactly when the thread-visibility read
        // (the last await before the spawn) completed. Whenever it exists the row must reach
        // the queue; whenever it does not, nothing was written.
        let (points, with_task) = drop_at_every_poll(
            || DropRig::for_submit(None),
            |rig| {
                Box::pin(async move {
                    let request = submit_as(
                        Some("drop-thread"),
                        Some(principal_ref("acme", "svc-a", UserRole::User)),
                    );
                    let _ = rig.service.submit(request).await;
                })
            },
        )
        .await;
        assert!(
            with_task >= 1,
            "the loop must drop at least once after the spawn (not vacuous): {points} points"
        );
    }

    #[tokio::test]
    async fn submit_refused_by_the_treasurer_touches_nothing() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, queue) = service_with(resolver);
        let treasurer = RecordingTreasurer::new(Script::Refuse);
        let service = service.with_treasurer(treasurer.clone());

        let err = service
            .submit(submit_as(
                None,
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap_err();

        assert!(
            matches!(err, RunSubmissionError::AllowanceExhausted(_)),
            "got {err:?}"
        );
        assert_eq!(queue.depth().await.unwrap(), 0);
        assert!(
            repository
                .list(RunQuery::default())
                .await
                .unwrap()
                .items
                .is_empty()
        );
        assert_eq!(
            treasurer.counts(),
            (1, 0, 0),
            "a refusal is never confirmed"
        );
    }

    #[tokio::test]
    async fn submit_without_a_principal_never_calls_the_treasurer() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);
        let treasurer = RecordingTreasurer::new(Script::Refuse);
        let service = service.with_treasurer(treasurer.clone());

        let accepted = service.submit(submit_as(None, None)).await.unwrap();

        assert!(repository.get(&accepted.run_id).await.unwrap().is_some());
        assert_eq!(treasurer.counts(), (0, 0, 0));
    }

    #[tokio::test]
    async fn submit_admitted_calls_confirm_after_enqueue() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, queue) = service_with(resolver);
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let service = service.with_treasurer(treasurer.clone());

        let accepted = service
            .submit(submit_as(
                None,
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap();

        assert!(repository.get(&accepted.run_id).await.unwrap().is_some());
        assert_eq!(queue.depth().await.unwrap(), 1);
        assert_eq!(treasurer.counts(), (1, 1, 0));
    }

    #[tokio::test]
    async fn submit_admission_backend_error_fails_closed_as_backend() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, queue) = service_with(resolver);
        let treasurer = RecordingTreasurer::new(Script::Backend);
        let service = service.with_treasurer(treasurer.clone());

        let err = service
            .submit(submit_as(
                None,
                Some(principal_ref("acme", "svc-a", UserRole::User)),
            ))
            .await
            .unwrap_err();

        match err {
            RunSubmissionError::Backend { message } => assert_eq!(message, "ledger down"),
            other => panic!("expected a Backend error, got {other:?}"),
        }
        assert_eq!(queue.depth().await.unwrap(), 0);
        assert!(
            repository
                .list(RunQuery::default())
                .await
                .unwrap()
                .items
                .is_empty()
        );
    }

    #[tokio::test]
    async fn submit_insert_failure_after_admission_calls_abandon() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, _repository, _queue) = service_with(resolver);
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let service = service.with_treasurer(treasurer.clone());
        let principal = || Some(principal_ref("acme", "svc-a", UserRole::User));

        service
            .submit(submit_as(Some("busy-thread"), principal()))
            .await
            .unwrap();
        let err = service
            .submit(submit_as(Some("busy-thread"), principal()))
            .await
            .unwrap_err();

        assert!(
            matches!(err, RunSubmissionError::ThreadBusy { .. }),
            "{err:?}"
        );
        // First submit: admit + confirm. Second: admit, then the busy insert, then abandon.
        assert_eq!(treasurer.counts(), (2, 1, 1));
    }

    // --- Phase 41 (41-04): fork admission and the Admin binding -------------

    use paladin_core::platform::container::battlefield::Battlefield;
    use paladin_core::platform::container::run::RunStatus;
    use paladin_core::platform::container::waypoint::{
        FrontierSnapshot, GraphFingerprint, Waypoint, WaypointId, WaypointStatus,
    };
    use paladin_ports::output::waypoint_port::WaypointPort;
    use paladin_storage::waypoint::in_memory::InMemoryWaypointStore;
    use std::collections::BTreeMap;

    /// A thread with one completed run and one saved Waypoint -- everything `fork` needs to
    /// reach its admission slot. `service` builds a fresh [`RunSubmissionService`] over the same
    /// repository / queue / waypoints with an optional Treasurer double.
    struct ForkFixture {
        repository: Arc<dyn RunRepositoryPort>,
        queue: Arc<dyn RunQueuePort>,
        resolver: Arc<dyn AssistantResolver>,
        waypoints: Arc<dyn WaypointPort>,
        thread: ThreadId,
        from_waypoint: WaypointId,
    }

    impl ForkFixture {
        async fn new() -> Self {
            Self::with_graph(empty_graph()).await
        }

        /// The same fixture over a thread whose assistant `wf1` runs `graph`.
        async fn with_graph(graph: Arc<WarGraph>) -> Self {
            let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
            let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
            let resolver: Arc<dyn AssistantResolver> =
                Arc::new(CodeWorkflowResolver::new().register("wf1", graph));
            let waypoints: Arc<dyn WaypointPort> = Arc::new(InMemoryWaypointStore::new());
            let fixture = Self {
                repository,
                queue,
                resolver,
                waypoints,
                thread: ThreadId::new("fork-thread").unwrap(),
                from_waypoint: WaypointId::generate(),
            };

            // An unattributed original run, driven to `Completed` so the thread is not busy.
            let accepted = fixture
                .service(None)
                .submit(submit_as(Some("fork-thread"), None))
                .await
                .unwrap();
            for (from, to) in [
                (RunStatus::Queued, RunStatus::Running),
                (RunStatus::Running, RunStatus::Completed),
            ] {
                fixture
                    .repository
                    .update_status(&accepted.run_id, from, to, Utc::now())
                    .await
                    .unwrap();
            }

            let mut waypoint = Waypoint::new_root(
                fixture.thread.clone(),
                1,
                GraphFingerprint::from_canonical_bytes(b"submission-fork-test-graph"),
                Battlefield::new(BattlefieldSchema::new(Vec::new())),
                Vec::new(),
                Vec::new(),
                WaypointStatus::Completed,
                BTreeMap::new(),
                FrontierSnapshot::default(),
            );
            waypoint.waypoint_id = fixture.from_waypoint;
            fixture.waypoints.save(&waypoint).await.unwrap();
            fixture
        }

        fn service(&self, treasurer: Option<Arc<RecordingTreasurer>>) -> RunSubmissionService {
            let service = RunSubmissionService::new(
                self.repository.clone(),
                self.queue.clone(),
                self.resolver.clone(),
            )
            .with_waypoints(self.waypoints.clone());
            match treasurer {
                Some(treasurer) => service.with_treasurer(treasurer),
                None => service,
            }
        }

        /// A fork of the fixture's thread by `requested_by`.
        fn fork_by(&self, requested_by: Option<PrincipalRef>) -> ForkRun {
            ForkRun {
                thread_id: self.thread.clone(),
                from_waypoint_id: self.from_waypoint,
                edit: None,
                webhook: None,
                requested_by,
            }
        }

        async fn run_count(&self) -> usize {
            self.repository
                .list(RunQuery::default())
                .await
                .unwrap()
                .items
                .len()
        }
    }

    /// An `Admin` of `acme` -- the original run is unattributed, so only an `Admin`
    /// (`RunReadScope::All`) may fork it (the Phase 40 tenant guard).
    fn acme_admin() -> PrincipalRef {
        principal_ref("acme", "ops", UserRole::Admin)
    }

    #[tokio::test]
    async fn dropping_a_fork_at_every_poll_never_gives_back_a_committed_runs_admission() {
        // `build` records the fixture's fork point so the attempt can address it.
        let fork_point = Arc::new(Mutex::new(None::<(ThreadId, WaypointId)>));
        let (points, with_task) = drop_at_every_poll(
            || {
                let fork_point = fork_point.clone();
                async move {
                    let fixture = ForkFixture::new().await;
                    *fork_point.lock().unwrap() =
                        Some((fixture.thread.clone(), fixture.from_waypoint));
                    DropRig::for_fork(fixture, Some(RecordingTreasurer::yielding(Script::Admit)))
                        .await
                }
            },
            |rig| {
                let fork_point = fork_point.clone();
                Box::pin(async move {
                    let (thread_id, from_waypoint_id) = fork_point
                        .lock()
                        .unwrap()
                        .clone()
                        .expect("build records the fork point before the attempt runs");
                    let request = ForkRun {
                        thread_id,
                        from_waypoint_id,
                        edit: None,
                        webhook: None,
                        requested_by: Some(acme_admin()),
                    };
                    let _ = rig.service.fork(request).await;
                })
            },
        )
        .await;
        assert!(
            with_task >= 1,
            "the loop must drop at least once after admission (not vacuous): {points} points"
        );
    }

    #[tokio::test]
    async fn fork_by_an_exhausted_principal_is_refused_and_touches_nothing() {
        let fixture = ForkFixture::new().await;
        let depth_before = fixture.queue.depth().await.unwrap();
        let runs_before = fixture.run_count().await;
        let treasurer = RecordingTreasurer::new(Script::Refuse);
        let service = fixture.service(Some(treasurer.clone()));

        let err = service
            .fork(fixture.fork_by(Some(acme_admin())))
            .await
            .unwrap_err();

        assert!(
            matches!(err, RunSubmissionError::AllowanceExhausted(_)),
            "got {err:?}"
        );
        assert_eq!(fixture.queue.depth().await.unwrap(), depth_before);
        assert_eq!(fixture.run_count().await, runs_before, "no run is inserted");
        assert_eq!(
            treasurer.counts(),
            (1, 0, 0),
            "a refusal is never confirmed"
        );
    }

    #[tokio::test]
    async fn fork_admitted_confirms_after_enqueue() {
        let fixture = ForkFixture::new().await;
        let depth_before = fixture.queue.depth().await.unwrap();
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let service = fixture.service(Some(treasurer.clone()));

        let accepted = service
            .fork(fixture.fork_by(Some(acme_admin())))
            .await
            .unwrap();

        let stored = fixture.repository.get(&accepted.run_id).await.unwrap();
        assert!(stored.is_some(), "the fork's run row is persisted");
        assert_eq!(fixture.queue.depth().await.unwrap(), depth_before + 1);
        assert_eq!(treasurer.counts(), (1, 1, 0));
        assert_eq!(
            treasurer.last_run_id(),
            Some(accepted.run_id),
            "admit is called with the new run's id"
        );
    }

    /// Phase 67 D-12: a fork of a workflow thread is admitted through the same node-model check
    /// as a submit -- an unpriced node model under a ceiling is refused before any row, and a
    /// fully priced graph is admitted. The principal is `acme`/`ops` with a lifetime ceiling.
    #[tokio::test]
    async fn a_fork_of_a_workflow_with_an_unpriced_node_model_is_refused() {
        use crate::application::services::treasurer::{AllowancePolicy, ScopeAllowance, Treasurer};
        use paladin_core::platform::container::cost::{CurrencyCode, PriceRow, PriceTable};
        use paladin_ports::output::treasury_ledger_port::TreasuryLedgerPort;
        use paladin_storage::treasury::in_memory::InMemoryTreasuryLedger;

        fn treasurer() -> Arc<Treasurer> {
            let usd = CurrencyCode::new("USD").unwrap();
            let ledger: Arc<dyn TreasuryLedgerPort> = Arc::new(InMemoryTreasuryLedger::new());
            let policy = AllowancePolicy::new(usd.clone(), 80).with_api_key(
                "ops",
                ScopeAllowance::new(86_400, i64::MAX).with_lifetime(1_500_000),
            );
            let prices = Arc::new(PriceTable::new(usd).with_row(
                "gpt-4o-mini",
                PriceRow::new(1_000_000_000, 1_000_000_000).unwrap(),
            ));
            Arc::new(Treasurer::new(policy, ledger).with_pricing(prices))
        }

        // One unpriced node model: refused, nothing written.
        let fixture =
            ForkFixture::with_graph(graph_on_models(&["gpt-4o-mini", "gpt-3.5-turbo"])).await;
        let depth_before = fixture.queue.depth().await.unwrap();
        let runs_before = fixture.run_count().await;
        let service = fixture.service(None).with_treasurer(treasurer());
        let err = service
            .fork(fixture.fork_by(Some(acme_admin())))
            .await
            .unwrap_err();
        assert!(
            matches!(&err, RunSubmissionError::ModelUnpriced { model } if model == "gpt-3.5-turbo"),
            "{err:?}"
        );
        assert_eq!(fixture.queue.depth().await.unwrap(), depth_before);
        assert_eq!(fixture.run_count().await, runs_before, "no run is inserted");

        // Control: every node model priced -> the same fork is admitted and persisted.
        let fixture = ForkFixture::with_graph(graph_on_models(&["gpt-4o-mini"])).await;
        let runs_before = fixture.run_count().await;
        let service = fixture.service(None).with_treasurer(treasurer());
        service
            .fork(fixture.fork_by(Some(acme_admin())))
            .await
            .expect("a fully priced workflow fork is admitted");
        assert_eq!(fixture.run_count().await, runs_before + 1);
    }

    #[tokio::test]
    async fn fork_failing_after_admission_calls_abandon_once() {
        let fixture = ForkFixture::new().await;
        let treasurer = RecordingTreasurer::new(Script::Admit);
        let service = fixture.service(Some(treasurer.clone()));
        let depth_before = fixture.queue.depth().await.unwrap();

        // The first fork is accepted and leaves a Queued run on the thread. A second run
        // handed straight to the admit-then-persist lifecycle (as if it had passed `fork`'s own
        // busy check a moment earlier -- the insert race) is refused by the repository's
        // one-active-run-per-thread invariant AFTER admission.
        service
            .fork(fixture.fork_by(Some(acme_admin())))
            .await
            .unwrap();
        let first_fork = fixture
            .repository
            .list(RunQuery::default())
            .await
            .unwrap()
            .items
            .into_iter()
            .next()
            .expect("a run exists");
        let mut racing = Run::new(
            RunId::new_v7(),
            fixture.thread.clone(),
            first_fork.assistant,
            serde_json::json!({}),
        )
        .with_submitted_by(acme_admin().attribution());
        let err = service
            .admit_and_persist(&mut racing, false, AdmissionModels::None)
            .await
            .unwrap_err();

        assert!(
            matches!(err, RunSubmissionError::ThreadBusy { .. }),
            "{err:?}"
        );
        // fork #1: admit + confirm; the failed persist: admit + abandon.
        assert_eq!(treasurer.counts(), (2, 1, 1));
        assert_eq!(fixture.queue.depth().await.unwrap(), depth_before + 1);
        assert!(
            fixture
                .repository
                .get(&racing.run_id)
                .await
                .unwrap()
                .is_none(),
            "the failed insert persists no run"
        );
    }

    #[tokio::test]
    async fn fork_without_a_principal_never_calls_the_treasurer() {
        let fixture = ForkFixture::new().await;
        let treasurer = RecordingTreasurer::new(Script::Refuse);
        let service = fixture.service(Some(treasurer.clone()));

        let accepted = service.fork(fixture.fork_by(None)).await.unwrap();

        assert!(
            fixture
                .repository
                .get(&accepted.run_id)
                .await
                .unwrap()
                .is_some()
        );
        assert_eq!(treasurer.counts(), (0, 0, 0));
    }

    /// D-09: the Treasurer receives a `RunAttribution` only, so an `Admin` principal with a
    /// configured allowance is refused exactly like a `User` -- through a REAL `Treasurer` over
    /// an in-memory ledger, not a scripted double. The ceiling is a lifetime cap (alongside the
    /// window) so a window boundary crossed mid-test cannot make the balance read zero.
    #[tokio::test]
    async fn admin_principal_is_bound_by_its_allowance() {
        use crate::application::services::treasurer::Treasurer;
        use crate::config::treasurer::TreasurerConfig;
        use paladin_core::platform::container::treasury_ledger::{LedgerScope, SettlementKey};
        use paladin_ports::output::treasury_ledger_port::TreasuryLedgerPort;
        use paladin_storage::treasury::contract_tests::{settle_request, usd};
        use paladin_storage::treasury::in_memory::InMemoryTreasuryLedger;

        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, queue) = service_with(resolver);
        let ledger: Arc<dyn TreasuryLedgerPort> = Arc::new(InMemoryTreasuryLedger::new());
        let config: TreasurerConfig = serde_json::from_value(serde_json::json!({
            "currency": "USD",
            "allowance": { "api_keys": { "ops": {
                "period": "1d", "amount": "2.50", "lifetime": "2.50"
            } } }
        }))
        .unwrap();
        let treasurer = Treasurer::new(config.allowance_policy().unwrap(), Arc::clone(&ledger));
        let service = service.with_treasurer(Arc::new(treasurer));

        // `ops` of `acme` has already spent its whole allowance.
        ledger
            .settle(settle_request(
                LedgerScope::new("acme", "ops"),
                SettlementKey::new(RunId::new_v7(), 0, 0),
                2_500_000_000,
                usd(),
                "gpt-4o-mini",
            ))
            .await
            .unwrap();

        let err = service
            .submit(submit_as(
                None,
                Some(principal_ref("acme", "ops", UserRole::Admin)),
            ))
            .await
            .unwrap_err();

        assert!(
            matches!(err, RunSubmissionError::AllowanceExhausted(_)),
            "an Admin is bound by its allowance, got {err:?}"
        );
        assert_eq!(queue.depth().await.unwrap(), 0);
        assert!(
            repository
                .list(RunQuery::default())
                .await
                .unwrap()
                .items
                .is_empty()
        );
    }

    // --- Phase 41 (41-06): once-per-window notices through the real lifecycle -----------------

    use paladin_core::platform::container::allowance::{NoticeOutcome, NoticeRecord};
    use paladin_ports::output::treasury_ledger_port::TreasuryLedgerError;
    use paladin_ports::output::treasury_notice_port::TreasuryNoticePort;

    /// A [`TreasuryNoticePort`] over a real in-memory store (so deduplication is the adapter's)
    /// that also records the run id of every claim attempt and every discarded id list.
    struct SpyNotices {
        inner: paladin_storage::treasury::in_memory::InMemoryTreasuryLedger,
        attempts: Mutex<Vec<Option<RunId>>>,
        discards: Mutex<Vec<Vec<String>>>,
    }

    #[async_trait]
    impl TreasuryNoticePort for SpyNotices {
        async fn record(
            &self,
            notice: &NoticeRecord,
        ) -> Result<NoticeOutcome, TreasuryLedgerError> {
            self.attempts.lock().unwrap().push(notice.run_id.clone());
            self.inner.record(notice).await
        }

        async fn notices_for_run(
            &self,
            run_id: &RunId,
        ) -> Result<Vec<NoticeRecord>, TreasuryLedgerError> {
            self.inner.notices_for_run(run_id).await
        }

        async fn discard(&self, notice_ids: &[String]) -> Result<(), TreasuryLedgerError> {
            self.discards.lock().unwrap().push(notice_ids.to_vec());
            self.inner.discard(notice_ids).await
        }
    }

    /// A submission service over a REAL [`Treasurer`] whose ledger and notice store are one
    /// in-memory store, with `ops` of `acme` holding a 2.50 lifetime cap and 2.00 already spent
    /// (80%, a crossing on the lifetime ceiling that no window rollover can change).
    async fn notice_fixture() -> (
        RunSubmissionService,
        Arc<dyn RunRepositoryPort>,
        Arc<SpyNotices>,
    ) {
        use crate::application::services::treasurer::Treasurer;
        use crate::config::treasurer::TreasurerConfig;
        use paladin_core::platform::container::treasury_ledger::{LedgerScope, SettlementKey};
        use paladin_ports::output::treasury_ledger_port::TreasuryLedgerPort;
        use paladin_storage::treasury::contract_tests::{settle_request, usd};

        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let (service, repository, _queue) = service_with(resolver);
        let spy = Arc::new(SpyNotices {
            inner: paladin_storage::treasury::in_memory::InMemoryTreasuryLedger::new(),
            attempts: Mutex::new(Vec::new()),
            discards: Mutex::new(Vec::new()),
        });
        let config: TreasurerConfig = serde_json::from_value(serde_json::json!({
            "currency": "USD",
            "allowance": { "api_keys": { "ops": {
                "period": "1d", "amount": "100.00", "lifetime": "2.50"
            } } }
        }))
        .unwrap();
        let ledger: Arc<dyn TreasuryLedgerPort> = Arc::new(spy.inner.clone());
        ledger
            .settle(settle_request(
                LedgerScope::new("acme", "ops"),
                SettlementKey::new(RunId::new_v7(), 0, 0),
                2_000_000_000,
                usd(),
                "gpt-4o-mini",
            ))
            .await
            .unwrap();
        let treasurer =
            Treasurer::new(config.allowance_policy().unwrap(), ledger).with_notices(spy.clone());
        (service.with_treasurer(Arc::new(treasurer)), repository, spy)
    }

    #[tokio::test]
    async fn admitted_submission_records_its_notice_against_the_persisted_run() {
        let (service, repository, notices) = notice_fixture().await;

        let accepted = service
            .submit(submit_as(
                None,
                Some(principal_ref("acme", "ops", UserRole::User)),
            ))
            .await
            .unwrap();

        // The run the notice names is the run that was persisted.
        assert!(repository.get(&accepted.run_id).await.unwrap().is_some());
        let rows = notices.notices_for_run(&accepted.run_id).await.unwrap();
        assert_eq!(
            rows.len(),
            1,
            "the crossing's notice names the admitted run"
        );
        assert_eq!(rows[0].run_id.as_ref(), Some(&accepted.run_id));
        assert_eq!(rows[0].tenant_id, "acme");
        assert!(
            notices.discards.lock().unwrap().is_empty(),
            "a successful submission discards nothing"
        );
    }

    #[tokio::test]
    async fn threadbusy_after_a_won_notice_abandons_it_so_the_next_admission_rewins() {
        let (service, _repository, notices) = notice_fixture().await;
        let ops = || Some(principal_ref("acme", "ops", UserRole::User));

        // Another key of the same tenant, with no allowance entry (never reads the ledger),
        // occupies the thread -- so the tenant guard admits `ops` to the thread and the refusal
        // is the insert-time one-active-run invariant.
        service
            .submit(submit_on_thread(
                "busy-thread",
                Some(principal_ref("acme", "other", UserRole::User)),
            ))
            .await
            .unwrap();

        // The principal's admission wins the window's notice, then the insert is refused.
        let err = service
            .submit(submit_on_thread("busy-thread", ops()))
            .await
            .unwrap_err();
        assert!(
            matches!(err, RunSubmissionError::ThreadBusy { .. }),
            "{err:?}"
        );

        let attempts = notices.attempts.lock().unwrap().clone();
        assert_eq!(attempts.len(), 1, "one claim was made");
        let phantom_run = attempts[0]
            .clone()
            .expect("the claim names the admitting run");
        assert_eq!(
            notices.discards.lock().unwrap().len(),
            1,
            "the abandoned admission discards what it won"
        );
        assert!(
            notices
                .notices_for_run(&phantom_run)
                .await
                .unwrap()
                .is_empty(),
            "a run that never persisted holds no notice"
        );

        // The next admission in the same window wins the notice again, with its own run id.
        let accepted = service
            .submit(submit_on_thread("free-thread", ops()))
            .await
            .unwrap();
        let rows = notices.notices_for_run(&accepted.run_id).await.unwrap();
        assert_eq!(rows.len(), 1, "the next admission re-wins the notice");
        assert_ne!(accepted.run_id, phantom_run);
    }
}

/// Phase 42 (42-09, D-09, D-10): `POST /runs` admits an agent-kind assistant WITH its model, so
/// an unpriced model under a ceiling and a zero derived budget are both refused before any run
/// row is written. Phase 67 (D-09, D-13): a workflow assistant is admitted with every model its
/// graph names, so an unpriced node model under a ceiling is refused the same way, and a
/// principal with no ceiling is never refused.
#[cfg(test)]
mod agent_model_admission_tests {
    use super::tests::graph_on_models;
    use super::*;
    use crate::application::services::run::resolver::{
        CodeWorkflowResolver, ResolvedAssistant, Runnable,
    };
    use crate::application::services::treasurer::{AllowancePolicy, ScopeAllowance, Treasurer};
    use paladin_core::base::entity::Entity;
    use paladin_core::platform::container::allowance::Admission;
    use paladin_core::platform::container::cost::{Cost, CurrencyCode, PriceRow, PriceTable};
    use paladin_core::platform::container::paladin::PaladinData;
    use paladin_core::platform::container::principal::{RunAttribution, TenantId};
    use paladin_core::platform::container::run::AssistantRef;
    use paladin_core::platform::container::treasury_ledger::{
        LedgerScope, SettleRequest, SettlementKey,
    };
    use paladin_ports::input::run_submission_port::SubmitRun;
    use paladin_ports::output::treasury_ledger_port::TreasuryLedgerPort;
    use paladin_storage::run::in_memory::InMemoryRunRepository;
    use paladin_storage::run_queue::in_memory::InMemoryRunQueue;
    use paladin_storage::treasury::in_memory::InMemoryTreasuryLedger;
    use std::sync::Mutex;

    /// 10 USD per 1M tokens: one token is 10_000 nanos.
    const PRICE_PER_MILLION: i64 = 10_000_000_000;
    const CEILING_NANOS: i64 = 1_500_000;

    fn usd() -> CurrencyCode {
        CurrencyCode::new("USD").unwrap()
    }

    /// Resolves every id to an agent-kind assistant on `model`.
    struct AgentResolver {
        model: &'static str,
    }

    #[async_trait]
    impl AssistantResolver for AgentResolver {
        async fn resolve(
            &self,
            assistant_id: &str,
            version: Option<u32>,
        ) -> Result<ResolvedAssistant, ResolveError> {
            Ok(ResolvedAssistant {
                reference: AssistantRef {
                    assistant_id: assistant_id.to_string(),
                    version: version.unwrap_or(1),
                },
                runnable: Runnable::Agent(Arc::new(Entity::new(
                    PaladinData {
                        system_prompt: "system".to_string(),
                        model: self.model.to_string(),
                        ..Default::default()
                    },
                    Some(assistant_id.to_string()),
                ))),
                allowed_roles: vec![],
                source: AssistantSource::Code,
            })
        }
    }

    /// Records which admission entry point was used and with which model.
    #[derive(Default)]
    struct RecordingAdmission {
        plain_admits: Mutex<u32>,
        model_admits: Mutex<Vec<String>>,
        workflow_admits: Mutex<Vec<Vec<String>>>,
    }

    #[async_trait]
    impl AllowanceAdmissionPort for RecordingAdmission {
        async fn admit(
            &self,
            _subject: &RunAttribution,
            _run_id: Option<&RunId>,
        ) -> Result<Admission, AdmissionError> {
            *self.plain_admits.lock().unwrap() += 1;
            Ok(Admission::none())
        }

        async fn admit_for_model(
            &self,
            _subject: &RunAttribution,
            _run_id: Option<&RunId>,
            model: &str,
        ) -> Result<Admission, AdmissionError> {
            self.model_admits.lock().unwrap().push(model.to_string());
            Ok(Admission::none())
        }

        async fn admit_for_models(
            &self,
            _subject: &RunAttribution,
            _run_id: Option<&RunId>,
            models: &[&str],
        ) -> Result<Admission, AdmissionError> {
            self.workflow_admits
                .lock()
                .unwrap()
                .push(models.iter().map(|m| (*m).to_string()).collect());
            Ok(Admission::none())
        }

        async fn confirm(&self, _admission: &Admission) {}

        async fn abandon(&self, _admission: &Admission) {}
    }

    fn principal() -> PrincipalRef {
        PrincipalRef::new("svc-a", TenantId::new("acme").unwrap(), UserRole::User)
    }

    fn request() -> SubmitRun {
        SubmitRun {
            assistant_id: "agent-1".to_string(),
            version: None,
            thread_id: None,
            input: serde_json::json!({ "input": "hi" }),
            webhook: None,
            requested_by: Some(principal()),
            attributed_to: None,
        }
    }

    struct Fixture {
        service: RunSubmissionService,
        repository: Arc<dyn RunRepositoryPort>,
        queue: Arc<dyn RunQueuePort>,
        ledger: Arc<InMemoryTreasuryLedger>,
    }

    /// A real `Treasurer` with a lifetime ceiling for `svc-a`, priced only for `gpt-4o-mini`, over
    /// an agent-kind assistant on `model`.
    fn fixture(model: &'static str) -> Fixture {
        fixture_over(Arc::new(AgentResolver { model }), true)
    }

    /// The same Treasurer over a workflow assistant `agent-1` whose graph has one Paladin node
    /// per entry of `models`. With `capped` false the principal has no allowance entry at all.
    fn workflow_fixture(models: &[&str], capped: bool) -> Fixture {
        let resolver = CodeWorkflowResolver::new().register("agent-1", graph_on_models(models));
        fixture_over(Arc::new(resolver), capped)
    }

    fn fixture_over(resolver: Arc<dyn AssistantResolver>, capped: bool) -> Fixture {
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let ledger = Arc::new(InMemoryTreasuryLedger::new());
        let ledger_port: Arc<dyn TreasuryLedgerPort> = ledger.clone();
        let mut policy = AllowancePolicy::new(usd(), 80);
        if capped {
            policy = policy.with_api_key(
                "svc-a",
                ScopeAllowance::new(86_400, i64::MAX).with_lifetime(CEILING_NANOS),
            );
        }
        let prices = Arc::new(PriceTable::new(usd()).with_row(
            "gpt-4o-mini",
            PriceRow::new(PRICE_PER_MILLION, PRICE_PER_MILLION).unwrap(),
        ));
        let treasurer = Arc::new(Treasurer::new(policy, ledger_port).with_pricing(prices));
        let service = RunSubmissionService::new(repository.clone(), queue.clone(), resolver)
            .with_treasurer(treasurer);
        Fixture {
            service,
            repository,
            queue,
            ledger,
        }
    }

    async fn assert_nothing_written(f: &Fixture) {
        let runs = f.repository.list(RunQuery::default()).await.unwrap();
        assert!(runs.items.is_empty(), "no run row: {:?}", runs.items);
        assert_eq!(f.queue.depth().await.unwrap(), 0, "no queue entry");
    }

    /// D-10: an unpriced agent model under a ceiling is refused `ModelUnpriced` naming the
    /// model, before any row or queue entry is written.
    #[tokio::test]
    async fn submit_agent_kind_with_an_unpriced_model_is_refused_before_any_row() {
        let f = fixture("mystery-model");

        let err = f.service.submit(request()).await.unwrap_err();

        assert!(
            matches!(&err, RunSubmissionError::ModelUnpriced { model } if model == "mystery-model"),
            "{err:?}"
        );
        assert_nothing_written(&f).await;
    }

    /// D-09: a derived budget of zero tokens (headroom below one token's price) is refused
    /// `AllowanceExhausted` with the binding ceiling's figures, before any row is written; and
    /// a priced model with real headroom is admitted and persisted (the control).
    #[tokio::test]
    async fn submit_agent_kind_with_a_zero_derived_budget_is_refused_allowance_exhausted() {
        let f = fixture("gpt-4o-mini");
        // 5_000 nanos of headroom is half a token at 10_000 nanos per token.
        f.ledger
            .settle(SettleRequest::unreserved(
                LedgerScope::new("acme", "svc-a"),
                SettlementKey::new(RunId::new_v7(), 1, 1),
                Cost::new(CEILING_NANOS - 5_000, usd()),
                std::collections::BTreeMap::from([(
                    "gpt-4o-mini".to_string(),
                    CEILING_NANOS - 5_000,
                )]),
            ))
            .await
            .unwrap();

        let err = f.service.submit(request()).await.unwrap_err();

        let RunSubmissionError::AllowanceExhausted(refusal) = &err else {
            panic!("expected AllowanceExhausted, got {err:?}");
        };
        assert_eq!(refusal.ceiling.nanos(), CEILING_NANOS);
        assert_nothing_written(&f).await;

        // Control: with real headroom the same priced model is admitted and persisted.
        let f = fixture("gpt-4o-mini");
        f.service.submit(request()).await.expect("admitted");
        let runs = f.repository.list(RunQuery::default()).await.unwrap();
        assert_eq!(runs.items.len(), 1);
        assert_eq!(f.queue.depth().await.unwrap(), 1);
    }

    /// An agent-kind assistant is admitted with its OWN model (the resolved assistant's, never
    /// the request's); a workflow assistant is admitted with the models its graph names.
    #[tokio::test]
    async fn submit_workflow_assistant_admits_its_node_models_and_agent_kind_its_model() {
        // Agent-kind: `admit_for_model` with the resolved assistant's model.
        let admission = Arc::new(RecordingAdmission::default());
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let service = RunSubmissionService::new(
            repository,
            queue,
            Arc::new(AgentResolver {
                model: "gpt-4o-mini",
            }),
        )
        .with_treasurer(admission.clone());
        service.submit(request()).await.unwrap();
        assert_eq!(
            *admission.model_admits.lock().unwrap(),
            vec!["gpt-4o-mini".to_string()]
        );
        assert_eq!(*admission.plain_admits.lock().unwrap(), 0);
        assert!(admission.workflow_admits.lock().unwrap().is_empty());

        // Workflow: `admit_for_models` with the graph's models, sorted and de-duplicated (Phase
        // 67 D-09); neither the plain `admit` nor the single-model entry point is called.
        let admission = Arc::new(RecordingAdmission::default());
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let resolver = CodeWorkflowResolver::new().register(
            "agent-1",
            graph_on_models(&["gpt-4o-mini", "claude-sonnet", "gpt-4o-mini"]),
        );
        let service = RunSubmissionService::new(repository, queue, Arc::new(resolver))
            .with_treasurer(admission.clone());
        service.submit(request()).await.unwrap();
        assert_eq!(
            *admission.workflow_admits.lock().unwrap(),
            vec![vec!["claude-sonnet".to_string(), "gpt-4o-mini".to_string()]]
        );
        assert!(admission.model_admits.lock().unwrap().is_empty());
        assert_eq!(*admission.plain_admits.lock().unwrap(), 0);
    }

    /// MODEL-04 / D-09: a workflow whose graph names a model with no price row, under a
    /// ceiling, is refused `ModelUnpriced` naming it, and nothing is persisted.
    #[tokio::test]
    async fn a_workflow_with_an_unpriced_node_model_under_a_ceiling_is_refused() {
        let f = workflow_fixture(&["gpt-4o-mini", "gpt-3.5-turbo"], true);

        let err = f.service.submit(request()).await.unwrap_err();

        assert!(
            matches!(&err, RunSubmissionError::ModelUnpriced { model } if model == "gpt-3.5-turbo"),
            "{err:?}"
        );
        assert_nothing_written(&f).await;
    }

    /// MODEL-04 boundary: every node model priced is admitted and persisted, with a ceiling in
    /// force and no derived budget; the refusal names the FIRST unpriced model in sorted order.
    #[tokio::test]
    async fn a_fully_priced_workflow_is_admitted_with_no_derived_budget() {
        let f = workflow_fixture(&["gpt-4o-mini"], true);
        f.service.submit(request()).await.expect("admitted");
        let runs = f.repository.list(RunQuery::default()).await.unwrap();
        assert_eq!(runs.items.len(), 1);
        assert_eq!(f.queue.depth().await.unwrap(), 1);

        let f = workflow_fixture(&["zeta-model", "alpha-model", "gpt-4o-mini"], true);
        let err = f.service.submit(request()).await.unwrap_err();
        assert!(
            matches!(&err, RunSubmissionError::ModelUnpriced { model } if model == "alpha-model"),
            "{err:?}"
        );
    }

    /// D-13: a principal with no allowance entry is admitted for the very same unpriced graph.
    #[tokio::test]
    async fn a_workflow_with_an_unpriced_node_model_is_admitted_without_a_ceiling() {
        let f = workflow_fixture(&["gpt-4o-mini", "gpt-3.5-turbo"], false);
        f.service.submit(request()).await.expect("admitted");
        let runs = f.repository.list(RunQuery::default()).await.unwrap();
        assert_eq!(runs.items.len(), 1);
    }

    /// A workflow graph with no Paladin node names no model: it is admitted through
    /// `admit_for_models` with an empty list, under a ceiling.
    #[tokio::test]
    async fn a_workflow_with_no_paladin_node_is_admitted_through_an_empty_model_list() {
        let f = workflow_fixture(&[], true);
        f.service.submit(request()).await.expect("admitted");

        let admission = Arc::new(RecordingAdmission::default());
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let resolver = CodeWorkflowResolver::new().register("agent-1", graph_on_models(&[]));
        let service = RunSubmissionService::new(repository, queue, Arc::new(resolver))
            .with_treasurer(admission.clone());
        service.submit(request()).await.unwrap();
        assert_eq!(
            *admission.workflow_admits.lock().unwrap(),
            vec![Vec::<String>::new()]
        );
    }
}
