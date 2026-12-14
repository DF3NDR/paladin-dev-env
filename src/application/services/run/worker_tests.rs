//! Kill-mid-run redelivery, `AwaitingInput` ack, resume-with-pending
//! responses, heartbeat cadence and shutdown-drain -- the InMemory twin of
//! PRD 06 acceptance 2 (27-04 Task 2, D-51). Every assertion here is
//! Tier 1: InMemory queue, InMemory repository, `InMemoryWaypointStore`, no
//! Docker. The Redis twin is 27-03's CI job.
//!
//! `CountingFunctionNode` (`paladin_battalion::engine::test_support`) is
//! `pub(crate)` to `paladin-battalion` and unreachable from this facade
//! crate, so this module defines its own minimal `StateNode` doubles
//! (`DelayedCountingNode`), mirroring `tracer_e2e.rs`'s own
//! `AlwaysFailingNode` precedent of a small, local test double rather than
//! reaching for a crate-private one.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::Notify;

use paladin_battalion::engine::shutdown::ShutdownCoordinator;
use paladin_battalion::engine::{
    EdgeSpec, EngineLimits, NodeContext, NodeSpec, StateNode, StateNodeError, WarEngine, WarGraph,
};
use paladin_core::platform::container::allowance::HaltReason;
use paladin_core::platform::container::battlefield::{Battlefield, BattlefieldSchema, StateDelta};
use paladin_core::platform::container::directive::Directive;
use paladin_core::platform::container::execution_result::PaladinResult;
use paladin_core::platform::container::paladin::Paladin;
use paladin_core::platform::container::paladin_error::PaladinError;
use paladin_core::platform::container::parley::ParleyResponse;
use paladin_core::platform::container::run::{
    AssistantRef, Run, RunEventKind, RunId, RunStatus, RunStreamEventKind, RunStreamMode,
    WebhookSpec,
};
use paladin_core::platform::container::token_usage::TokenUsage;
use paladin_core::platform::container::trace::{RunFinishStatus, TraceEvent};
use paladin_core::platform::container::waypoint::{
    NodeId, ThreadId, Waypoint, WaypointId, WaypointStatus,
};
use paladin_core::platform::container::webhook::{
    WebhookAttemptResult, WebhookDelivery, WebhookDeliveryId,
};
use paladin_ports::output::paladin_port::{PaladinPort, PaladinStream};
use paladin_ports::output::run_queue_port::{QueuedRun, RunQueuePort};
use paladin_ports::output::run_repository_port::{
    RunOutcomeRecord, RunPage, RunQuery, RunRepositoryError, RunRepositoryPort,
};
use paladin_ports::output::run_trace_port::RunTracePort;
use paladin_ports::output::spend_guard::{SpendDecision, SpendGuard};
use paladin_ports::output::waypoint_port::{
    ThreadSummary, WaypointError, WaypointPort, WaypointSummary,
};
use paladin_ports::output::webhook_delivery_port::{
    WebhookDeliveryPage, WebhookDeliveryRepositoryError, WebhookDeliveryRepositoryPort,
};
use paladin_storage::run::in_memory::InMemoryRunRepository;
use paladin_storage::run_queue::in_memory::InMemoryRunQueue;
use paladin_storage::run_trace::in_memory::InMemoryRunTraceStore;
use paladin_storage::waypoint::in_memory::InMemoryWaypointStore;
use paladin_storage::webhook::in_memory::InMemoryWebhookDeliveryRepository;

use super::resolver::{AssistantResolver, CodeWorkflowResolver};
use super::worker::{
    LeaseHeartbeat, RUN_ERROR_CHAR_BUDGET, RunWorkerOptions, RunWorkerPool, bounded_run_error,
};

/// A [`PaladinPort`] that must never be called -- every graph in this
/// module is Function/Gate-only, mirroring the `UnusedPaladinPort`
/// precedent (`src/config/engine.rs`, `src/bin/paladin-server.rs`).
struct UnusedPaladinPort;

#[async_trait]
impl PaladinPort for UnusedPaladinPort {
    async fn execute(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinResult, PaladinError> {
        unreachable!("this test's WarGraph has no NodeSpec::Paladin nodes")
    }

    async fn execute_stream(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinStream, PaladinError> {
        unreachable!("this test's WarGraph has no NodeSpec::Paladin nodes")
    }

    fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
        Ok(())
    }
}

/// A [`StateNode`] that counts its own executions and, if `delay` is
/// non-zero, sleeps that long before returning -- the instrument for both
/// "no node re-executes beyond the interrupted superstep" and a
/// deliberately slow superstep (heartbeat / shutdown-drain tests).
struct DelayedCountingNode {
    run_count: Arc<AtomicUsize>,
    delay: Duration,
}

impl DelayedCountingNode {
    fn new(delay: Duration) -> (Arc<Self>, Arc<AtomicUsize>) {
        let run_count = Arc::new(AtomicUsize::new(0));
        (
            Arc::new(Self {
                run_count: run_count.clone(),
                delay,
            }),
            run_count,
        )
    }
}

#[async_trait]
impl StateNode for DelayedCountingNode {
    async fn run(
        &self,
        _state: &Battlefield,
        _ctx: &NodeContext,
    ) -> Result<Directive, StateNodeError> {
        if !self.delay.is_zero() {
            tokio::time::sleep(self.delay).await;
        }
        self.run_count.fetch_add(1, Ordering::SeqCst);
        Ok(StateDelta::new().into())
    }
}

/// A [`WaypointPort`] wrapper around an [`InMemoryWaypointStore`] that, the
/// first time it saves a Waypoint whose `superstep` equals `pause_after`,
/// performs the real save (so the state is durably persisted first), fires
/// a one-shot `Notify`, then parks forever.
///
/// This makes "kill worker A right after superstep N persists" exact rather
/// than racy: the wrapped `save` call is what the engine's own superstep
/// loop is awaiting when the pause fires, so NO subsequent code path
/// (including spawning the next superstep's node tasks) has run yet when
/// the test aborts the outer future -- there is no stray node task to
/// reason about.
struct PausingAfterSuperstep {
    inner: Arc<InMemoryWaypointStore>,
    pause_after: u64,
    paused: Arc<Notify>,
}

impl PausingAfterSuperstep {
    fn new(inner: Arc<InMemoryWaypointStore>, pause_after: u64) -> (Self, Arc<Notify>) {
        let paused = Arc::new(Notify::new());
        (
            Self {
                inner,
                pause_after,
                paused: paused.clone(),
            },
            paused,
        )
    }
}

#[async_trait]
impl WaypointPort for PausingAfterSuperstep {
    async fn save(&self, wp: &Waypoint) -> Result<(), WaypointError> {
        self.inner.save(wp).await?;
        if wp.superstep == self.pause_after {
            self.paused.notify_one();
            std::future::pending::<()>().await;
        }
        Ok(())
    }

    async fn latest(&self, thread: &ThreadId) -> Result<Option<Waypoint>, WaypointError> {
        self.inner.latest(thread).await
    }

    async fn get(
        &self,
        thread: &ThreadId,
        id: &WaypointId,
    ) -> Result<Option<Waypoint>, WaypointError> {
        self.inner.get(thread, id).await
    }

    async fn history(
        &self,
        thread: &ThreadId,
        limit: Option<u32>,
        before: Option<WaypointId>,
    ) -> Result<Vec<WaypointSummary>, WaypointError> {
        self.inner.history(thread, limit, before).await
    }

    async fn list_threads(
        &self,
        limit: Option<u32>,
        before: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<Vec<ThreadSummary>, WaypointError> {
        self.inner.list_threads(limit, before).await
    }

    async fn delete_thread(&self, thread: &ThreadId) -> Result<u64, WaypointError> {
        self.inner.delete_thread(thread).await
    }

    async fn delete_waypoint(
        &self,
        thread: &ThreadId,
        id: &WaypointId,
    ) -> Result<bool, WaypointError> {
        self.inner.delete_waypoint(thread, id).await
    }
}

/// Build a linear `count` node chain (`n0 -> n1 -> ... -> n{count-1}`) of
/// [`DelayedCountingNode`]s, each with `delay`, returning the graph and each
/// node's own run-count handle in chain order.
fn build_chain_graph(count: usize, delay: Duration) -> (Arc<WarGraph>, Vec<Arc<AtomicUsize>>) {
    let mut graph = WarGraph::new(BattlefieldSchema::new(vec![]), EngineLimits::default());
    let mut counters = Vec::with_capacity(count);
    let mut ids = Vec::with_capacity(count);
    for i in 0..count {
        let id = NodeId::new(format!("n{i}"));
        let (node, counter) = DelayedCountingNode::new(delay);
        graph.add_node(id.clone(), NodeSpec::Function(node));
        ids.push(id);
        counters.push(counter);
    }
    for pair in ids.windows(2) {
        graph.add_edge(EdgeSpec {
            from: pair[0].clone(),
            to: pair[1].clone(),
            condition: None,
        });
    }
    graph.add_entry(ids[0].clone());
    (Arc::new(graph), counters)
}

/// Build a single-node graph whose only node is a
/// [`paladin_battalion::engine::graph::NodeSpec::Gate`] approval request --
/// the fixture for `awaiting_input_acks_queue` and
/// `resume_dispatch_uses_pending_responses`.
fn build_gate_graph() -> Arc<WarGraph> {
    use paladin_battalion::engine::InputMapping;
    use paladin_battalion::engine::graph::GateRequestTemplate;
    use paladin_core::platform::container::battlefield::{DispatchRule, FieldName, FieldSpec};
    use paladin_core::platform::container::parley::ParleyKind;

    let field = FieldName::new("approved").unwrap();
    let schema = BattlefieldSchema::new(vec![FieldSpec::new(
        field.clone(),
        DispatchRule::LastWrite,
        Some(serde_json::json!(false)),
        false,
    )]);
    let mut graph = WarGraph::new(schema, EngineLimits::default());
    let gate_id = NodeId::new("gate");
    graph.add_node(
        gate_id.clone(),
        NodeSpec::gate(
            GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("Proceed?")),
            Some(field),
        ),
    );
    graph.add_entry(gate_id);
    Arc::new(graph)
}

/// Insert a fresh `Queued` run against `graph_id` on a fresh thread, and
/// enqueue its pointer, returning the run id and thread id.
async fn submit(
    repository: &Arc<dyn RunRepositoryPort>,
    queue: &Arc<dyn RunQueuePort>,
    assistant_id: &str,
) -> (RunId, ThreadId) {
    let run_id = RunId::new_v7();
    let thread_id = ThreadId::new(format!("thread-{run_id}")).unwrap();
    let run = Run::new(
        run_id.clone(),
        thread_id.clone(),
        AssistantRef {
            assistant_id: assistant_id.to_string(),
            version: 1,
        },
        serde_json::json!({}),
    );
    repository.insert(&run).await.unwrap();
    queue
        .enqueue(QueuedRun {
            run_id: run_id.clone(),
            thread_id: thread_id.clone(),
            attempt: 1,
            enqueued_at: chrono::Utc::now(),
        })
        .await
        .unwrap();
    (run_id, thread_id)
}

// --- worker_pool_lease_expiry_exactly_once ------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn worker_pool_lease_expiry_exactly_once() {
    tokio::time::timeout(Duration::from_secs(30), async {
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let (graph, counters) = build_chain_graph(4, Duration::ZERO);
        let resolver: Arc<dyn AssistantResolver> =
            Arc::new(CodeWorkflowResolver::new().register("chain", graph));

        let store = Arc::new(InMemoryWaypointStore::new());
        let (pausing, paused) = PausingAfterSuperstep::new(store.clone(), 2);
        let pausing = Arc::new(pausing);

        let lease = Duration::from_millis(300);
        let engine_a = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), pausing.clone()));
        let pool_a = Arc::new(RunWorkerPool::new(
            engine_a,
            pausing,
            repository.clone(),
            queue.clone(),
            resolver.clone(),
            lease,
        ));

        let engine_b = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
        let pool_b = Arc::new(RunWorkerPool::new(
            engine_b,
            store.clone(),
            repository.clone(),
            queue.clone(),
            resolver,
            lease,
        ));

        let (run_id, thread_id) = submit(&repository, &queue, "chain").await;

        let a_handle = tokio::spawn(async move { pool_a.run_once().await });
        paused.notified().await;
        // Superstep 2 is durably persisted at this point (observed via
        // `WaypointPort::history`) and worker A's task is parked inside its
        // own `save()` call -- no superstep 3 node has been spawned yet.
        let history_at_pause = store.history(&thread_id, None, None).await.unwrap();
        assert_eq!(
            history_at_pause.len(),
            2,
            "exactly two waypoints must be persisted before the kill"
        );
        a_handle.abort();
        let _ = a_handle.await;

        // Let the lease expire so worker B can dequeue the redelivered
        // message (real wall-clock wait -- the queue lease uses wall-clock
        // instants, D-51's own instruction against `tokio::time::pause`
        // here).
        tokio::time::sleep(lease + Duration::from_millis(100)).await;

        let processed = pool_b.run_once().await.unwrap();
        assert!(processed, "worker B must process the redelivered message");

        let run = repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Completed);

        for (i, counter) in counters.iter().enumerate() {
            assert_eq!(
                counter.load(Ordering::SeqCst),
                1,
                "node n{i} must execute exactly once"
            );
        }

        let history = store.history(&thread_id, None, None).await.unwrap();
        assert_eq!(history.len(), 4, "exactly one waypoint per superstep");
        let mut supersteps: Vec<u64> = history.iter().map(|w| w.superstep).collect();
        supersteps.sort_unstable();
        assert_eq!(supersteps, vec![1, 2, 3, 4]);

        assert_eq!(queue.depth().await.unwrap(), 0);
    })
    .await
    .expect("worker_pool_lease_expiry_exactly_once must finish within 30s");
}

// --- halting transitions write status and reason atomically (G14) -------

/// One mutating repository call, as [`OrderRecordingRepository`] logs it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum WriteEvent {
    /// A bare `update_status` (the claim arms) with its target status.
    StatusFlip { to: RunStatus },
    /// A bare `record_outcome` -- no terminal transition may make one any more.
    Outcome,
    /// One atomic `transition_with_outcome`, with what its outcome record carried.
    Terminal {
        to: RunStatus,
        reason_present: bool,
        waypoint_present: bool,
    },
}

/// A [`RunRepositoryPort`] double that delegates to an [`InMemoryRunRepository`] and logs every
/// mutating terminal-path write as a [`WriteEvent`]: `update_status`, `record_outcome` and
/// `transition_with_outcome`. Every other method is a straight delegation.
struct OrderRecordingRepository {
    inner: InMemoryRunRepository,
    log: std::sync::Mutex<Vec<WriteEvent>>,
}

impl OrderRecordingRepository {
    fn new() -> Self {
        Self {
            inner: InMemoryRunRepository::new(),
            log: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn log(&self) -> Vec<WriteEvent> {
        self.log.lock().unwrap().clone()
    }
}

#[async_trait]
impl RunRepositoryPort for OrderRecordingRepository {
    async fn insert(&self, run: &Run) -> Result<(), RunRepositoryError> {
        self.inner.insert(run).await
    }

    async fn get(&self, run_id: &RunId) -> Result<Option<Run>, RunRepositoryError> {
        self.inner.get(run_id).await
    }

    async fn update_status(
        &self,
        run_id: &RunId,
        from: RunStatus,
        to: RunStatus,
        at: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), RunRepositoryError> {
        self.log.lock().unwrap().push(WriteEvent::StatusFlip { to });
        self.inner.update_status(run_id, from, to, at).await
    }

    async fn record_outcome(
        &self,
        run_id: &RunId,
        outcome: RunOutcomeRecord,
    ) -> Result<(), RunRepositoryError> {
        self.log.lock().unwrap().push(WriteEvent::Outcome);
        self.inner.record_outcome(run_id, outcome).await
    }

    async fn transition_with_outcome(
        &self,
        run_id: &RunId,
        from: RunStatus,
        to: RunStatus,
        at: chrono::DateTime<chrono::Utc>,
        outcome: RunOutcomeRecord,
    ) -> Result<(), RunRepositoryError> {
        self.log.lock().unwrap().push(WriteEvent::Terminal {
            to,
            reason_present: outcome.halt_reason.is_some(),
            waypoint_present: outcome.final_waypoint_id.is_some(),
        });
        self.inner
            .transition_with_outcome(run_id, from, to, at, outcome)
            .await
    }

    async fn list(&self, query: RunQuery) -> Result<RunPage, RunRepositoryError> {
        self.inner.list(query).await
    }

    async fn active_run_for_thread(
        &self,
        thread_id: &ThreadId,
    ) -> Result<Option<Run>, RunRepositoryError> {
        self.inner.active_run_for_thread(thread_id).await
    }

    async fn request_cancel(&self, run_id: &RunId) -> Result<RunStatus, RunRepositoryError> {
        self.inner.request_cancel(run_id).await
    }

    async fn is_cancel_requested(&self, thread_id: &ThreadId) -> Result<bool, RunRepositoryError> {
        self.inner.is_cancel_requested(thread_id).await
    }

    async fn bump_attempt(&self, run_id: &RunId) -> Result<u32, RunRepositoryError> {
        self.inner.bump_attempt(run_id).await
    }

    async fn record_resume(
        &self,
        run_id: &RunId,
        responses: Vec<ParleyResponse>,
    ) -> Result<u32, RunRepositoryError> {
        self.inner.record_resume(run_id, responses).await
    }

    async fn clear_pending_responses(&self, run_id: &RunId) -> Result<(), RunRepositoryError> {
        self.inner.clear_pending_responses(run_id).await
    }
}

/// A [`SpendGuard`] that halts at its first consultation with a fixed reason.
struct AlwaysHalts(HaltReason);

#[async_trait]
impl SpendGuard for AlwaysHalts {
    async fn check(&self, _thread: &ThreadId) -> SpendDecision {
        SpendDecision::Halt(self.0.clone())
    }
}

/// G14 / PLAT-09 / T-42-13 by atomicity (FIXES-07, D-02): a spend-halted run's worker makes ONE
/// terminal write carrying the status and the reason together, so a single `get` shows `Halted`
/// with its reason and fork-point Waypoint, and the repository saw no bare `record_outcome` and
/// no bare terminal `update_status`; a `Completed` transition is the same single write.
#[tokio::test]
async fn halting_transition_writes_status_and_reason_in_one_operation() {
    let reason = HaltReason::LedgerUnavailable;

    // Halted: one atomic terminal write.
    let repository = Arc::new(OrderRecordingRepository::new());
    let repo_port: Arc<dyn RunRepositoryPort> = repository.clone();
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let (graph, counters) = build_chain_graph(2, Duration::ZERO);
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("chain", graph));
    let engine = Arc::new(
        WarEngine::new(Arc::new(UnusedPaladinPort), store.clone())
            .with_spend_guard(Arc::new(AlwaysHalts(reason.clone()))),
    );
    let pool = RunWorkerPool::new(
        engine,
        store,
        repo_port.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    );
    let (run_id, _thread) = submit(&repo_port, &queue, "chain").await;

    assert!(pool.run_once().await.unwrap());

    let run = repo_port.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Halted);
    assert_eq!(run.halt_reason, Some(reason));
    assert_eq!(run.error, None, "a halt is a resume point, not a failure");
    assert!(
        run.final_waypoint_id.is_some(),
        "the fork point is recorded"
    );
    assert_eq!(counters[0].load(Ordering::SeqCst), 0, "no node ran");
    assert_eq!(
        repository.log(),
        vec![
            WriteEvent::StatusFlip {
                to: RunStatus::Running
            },
            WriteEvent::Terminal {
                to: RunStatus::Halted,
                reason_present: true,
                waypoint_present: true,
            },
        ],
        "one terminal write carries the reason and the Waypoint with the halted status; no \
         record_outcome and no bare terminal update_status"
    );

    // Completed: the same single write, without a reason.
    let repository = Arc::new(OrderRecordingRepository::new());
    let repo_port: Arc<dyn RunRepositoryPort> = repository.clone();
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let (graph, _counters) = build_chain_graph(1, Duration::ZERO);
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("chain", graph));
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let pool = RunWorkerPool::new(
        engine,
        store,
        repo_port.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    );
    let (run_id, _thread) = submit(&repo_port, &queue, "chain").await;
    assert!(pool.run_once().await.unwrap());
    let run = repo_port.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Completed);
    assert_eq!(run.halt_reason, None);
    let log = repository.log();
    assert_eq!(
        log,
        vec![
            WriteEvent::StatusFlip {
                to: RunStatus::Running
            },
            WriteEvent::Terminal {
                to: RunStatus::Completed,
                reason_present: false,
                waypoint_present: run.final_waypoint_id.is_some(),
            },
        ],
        "completed is one atomic terminal write too"
    );
}

// --- awaiting_input_acks_queue -------------------------------------------

#[tokio::test]
async fn awaiting_input_acks_queue() {
    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("gate", build_gate_graph()));
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let worker = RunWorkerPool::new(
        engine,
        store,
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    );

    let (run_id, _thread_id) = submit(&repository, &queue, "gate").await;

    let processed = worker.run_once().await.unwrap();
    assert!(processed);

    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::AwaitingInput);
    assert_eq!(run.attempt, 1);
    assert_eq!(queue.depth().await.unwrap(), 0);
}

// --- resume_dispatch_uses_pending_responses ------------------------------

#[tokio::test]
async fn resume_dispatch_uses_pending_responses() {
    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("gate", build_gate_graph()));
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let worker = RunWorkerPool::new(
        engine,
        store.clone(),
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    );

    let (run_id, thread_id) = submit(&repository, &queue, "gate").await;
    assert!(worker.run_once().await.unwrap());
    let suspended = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(suspended.status, RunStatus::AwaitingInput);

    let latest = store.latest(&thread_id).await.unwrap().unwrap();
    let parleys = match latest.status {
        WaypointStatus::AwaitingInput { parleys, .. } => parleys,
        other => panic!("expected AwaitingInput, got {other:?}"),
    };
    let parley = parleys.first().expect("gate raised exactly one parley");

    let response = ParleyResponse {
        parley_id: parley.parley_id,
        kind: parley.kind.clone(),
        prompt: parley.prompt.clone(),
        value: serde_json::json!(true),
        responded_by: Some("tester".to_string()),
        responded_at: chrono::Utc::now(),
        defaulted: false,
    };
    let attempt = repository
        .record_resume(&run_id, vec![response])
        .await
        .unwrap();
    assert_eq!(attempt, 2);

    // The AwaitingInput ack already removed the original message (D-22);
    // a resume re-enqueues the SAME run_id (D-19).
    queue
        .enqueue(QueuedRun {
            run_id: run_id.clone(),
            thread_id: thread_id.clone(),
            attempt,
            enqueued_at: chrono::Utc::now(),
        })
        .await
        .unwrap();

    let processed = worker.run_once().await.unwrap();
    assert!(processed);

    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Completed);
    assert!(run.pending_responses.is_empty());
    assert_eq!(run.attempt, 2);
}

// --- first_dispatch_on_a_thread_already_parked_is_still_refused ----------

/// D-21 (plan 61-09): the redelivery fix applies to redeliveries only. A brand-new `Queued`
/// run dispatched on a thread that is already parked at `AwaitingInput` is refused by the
/// engine and recorded `Failed` with the engine's refusal as its error, exactly as before the
/// fix: the thread's park Waypoint is untouched and no node executes.
#[tokio::test]
async fn first_dispatch_on_a_thread_already_parked_is_still_refused() {
    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let graph = build_gate_graph();
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("gate", graph.clone()));
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let worker = RunWorkerPool::new(
        engine.clone(),
        store.clone(),
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    );

    let (run_id, thread_id) = submit(&repository, &queue, "gate").await;
    // Park the thread without the worker, so the run's first dispatch meets a parked thread.
    let parked_outcome = engine
        .start(&graph, thread_id.clone(), StateDelta::new())
        .await
        .expect("the gate graph starts");
    assert!(
        matches!(
            parked_outcome,
            paladin_battalion::engine::RunOutcome::AwaitingInput { .. }
        ),
        "{parked_outcome:?}"
    );
    let park = store.latest(&thread_id).await.unwrap().unwrap();
    assert!(matches!(park.status, WaypointStatus::AwaitingInput { .. }));

    assert!(worker.run_once().await.unwrap());

    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Failed, "{run:?}");
    assert!(
        run.error.as_deref().is_some_and(|error| {
            error.contains("awaiting input and cannot be resumed with plain `resume`")
        }),
        "the engine's refusal is the run's error: {run:?}"
    );
    assert_eq!(run.final_waypoint_id, None, "{run:?}");
    let latest = store.latest(&thread_id).await.unwrap().unwrap();
    assert_eq!(latest, park, "the park Waypoint is unchanged");
    assert!(
        !worker.run_once().await.unwrap(),
        "the refused message was acked"
    );
}

// --- heartbeat_extends_at_lease_over_four --------------------------------

/// A [`RunQueuePort`] wrapping [`InMemoryRunQueue`] that records every
/// `extend_lease` call's timestamp -- shared by
/// `heartbeat_extends_at_lease_over_four` (a positive lease keeps
/// extending) and `lease_heartbeat_with_a_zero_lease_never_extends` (a
/// zero lease extends zero times, WR-04).
struct RecordingQueue {
    inner: InMemoryRunQueue,
    extend_calls: std::sync::Mutex<Vec<tokio::time::Instant>>,
}

impl RecordingQueue {
    fn new() -> Self {
        Self {
            inner: InMemoryRunQueue::new(),
            extend_calls: std::sync::Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl RunQueuePort for RecordingQueue {
    async fn enqueue(
        &self,
        run: QueuedRun,
    ) -> Result<(), paladin_ports::output::run_queue_port::QueueError> {
        self.inner.enqueue(run).await
    }

    async fn dequeue(
        &self,
        lease: Duration,
    ) -> Result<
        Option<paladin_ports::output::run_queue_port::LeasedRun>,
        paladin_ports::output::run_queue_port::QueueError,
    > {
        self.inner.dequeue(lease).await
    }

    async fn extend_lease(
        &self,
        token: &paladin_ports::output::run_queue_port::LeaseToken,
        lease: Duration,
    ) -> Result<(), paladin_ports::output::run_queue_port::QueueError> {
        self.extend_calls
            .lock()
            .unwrap()
            .push(tokio::time::Instant::now());
        self.inner.extend_lease(token, lease).await
    }

    async fn ack(
        &self,
        token: &paladin_ports::output::run_queue_port::LeaseToken,
    ) -> Result<(), paladin_ports::output::run_queue_port::QueueError> {
        self.inner.ack(token).await
    }

    async fn nack(
        &self,
        token: &paladin_ports::output::run_queue_port::LeaseToken,
        requeue_delay: Duration,
    ) -> Result<(), paladin_ports::output::run_queue_port::QueueError> {
        self.inner.nack(token, requeue_delay).await
    }

    async fn depth(&self) -> Result<u64, paladin_ports::output::run_queue_port::QueueError> {
        self.inner.depth().await
    }
}

/// (WR-04) Constructing a [`LeaseHeartbeat`] with a zero-duration lease
/// must start no background task: a zero interval would make
/// `tokio::time::sleep` resolve immediately, turning the extend-lease loop
/// into a CPU-bound spin. This is the tripwire for that guard -- letting
/// real time pass and asserting the recorded `extend_lease` count is
/// EXACTLY zero (not merely bounded), so any future regression to a
/// spinning heartbeat fails immediately.
#[tokio::test(flavor = "multi_thread")]
async fn lease_heartbeat_with_a_zero_lease_never_extends() {
    tokio::time::timeout(Duration::from_secs(5), async {
        let recording = Arc::new(RecordingQueue::new());
        let queue: Arc<dyn RunQueuePort> = recording.clone();
        let token = paladin_ports::output::run_queue_port::LeaseToken::new("zero-lease-token");

        let heartbeat = LeaseHeartbeat::spawn(queue, token, Duration::ZERO);

        // Let enough real time pass that a spinning implementation would
        // have made many `extend_lease` calls by now.
        tokio::time::sleep(Duration::from_millis(200)).await;
        drop(heartbeat);

        let calls = recording.extend_calls.lock().unwrap();
        assert_eq!(
            calls.len(),
            0,
            "a zero-duration lease must start no heartbeat task at all, got {} extend_lease calls",
            calls.len()
        );
    })
    .await
    .expect("lease_heartbeat_with_a_zero_lease_never_extends must finish within 5s");
}

#[tokio::test(flavor = "multi_thread")]
async fn heartbeat_extends_at_lease_over_four() {
    tokio::time::timeout(Duration::from_secs(15), async {
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let recording = Arc::new(RecordingQueue::new());
        let queue: Arc<dyn RunQueuePort> = recording.clone();
        let store = Arc::new(InMemoryWaypointStore::new());
        let (graph, _counters) = build_chain_graph(1, Duration::from_secs(1));
        let resolver: Arc<dyn AssistantResolver> =
            Arc::new(CodeWorkflowResolver::new().register("slow", graph));
        let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
        let worker = RunWorkerPool::new(
            engine,
            store,
            repository.clone(),
            queue.clone(),
            resolver,
            Duration::from_millis(400),
        );

        let (run_id, _thread_id) = submit(&repository, &queue, "slow").await;
        assert!(worker.run_once().await.unwrap());

        let run = repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Completed);

        let calls = recording.extend_calls.lock().unwrap();
        assert!(
            calls.len() >= 8,
            "expected at least 8 lease extensions over a 1s run with a 400ms lease, got {}",
            calls.len()
        );
    })
    .await
    .expect("heartbeat_extends_at_lease_over_four must finish within 15s");
}

// --- shutdown_drains_in_flight_run ---------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn shutdown_drains_in_flight_run() {
    tokio::time::timeout(Duration::from_secs(15), async {
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let store = Arc::new(InMemoryWaypointStore::new());
        // Two supersteps: the first (500ms) is in flight when shutdown
        // fires; the engine observes cancellation at the boundary BEFORE
        // the second superstep starts, so the run ends `Halted` after
        // exactly one superstep, never running the second node.
        let (graph, counters) = build_chain_graph(2, Duration::from_millis(500));
        let resolver: Arc<dyn AssistantResolver> =
            Arc::new(CodeWorkflowResolver::new().register("slow-chain", graph));

        let coordinator = ShutdownCoordinator::new();
        let engine = Arc::new(
            WarEngine::new(Arc::new(UnusedPaladinPort), store.clone())
                .with_cancellation_token(coordinator.token()),
        );
        let pool = Arc::new(
            RunWorkerPool::new(
                engine,
                store,
                repository.clone(),
                queue.clone(),
                resolver,
                Duration::from_secs(30),
            )
            .with_shutdown_coordinator(coordinator.clone()),
        );

        let (run_id, _thread_id) = submit(&repository, &queue, "slow-chain").await;

        let handles = pool.spawn(RunWorkerOptions {
            concurrency: 1,
            lease: Duration::from_secs(30),
            min_probe_interval: Duration::from_millis(20),
        });

        // Let the worker dequeue and start the first (slow) superstep
        // before requesting shutdown.
        tokio::time::sleep(Duration::from_millis(100)).await;

        let outcome = coordinator.cancel_and_wait(Duration::from_secs(2)).await;
        assert!(
            outcome.drained(),
            "the in-flight run must drain within grace"
        );

        for handle in handles {
            // Every spawned task must have exited on its own by now.
            tokio::time::timeout(Duration::from_millis(500), handle)
                .await
                .expect("worker task must have exited after drain")
                .expect("worker task must not panic");
        }

        let run = repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(
            run.status,
            RunStatus::Running,
            "a shutdown-halted run stays Running -- it is a redelivery point, not a finish"
        );
        assert_eq!(
            counters[1].load(Ordering::SeqCst),
            0,
            "the second node must never run"
        );

        // The message was nacked with a zero delay: it must be visible
        // again immediately.
        assert_eq!(queue.depth().await.unwrap(), 1);
        let redelivered = queue
            .dequeue(Duration::from_secs(30))
            .await
            .unwrap()
            .expect("the message must be visible again after the shutdown nack");
        assert_eq!(redelivered.queued.run_id, run_id);
    })
    .await
    .expect("shutdown_drains_in_flight_run must finish within 15s");
}

// --- webhook delivery hook (27-13, D-40, PLAT-FR-14) --------------------

/// Insert a fresh `Queued` run carrying `webhook`, enqueue its pointer, and
/// return the run/thread ids -- mirrors `submit` but for the webhook-hook
/// tests.
async fn submit_with_webhook(
    repository: &Arc<dyn RunRepositoryPort>,
    queue: &Arc<dyn RunQueuePort>,
    assistant_id: &str,
    webhook: WebhookSpec,
) -> (RunId, ThreadId) {
    let run_id = RunId::new_v7();
    let thread_id = ThreadId::new(format!("thread-{run_id}")).unwrap();
    let run = Run::new(
        run_id.clone(),
        thread_id.clone(),
        AssistantRef {
            assistant_id: assistant_id.to_string(),
            version: 1,
        },
        serde_json::json!({}),
    )
    .with_webhook(webhook);
    repository.insert(&run).await.unwrap();
    queue
        .enqueue(QueuedRun {
            run_id: run_id.clone(),
            thread_id: thread_id.clone(),
            attempt: 1,
            enqueued_at: chrono::Utc::now(),
        })
        .await
        .unwrap();
    (run_id, thread_id)
}

/// A [`WebhookDeliveryRepositoryPort`] test double whose `enqueue` always
/// fails -- proves a delivery-repository error is logged and NEVER changes
/// the run's own status (prohibition P2).
struct AlwaysErrorWebhookDeliveries;

#[async_trait]
impl WebhookDeliveryRepositoryPort for AlwaysErrorWebhookDeliveries {
    async fn enqueue(
        &self,
        _delivery: WebhookDelivery,
    ) -> Result<(), WebhookDeliveryRepositoryError> {
        Err(WebhookDeliveryRepositoryError::Backend {
            source: "always fails".into(),
        })
    }

    async fn get(
        &self,
        delivery_id: &WebhookDeliveryId,
    ) -> Result<Option<WebhookDelivery>, WebhookDeliveryRepositoryError> {
        Err(WebhookDeliveryRepositoryError::NotFound {
            delivery_id: delivery_id.clone(),
        })
    }

    async fn claim_due(
        &self,
        _now: chrono::DateTime<chrono::Utc>,
        _limit: u32,
    ) -> Result<Vec<WebhookDelivery>, WebhookDeliveryRepositoryError> {
        Ok(vec![])
    }

    async fn record_attempt(
        &self,
        delivery_id: &WebhookDeliveryId,
        _result: WebhookAttemptResult,
    ) -> Result<(), WebhookDeliveryRepositoryError> {
        Err(WebhookDeliveryRepositoryError::NotFound {
            delivery_id: delivery_id.clone(),
        })
    }

    async fn list_for_run(
        &self,
        _run_id: &RunId,
        _limit: u32,
        _cursor: Option<WebhookDeliveryId>,
    ) -> Result<WebhookDeliveryPage, WebhookDeliveryRepositoryError> {
        Ok(WebhookDeliveryPage::default())
    }
}

#[tokio::test]
async fn webhook_delivery_enqueued_on_completed_event() {
    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let (graph, _counters) = build_chain_graph(1, Duration::ZERO);
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("chain-webhook", graph));
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let deliveries: Arc<dyn WebhookDeliveryRepositoryPort> =
        Arc::new(InMemoryWebhookDeliveryRepository::new());
    let worker = RunWorkerPool::new(
        engine,
        store,
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    )
    .with_webhook_deliveries(Arc::clone(&deliveries));

    let webhook = WebhookSpec {
        url: "https://example.com/hook".to_string(),
        secret: None,
        events: vec![RunEventKind::Completed],
    };
    let (run_id, _thread_id) =
        submit_with_webhook(&repository, &queue, "chain-webhook", webhook).await;

    assert!(worker.run_once().await.unwrap());
    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Completed);

    let page = deliveries.list_for_run(&run_id, 10, None).await.unwrap();
    assert_eq!(page.items.len(), 1, "exactly one delivery must be enqueued");
    assert!(matches!(page.items[0].event, RunEventKind::Completed));
    assert!(page.items[0].payload.contains(run_id.as_str()));
}

#[tokio::test]
async fn webhook_delivery_repository_error_never_affects_run_status() {
    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let (graph, _counters) = build_chain_graph(1, Duration::ZERO);
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("chain-webhook-err", graph));
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let deliveries: Arc<dyn WebhookDeliveryRepositoryPort> = Arc::new(AlwaysErrorWebhookDeliveries);
    let worker = RunWorkerPool::new(
        engine,
        store,
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    )
    .with_webhook_deliveries(deliveries);

    let webhook = WebhookSpec {
        url: "https://example.com/hook".to_string(),
        secret: None,
        events: vec![RunEventKind::Completed],
    };
    let (run_id, _thread_id) =
        submit_with_webhook(&repository, &queue, "chain-webhook-err", webhook).await;

    assert!(worker.run_once().await.unwrap());
    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(
        run.status,
        RunStatus::Completed,
        "a webhook delivery repository error must never change the run's own status"
    );
}

// --- agent_kind_run_with_a_webhook_enqueues_a_delivery (PLAT-08) --------

/// An [`AssistantResolver`] resolving every id to a code-registered
/// `Runnable::Agent` -- the legacy dispatch path `run_once` routes to
/// [`super::worker::RunWorkerPool::run_agent`], which binds the event bus,
/// streams through the per-run trace dispatcher and enqueues its webhook
/// deliveries exactly as the graph path does.
struct AgentOnlyResolver;

#[async_trait]
impl AssistantResolver for AgentOnlyResolver {
    async fn resolve(
        &self,
        assistant_id: &str,
        version: Option<u32>,
    ) -> Result<super::resolver::ResolvedAssistant, super::resolver::ResolveError> {
        use paladin_core::base::entity::Entity;
        use paladin_core::platform::container::paladin::PaladinData;

        Ok(super::resolver::ResolvedAssistant {
            reference: AssistantRef {
                assistant_id: assistant_id.to_string(),
                version: version.unwrap_or(1),
            },
            runnable: super::resolver::Runnable::Agent(Arc::new(Entity::new(
                PaladinData::default(),
                Some(assistant_id.to_string()),
            ))),
            allowed_roles: vec![],
            source: paladin_core::platform::container::assistant::AssistantSource::Code,
        })
    }
}

/// A [`PaladinPort`] that always succeeds with a fixed output, standing in
/// for a real LLM call -- this test only cares about the webhook/event-bus
/// carve-out, not agent execution semantics.
struct AlwaysSucceedsPaladinPort;

#[async_trait]
impl PaladinPort for AlwaysSucceedsPaladinPort {
    async fn execute(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinResult, PaladinError> {
        Ok(PaladinResult {
            output: "agent completed".to_string(),
            usage: TokenUsage::new(11, 7),
            ..Default::default()
        })
    }

    async fn execute_stream(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinStream, PaladinError> {
        unreachable!("this test never calls execute_stream")
    }

    fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
        Ok(())
    }
}

/// PLAT-08, D-15: assistant-kind parity. An `Agent`-kind run carrying a
/// `webhook` spec subscribed to `completed` completes normally and enqueues
/// EXACTLY ONE `Pending` delivery through the same
/// `webhook_delivery_for_outcome` -> `enqueue` path the `Runnable::Workflow`
/// path uses (`webhook_delivery_enqueued_on_completed_event`, above),
/// strictly after the status write and ack. This is the WR-02 tripwire
/// inverted (ledger row 31): it used to assert zero deliveries.
#[tokio::test]
async fn agent_kind_run_with_a_webhook_enqueues_a_delivery() {
    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let resolver: Arc<dyn AssistantResolver> = Arc::new(AgentOnlyResolver);
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let deliveries: Arc<dyn WebhookDeliveryRepositoryPort> =
        Arc::new(InMemoryWebhookDeliveryRepository::new());
    let worker = RunWorkerPool::new(
        engine,
        store,
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    )
    .with_paladin_port(Arc::new(AlwaysSucceedsPaladinPort))
    .with_webhook_deliveries(Arc::clone(&deliveries));

    let webhook = WebhookSpec {
        url: "https://example.com/hook".to_string(),
        secret: None,
        events: vec![RunEventKind::Completed],
    };
    let (run_id, _thread_id) =
        submit_with_webhook(&repository, &queue, "code-agent", webhook).await;

    assert!(worker.run_once().await.unwrap());

    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Completed);

    let page = deliveries.list_for_run(&run_id, 10, None).await.unwrap();
    assert_eq!(
        page.items.len(),
        1,
        "an Agent-kind run must enqueue exactly one delivery"
    );
    let delivery = &page.items[0];
    assert!(matches!(
        delivery.status,
        paladin_core::platform::container::webhook::WebhookDeliveryStatus::Pending
    ));
    assert!(matches!(delivery.event, RunEventKind::Completed));

    let payload: serde_json::Value = serde_json::from_str(&delivery.payload).unwrap();
    assert_eq!(payload["run_id"], run_id.as_str());
    assert_eq!(payload["status"], "completed");
    assert_eq!(payload["event"], "completed");
    assert_eq!(payload["assistant"]["assistant_id"], "code-agent");
    assert_eq!(payload["assistant"]["version"], 1);
}

// --- 45-02 (PLAT-08): agent runs stream live through the one mapping ---

/// D-14, D-00e: a code-registered agent run streams `node_started`,
/// `node_finished` and exactly one `done` in `Live` mode, every one of them
/// produced by `RunEventBusSink` -> `map_trace_event` (never a hand-published
/// event), with the agent call's non-zero usage on both `node_finished` and
/// `done`.
///
/// `RunStarted` maps to no wire event (D-24, the `map_trace_event` table), so
/// D-16's "`RunStarted`-derived" evidence is asserted where it actually lands:
/// the first persisted `run_traces` row (seq 1) of a gapless 1..=4 sequence
/// ending in `RunFinished`; the first WIRE event is `node_started`.
#[tokio::test]
async fn agent_kind_run_streams_done_live() {
    use crate::application::services::run::events::RunEventBus;
    use crate::config::trace::TraceConfig;

    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let resolver: Arc<dyn AssistantResolver> = Arc::new(AgentOnlyResolver);
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let bus = Arc::new(RunEventBus::new());
    let traces = Arc::new(InMemoryRunTraceStore::new());
    let worker = RunWorkerPool::new(
        engine,
        store,
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    )
    .with_paladin_port(Arc::new(AlwaysSucceedsPaladinPort))
    .with_event_bus(bus.clone())
    .with_trace_config(TraceConfig {
        log_sink: false,
        persist: true,
        ..TraceConfig::default()
    })
    .with_run_trace_port(traces.clone());

    let (run_id, thread_id) = submit(&repository, &queue, "code-agent").await;
    // Pre-bind so a subscriber can attach before `run_agent`'s own `bind`
    // re-affirms the SAME channel (`bind` is idempotent).
    bus.bind(thread_id.clone(), run_id.clone()).await;
    let mut rx = bus
        .subscribe(&run_id)
        .await
        .expect("the channel exists once bound");

    assert!(worker.run_once().await.unwrap());
    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Completed);

    let mut events = Vec::new();
    while let Ok(event) = rx.try_recv() {
        events.push(event);
    }
    let kinds: Vec<RunStreamEventKind> = events.iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        vec![
            RunStreamEventKind::NodeStarted,
            RunStreamEventKind::NodeFinished,
            RunStreamEventKind::Done,
        ],
        "an agent run must stream node_started, node_finished, then exactly one done"
    );
    assert!(
        events.iter().all(|e| e.mode == RunStreamMode::Live),
        "every agent-run wire event must be Live"
    );

    let expected_usage = serde_json::to_value(TokenUsage::new(11, 7)).unwrap();
    assert_eq!(events[0].payload["node_id"], "code-agent");
    assert_eq!(events[1].payload["outcome"], "Succeeded");
    assert_eq!(events[1].payload["usage"], expected_usage);
    assert_eq!(events[2].payload["status"], "completed");
    assert_eq!(events[2].payload["usage"], expected_usage);
    assert!(
        events[2].payload["usage"]["total_tokens"].as_u64().unwrap() > 0,
        "the done event must carry the agent call's non-zero usage"
    );

    // The persisting sink drains on its own schedule: poll until the
    // terminal row lands (up to 2 s).
    let mut rows = Vec::new();
    for _ in 0..100 {
        rows = traces.read(&thread_id, 0, 100).await.unwrap();
        if rows
            .iter()
            .any(|r| matches!(r.event, TraceEvent::RunFinished { .. }))
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let seqs: Vec<u64> = rows.iter().map(|r| r.seq).collect();
    assert_eq!(
        seqs,
        vec![1, 2, 3, 4],
        "the persisted trace must be gapless"
    );
    match &rows[0].event {
        TraceEvent::RunStarted {
            run_id: traced_run,
            graph_fingerprint,
        } => {
            assert_eq!(traced_run.as_ref(), Some(&run_id));
            assert_eq!(graph_fingerprint, "agent");
        }
        other => panic!("seq 1 must be RunStarted, got {other:?}"),
    }
    assert!(matches!(rows[1].event, TraceEvent::NodeStarted { .. }));
    assert!(matches!(rows[2].event, TraceEvent::NodeFinished { .. }));
    assert!(matches!(
        rows[3].event,
        TraceEvent::RunFinished {
            status: RunFinishStatus::Completed,
            total_supersteps: 0,
            ..
        }
    ));
}

/// A [`PaladinPort`] whose every call fails, standing in for an LLM outage.
/// The error text is deliberately recognisable so a test can prove it never
/// reaches a wire event (T-45-08).
struct AlwaysFailsPaladinPort;

/// The failure text [`AlwaysFailsPaladinPort`] returns.
const AGENT_FAILURE_TEXT: &str = "llm exploded: sk-agent-secret-marker";

#[async_trait]
impl PaladinPort for AlwaysFailsPaladinPort {
    async fn execute(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinResult, PaladinError> {
        Err(PaladinError::ExecutionError(AGENT_FAILURE_TEXT.to_string()))
    }

    async fn execute_stream(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinStream, PaladinError> {
        unreachable!("this test never calls execute_stream")
    }

    fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
        Ok(())
    }
}

/// Build a pool over an [`AgentOnlyResolver`] with `port`, an event bus and
/// (optionally) a webhook delivery repository -- the shared harness of the
/// 45-02 agent-path failure tests.
#[allow(clippy::type_complexity)]
fn agent_pool(
    port: Arc<dyn PaladinPort>,
    deliveries: Option<Arc<dyn WebhookDeliveryRepositoryPort>>,
) -> (
    RunWorkerPool<InMemoryWaypointStore>,
    Arc<dyn RunRepositoryPort>,
    Arc<dyn RunQueuePort>,
    Arc<super::events::RunEventBus>,
) {
    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let (mut pool, bus) = agent_pool_over(port, repository.clone(), queue.clone());
    if let Some(deliveries) = deliveries {
        pool = pool.with_webhook_deliveries(deliveries);
    }
    (pool, repository, queue, bus)
}

/// [`agent_pool`]'s body over an injected repository and queue, so a test can hand the worker
/// a double that fails one write ([`FailingWriteRepository`]) or counts acks and nacks
/// ([`AckNackQueue`]). Returns the pool and its event bus.
fn agent_pool_over(
    port: Arc<dyn PaladinPort>,
    repository: Arc<dyn RunRepositoryPort>,
    queue: Arc<dyn RunQueuePort>,
) -> (
    RunWorkerPool<InMemoryWaypointStore>,
    Arc<super::events::RunEventBus>,
) {
    let store = Arc::new(InMemoryWaypointStore::new());
    let resolver: Arc<dyn AssistantResolver> = Arc::new(AgentOnlyResolver);
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let bus = Arc::new(super::events::RunEventBus::new());
    let pool = RunWorkerPool::new(
        engine,
        store,
        repository,
        queue,
        resolver,
        Duration::from_secs(30),
    )
    .with_paladin_port(port)
    .with_event_bus(bus.clone())
    .with_trace_config(crate::config::trace::TraceConfig {
        log_sink: false,
        ..crate::config::trace::TraceConfig::default()
    });
    (pool, bus)
}

// --- 45-REVIEW WR-04 (plan 57-13, D-14): a terminal event follows the durable write -------

/// The one repository write a [`FailingWriteRepository`] refuses.
enum FailAt {
    /// `transition_with_outcome` whose target status is this one (the atomic terminal write,
    /// FIXES-07, D-02); the dispatch-time claim flip is a plain `update_status` and is delegated.
    Terminal(RunStatus),
}

/// A [`RunRepositoryPort`] double that delegates to an [`InMemoryRunRepository`] except for the
/// one write named by its [`FailAt`], which fails with a fixed backend error. Standing in for a
/// store that goes away between the agent call and the durable terminal write.
struct FailingWriteRepository {
    inner: InMemoryRunRepository,
    fail_at: FailAt,
}

impl FailingWriteRepository {
    fn new(fail_at: FailAt) -> Self {
        Self {
            inner: InMemoryRunRepository::new(),
            fail_at,
        }
    }

    fn injected() -> RunRepositoryError {
        RunRepositoryError::Backend {
            source: "injected write failure".into(),
        }
    }
}

#[async_trait]
impl RunRepositoryPort for FailingWriteRepository {
    async fn insert(&self, run: &Run) -> Result<(), RunRepositoryError> {
        self.inner.insert(run).await
    }

    async fn get(&self, run_id: &RunId) -> Result<Option<Run>, RunRepositoryError> {
        self.inner.get(run_id).await
    }

    async fn update_status(
        &self,
        run_id: &RunId,
        from: RunStatus,
        to: RunStatus,
        at: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), RunRepositoryError> {
        self.inner.update_status(run_id, from, to, at).await
    }

    async fn record_outcome(
        &self,
        run_id: &RunId,
        outcome: RunOutcomeRecord,
    ) -> Result<(), RunRepositoryError> {
        self.inner.record_outcome(run_id, outcome).await
    }

    async fn transition_with_outcome(
        &self,
        run_id: &RunId,
        from: RunStatus,
        to: RunStatus,
        at: chrono::DateTime<chrono::Utc>,
        outcome: RunOutcomeRecord,
    ) -> Result<(), RunRepositoryError> {
        let FailAt::Terminal(target) = &self.fail_at;
        if *target == to {
            return Err(Self::injected());
        }
        self.inner
            .transition_with_outcome(run_id, from, to, at, outcome)
            .await
    }

    async fn list(&self, query: RunQuery) -> Result<RunPage, RunRepositoryError> {
        self.inner.list(query).await
    }

    async fn active_run_for_thread(
        &self,
        thread_id: &ThreadId,
    ) -> Result<Option<Run>, RunRepositoryError> {
        self.inner.active_run_for_thread(thread_id).await
    }

    async fn request_cancel(&self, run_id: &RunId) -> Result<RunStatus, RunRepositoryError> {
        self.inner.request_cancel(run_id).await
    }

    async fn is_cancel_requested(&self, thread_id: &ThreadId) -> Result<bool, RunRepositoryError> {
        self.inner.is_cancel_requested(thread_id).await
    }

    async fn bump_attempt(&self, run_id: &RunId) -> Result<u32, RunRepositoryError> {
        self.inner.bump_attempt(run_id).await
    }

    async fn record_resume(
        &self,
        run_id: &RunId,
        responses: Vec<ParleyResponse>,
    ) -> Result<u32, RunRepositoryError> {
        self.inner.record_resume(run_id, responses).await
    }

    async fn clear_pending_responses(&self, run_id: &RunId) -> Result<(), RunRepositoryError> {
        self.inner.clear_pending_responses(run_id).await
    }
}

/// A [`RunQueuePort`] double that delegates to an [`InMemoryRunQueue`], counts `ack` and `nack`
/// calls, and (when built with `fail_ack`) fails every `ack` with a backend error.
struct AckNackQueue {
    inner: InMemoryRunQueue,
    fail_ack: bool,
    acks: AtomicUsize,
    nacks: AtomicUsize,
}

impl AckNackQueue {
    fn new(fail_ack: bool) -> Self {
        Self {
            inner: InMemoryRunQueue::new(),
            fail_ack,
            acks: AtomicUsize::new(0),
            nacks: AtomicUsize::new(0),
        }
    }

    fn acks(&self) -> usize {
        self.acks.load(Ordering::SeqCst)
    }

    fn nacks(&self) -> usize {
        self.nacks.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl RunQueuePort for AckNackQueue {
    async fn enqueue(
        &self,
        run: QueuedRun,
    ) -> Result<(), paladin_ports::output::run_queue_port::QueueError> {
        self.inner.enqueue(run).await
    }

    async fn dequeue(
        &self,
        lease: Duration,
    ) -> Result<
        Option<paladin_ports::output::run_queue_port::LeasedRun>,
        paladin_ports::output::run_queue_port::QueueError,
    > {
        self.inner.dequeue(lease).await
    }

    async fn extend_lease(
        &self,
        token: &paladin_ports::output::run_queue_port::LeaseToken,
        lease: Duration,
    ) -> Result<(), paladin_ports::output::run_queue_port::QueueError> {
        self.inner.extend_lease(token, lease).await
    }

    async fn ack(
        &self,
        token: &paladin_ports::output::run_queue_port::LeaseToken,
    ) -> Result<(), paladin_ports::output::run_queue_port::QueueError> {
        self.acks.fetch_add(1, Ordering::SeqCst);
        if self.fail_ack {
            return Err(paladin_ports::output::run_queue_port::QueueError::Backend {
                message: "injected ack failure".to_string(),
            });
        }
        self.inner.ack(token).await
    }

    async fn nack(
        &self,
        token: &paladin_ports::output::run_queue_port::LeaseToken,
        requeue_delay: Duration,
    ) -> Result<(), paladin_ports::output::run_queue_port::QueueError> {
        self.nacks.fetch_add(1, Ordering::SeqCst);
        self.inner.nack(token, requeue_delay).await
    }

    async fn depth(&self) -> Result<u64, paladin_ports::output::run_queue_port::QueueError> {
        self.inner.depth().await
    }
}

/// Submit a fresh agent run over `repository`/`queue`, bind and subscribe the bus the way
/// [`agent_kind_run_emits_exactly_one_terminal_event`] does, drive one `run_once`, and return the
/// `run_once` result with the run id and every event the bus buffered.
async fn drive_agent_run_collecting_events(
    pool: &RunWorkerPool<InMemoryWaypointStore>,
    bus: &Arc<super::events::RunEventBus>,
    repository: &Arc<dyn RunRepositoryPort>,
    queue: &Arc<dyn RunQueuePort>,
) -> (
    Result<bool, super::worker::WorkerError>,
    RunId,
    Vec<paladin_core::platform::container::run::RunStreamEvent>,
) {
    let (run_id, thread_id) = submit(repository, queue, "code-agent").await;
    bus.bind(thread_id.clone(), run_id.clone()).await;
    let mut rx = bus.subscribe(&run_id).await.expect("bound");
    let result = pool.run_once().await;
    let events = drain_events(&mut rx);
    (result, run_id, events)
}

/// 45-REVIEW WR-04 (D-14, P-13-1), FIXES-07 (D-02): a completed agent run whose atomic terminal
/// write (status and output together) fails publishes NO terminal event -- the row is still
/// `running` and the message is redelivered -- and the worker nacks instead of propagating the
/// repository error.
#[tokio::test]
async fn agent_completion_whose_terminal_write_fails_emits_no_terminal_event_and_nacks() {
    let repository = Arc::new(FailingWriteRepository::new(FailAt::Terminal(
        RunStatus::Completed,
    )));
    let repo_port: Arc<dyn RunRepositoryPort> = repository.clone();
    let queue = Arc::new(AckNackQueue::new(false));
    let queue_port: Arc<dyn RunQueuePort> = queue.clone();
    let (pool, bus) = agent_pool_over(
        Arc::new(AlwaysSucceedsPaladinPort),
        repo_port.clone(),
        queue_port.clone(),
    );

    let (result, run_id, events) =
        drive_agent_run_collecting_events(&pool, &bus, &repo_port, &queue_port).await;

    assert!(
        matches!(result, Ok(true)),
        "a failed terminal write nacks and returns Ok(true), got {result:?}"
    );
    assert_eq!(terminal_count(&events), 0, "got {events:?}");
    assert_eq!((queue.acks(), queue.nacks()), (0, 1), "nack, never ack");
    let run = repo_port.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Running, "the row never committed");
}

/// 45-REVIEW WR-04 (D-14, P-13-1): a completed run whose `ack` fails publishes no terminal
/// event, and `run_once` returns the queue error (a nack on the same lease after a failed ack is
/// not meaningful).
#[tokio::test]
async fn agent_completion_whose_ack_fails_emits_no_terminal_event() {
    let repo_port: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue = Arc::new(AckNackQueue::new(true));
    let queue_port: Arc<dyn RunQueuePort> = queue.clone();
    let (pool, bus) = agent_pool_over(
        Arc::new(AlwaysSucceedsPaladinPort),
        repo_port.clone(),
        queue_port.clone(),
    );

    let (result, _run_id, events) =
        drive_agent_run_collecting_events(&pool, &bus, &repo_port, &queue_port).await;

    assert!(
        result.is_err(),
        "the queue error propagates, got {result:?}"
    );
    assert_eq!(terminal_count(&events), 0, "got {events:?}");
    assert_eq!(queue.nacks(), 0, "no nack after a failed ack");
}

/// 45-REVIEW WR-04 (D-14, P-13-1): a failed agent run whose `persist_failure` write fails
/// publishes no `Failed` terminal event (no `error`), and the message is nacked.
#[tokio::test]
async fn agent_failure_whose_persist_fails_emits_no_terminal_event_and_nacks() {
    let repository = Arc::new(FailingWriteRepository::new(FailAt::Terminal(
        RunStatus::Failed,
    )));
    let repo_port: Arc<dyn RunRepositoryPort> = repository.clone();
    let queue = Arc::new(AckNackQueue::new(false));
    let queue_port: Arc<dyn RunQueuePort> = queue.clone();
    let (pool, bus) = agent_pool_over(
        Arc::new(AlwaysFailsPaladinPort),
        repo_port.clone(),
        queue_port.clone(),
    );

    let (result, _run_id, events) =
        drive_agent_run_collecting_events(&pool, &bus, &repo_port, &queue_port).await;

    assert!(
        matches!(result, Ok(true)),
        "a failed persist nacks and returns Ok(true), got {result:?}"
    );
    assert_eq!(terminal_count(&events), 0, "got {events:?}");
    assert!(
        !events.iter().any(|e| e.kind == RunStreamEventKind::Error),
        "no error event for an uncommitted failure, got {events:?}"
    );
    assert_eq!((queue.acks(), queue.nacks()), (0, 1), "nack, never ack");
}

// --- 51-15 (G-1, D-11): the single-agent NodeFinished carries the call's effort ---

/// Like [`agent_pool`], but with the persisted trace store wired in and no
/// event bus -- the `agent_kind_run_streams_done_live` setup minus the live
/// stream, for the tests that read the persisted `run_traces` rows.
#[allow(clippy::type_complexity)]
fn agent_pool_with_traces(
    port: Arc<dyn PaladinPort>,
    resolver: Arc<dyn AssistantResolver>,
) -> (
    RunWorkerPool<InMemoryWaypointStore>,
    Arc<dyn RunRepositoryPort>,
    Arc<dyn RunQueuePort>,
    Arc<InMemoryRunTraceStore>,
) {
    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let traces = Arc::new(InMemoryRunTraceStore::new());
    let pool = RunWorkerPool::new(
        engine,
        store,
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    )
    .with_paladin_port(port)
    .with_trace_config(crate::config::trace::TraceConfig {
        log_sink: false,
        persist: true,
        ..crate::config::trace::TraceConfig::default()
    })
    .with_run_trace_port(traces.clone());
    (pool, repository, queue, traces)
}

/// A [`PaladinPort`] that succeeds with a fixed `run_metadata`, standing in
/// for an adapter that stamped (or did not stamp) the `paladin.reasoning_*`
/// keys on the call's result.
struct ReasoningStampingPaladinPort {
    run_metadata: std::collections::BTreeMap<String, String>,
}

#[async_trait]
impl PaladinPort for ReasoningStampingPaladinPort {
    async fn execute(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinResult, PaladinError> {
        Ok(PaladinResult {
            output: "agent completed".to_string(),
            usage: TokenUsage::new(11, 7),
            run_metadata: self.run_metadata.clone(),
            ..Default::default()
        })
    }

    async fn execute_stream(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinStream, PaladinError> {
        unreachable!("this test never calls execute_stream")
    }

    fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
        Ok(())
    }
}

/// Poll the persisted trace of `thread_id` (up to 2 s) until the terminal
/// `RunFinished` row lands, then return every row.
async fn read_agent_trace(
    traces: &InMemoryRunTraceStore,
    thread_id: &ThreadId,
) -> Vec<paladin_core::platform::container::trace::TraceRecord> {
    let mut rows = Vec::new();
    for _ in 0..100 {
        rows = traces.read(thread_id, 0, 100).await.unwrap();
        if rows
            .iter()
            .any(|r| matches!(r.event, TraceEvent::RunFinished { .. }))
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    rows
}

/// The `(reasoning_requested, reasoning_effective)` pair of the one
/// persisted `NodeFinished` row, with the row's outcome.
fn node_finished_reasoning(
    rows: &[paladin_core::platform::container::trace::TraceRecord],
) -> (
    paladin_core::platform::container::waypoint::NodeOutcomeKind,
    Option<String>,
    Option<String>,
) {
    let mut finished = rows.iter().filter_map(|r| match &r.event {
        TraceEvent::NodeFinished {
            outcome,
            reasoning_requested,
            reasoning_effective,
            ..
        } => Some((
            outcome.clone(),
            reasoning_requested.clone(),
            reasoning_effective.clone(),
        )),
        _ => None,
    });
    let one = finished
        .next()
        .expect("an agent run persists one NodeFinished row");
    assert!(finished.next().is_none(), "exactly one NodeFinished row");
    one
}

/// Build a `run_metadata` map from `(key, value)` pairs.
fn metadata(pairs: &[(&str, &str)]) -> std::collections::BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

/// REASON-05, D-11 (G-1): a single-agent run's persisted `NodeFinished`
/// carries `reasoning_requested` / `reasoning_effective` copied byte for byte
/// from the call's own `run_metadata` -- a substituted pair (`xhigh`/`high`),
/// an equal pair (`high`/`high`, never merged) and the `Budget` spelling
/// (`budget:2048`, never parsed) -- and the trace is still the four gapless
/// rows `RunStarted`, `NodeStarted`, `NodeFinished`, `RunFinished`.
#[tokio::test]
async fn agent_run_node_finished_carries_the_calls_own_reasoning_metadata() {
    use paladin_core::platform::container::reasoning::{
        REASONING_EFFECTIVE_METADATA_KEY, REASONING_REQUESTED_METADATA_KEY,
    };

    for (requested, effective) in [
        ("xhigh", "high"),
        ("high", "high"),
        ("budget:2048", "budget:2048"),
    ] {
        let port = Arc::new(ReasoningStampingPaladinPort {
            run_metadata: metadata(&[
                (REASONING_REQUESTED_METADATA_KEY, requested),
                (REASONING_EFFECTIVE_METADATA_KEY, effective),
            ]),
        });
        let (worker, repository, queue, traces) =
            agent_pool_with_traces(port, Arc::new(AgentOnlyResolver));
        let (run_id, thread_id) = submit(&repository, &queue, "code-agent").await;

        assert!(worker.run_once().await.unwrap());
        let run = repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Completed);

        let rows = read_agent_trace(&traces, &thread_id).await;
        let (_, got_requested, got_effective) = node_finished_reasoning(&rows);
        assert_eq!(got_requested.as_deref(), Some(requested), "requested");
        assert_eq!(got_effective.as_deref(), Some(effective), "effective");

        let seqs: Vec<u64> = rows.iter().map(|r| r.seq).collect();
        assert_eq!(seqs, vec![1, 2, 3, 4], "the trace stays gapless");
        assert!(matches!(rows[0].event, TraceEvent::RunStarted { .. }));
        assert!(matches!(rows[1].event, TraceEvent::NodeStarted { .. }));
        assert!(matches!(rows[2].event, TraceEvent::NodeFinished { .. }));
        assert!(matches!(rows[3].event, TraceEvent::RunFinished { .. }));
    }
}

/// An [`AssistantResolver`] identical to [`AgentOnlyResolver`] except that the
/// agent it wraps CONFIGURES `reasoning_effort: High` and `reasoning_fallback:
/// NearestLower` -- the fixture proving the single-agent trace never reads
/// configuration (D-11, REASON-05 transparency).
struct ConfiguredEffortAgentResolver;

#[async_trait]
impl AssistantResolver for ConfiguredEffortAgentResolver {
    async fn resolve(
        &self,
        assistant_id: &str,
        version: Option<u32>,
    ) -> Result<super::resolver::ResolvedAssistant, super::resolver::ResolveError> {
        use paladin_core::base::entity::Entity;
        use paladin_core::platform::container::paladin::PaladinData;
        use paladin_core::platform::container::reasoning::{ReasoningEffort, ReasoningFallback};

        let data = PaladinData {
            reasoning_effort: Some(ReasoningEffort::High),
            reasoning_fallback: Some(ReasoningFallback::NearestLower),
            ..PaladinData::default()
        };
        Ok(super::resolver::ResolvedAssistant {
            reference: AssistantRef {
                assistant_id: assistant_id.to_string(),
                version: version.unwrap_or(1),
            },
            runnable: super::resolver::Runnable::Agent(Arc::new(Entity::new(
                data,
                Some(assistant_id.to_string()),
            ))),
            allowed_roles: vec![],
            source: paladin_core::platform::container::assistant::AssistantSource::Code,
        })
    }
}

/// REASON-05 / T-51-44: only the two `paladin.reasoning_*` keys are read. A
/// result holding the requested key and an unrelated `paladin.served_by` key
/// (and no effective key) emits `(Some("high"), None)`.
#[tokio::test]
async fn agent_run_node_finished_reads_only_the_two_reasoning_keys() {
    use paladin_core::platform::container::reasoning::REASONING_REQUESTED_METADATA_KEY;

    let port = Arc::new(ReasoningStampingPaladinPort {
        run_metadata: metadata(&[
            (REASONING_REQUESTED_METADATA_KEY, "high"),
            ("paladin.served_by", "deepseek"),
        ]),
    });
    let (worker, repository, queue, traces) =
        agent_pool_with_traces(port, Arc::new(AgentOnlyResolver));
    let (_run_id, thread_id) = submit(&repository, &queue, "code-agent").await;

    assert!(worker.run_once().await.unwrap());
    let rows = read_agent_trace(&traces, &thread_id).await;
    let (_, requested, effective) = node_finished_reasoning(&rows);
    assert_eq!(requested.as_deref(), Some("high"));
    assert_eq!(effective, None, "no effective key was stamped");
    let json = serde_json::to_string(&rows).unwrap();
    assert!(
        !json.contains("deepseek"),
        "an unrelated paladin.* key must never reach the trace: {json}"
    );
}

/// REASON-05 / T-51-43: the trace shows what the CALL reported, never what the
/// agent is configured with. A configured-but-unstamped agent emits `(None, None)`.
#[tokio::test]
async fn agent_run_node_finished_never_reads_the_agents_configured_effort() {
    let (worker, repository, queue, traces) = agent_pool_with_traces(
        Arc::new(AlwaysSucceedsPaladinPort),
        Arc::new(ConfiguredEffortAgentResolver),
    );
    let (_run_id, thread_id) = submit(&repository, &queue, "code-agent").await;

    assert!(worker.run_once().await.unwrap());
    let rows = read_agent_trace(&traces, &thread_id).await;
    let (_, requested, effective) = node_finished_reasoning(&rows);
    assert_eq!(requested, None);
    assert_eq!(effective, None);
}

/// D-11: a failed attempt carries no effort (as `cost` is `None`), and the
/// failure text reaches no persisted trace row (T-51-44).
#[tokio::test]
async fn failed_agent_run_node_finished_carries_no_reasoning() {
    use paladin_core::platform::container::waypoint::NodeOutcomeKind;

    let (worker, repository, queue, traces) = agent_pool_with_traces(
        Arc::new(AlwaysFailsPaladinPort),
        Arc::new(AgentOnlyResolver),
    );
    let (_run_id, thread_id) = submit(&repository, &queue, "code-agent").await;

    assert!(worker.run_once().await.unwrap());
    let rows = read_agent_trace(&traces, &thread_id).await;
    let (outcome, requested, effective) = node_finished_reasoning(&rows);
    assert_eq!(outcome, NodeOutcomeKind::Failed);
    assert_eq!(requested, None);
    assert_eq!(effective, None);
    for row in &rows {
        let json = serde_json::to_string(row).unwrap();
        assert!(
            !json.contains(AGENT_FAILURE_TEXT),
            "the failure text must reach no trace row: {json}"
        );
    }
}

// --- 57-13 (45-REVIEW WR-06): a failed agent run reports the spend it incurred ---

/// A [`PaladinPort`] standing in for a multi-loop agent whose first call was billed and
/// whose second loop then failed: it records the first call into the active
/// `ATTEMPT_SPEND` scope exactly as `PaladinExecutionService` does at every fold, then
/// returns an error that carries no figures.
struct SpendsThenFailsPaladinPort {
    usage: TokenUsage,
    cost: paladin_core::platform::container::cost::Cost,
}

#[async_trait]
impl PaladinPort for SpendsThenFailsPaladinPort {
    async fn execute(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinResult, PaladinError> {
        paladin_ports::output::spend_scope::record_incurred_spend(&self.usage, Some(&self.cost));
        Err(PaladinError::ExecutionError("second call failed".into()))
    }

    async fn execute_stream(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinStream, PaladinError> {
        unreachable!("this test never calls execute_stream")
    }

    fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
        Ok(())
    }
}

/// The `(usage, cost)` of the one persisted `NodeFinished` row and of the `RunFinished`
/// row (with its status) of an agent run's trace.
#[allow(clippy::type_complexity)]
fn failed_run_figures(
    rows: &[paladin_core::platform::container::trace::TraceRecord],
) -> (
    (
        TokenUsage,
        Option<paladin_core::platform::container::cost::Cost>,
    ),
    (
        RunFinishStatus,
        TokenUsage,
        Option<paladin_core::platform::container::cost::Cost>,
    ),
) {
    let node = rows
        .iter()
        .find_map(|r| match &r.event {
            TraceEvent::NodeFinished { usage, cost, .. } => Some((usage.clone(), cost.clone())),
            _ => None,
        })
        .expect("an agent run persists a NodeFinished row");
    let run = rows
        .iter()
        .find_map(|r| match &r.event {
            TraceEvent::RunFinished {
                status,
                usage,
                cost,
                ..
            } => Some((*status, usage.clone(), cost.clone())),
            _ => None,
        })
        .expect("an agent run persists a RunFinished row");
    (node, run)
}

/// 45-REVIEW WR-06: a loop that was billed for a call and then failed reports exactly that
/// usage and cost on its `NodeFinished` and, folded through the dispatcher, on `RunFinished`
/// and the persisted trace -- not zero and `None`.
#[tokio::test]
async fn failed_agent_run_reports_the_spend_it_incurred_before_failing() {
    use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    use paladin_core::platform::container::waypoint::NodeOutcomeKind;

    let usd = CurrencyCode::new("USD").expect("USD is valid");
    let port = Arc::new(SpendsThenFailsPaladinPort {
        usage: TokenUsage::new(1_000, 2_000),
        cost: Cost::new(22_500_000, usd.clone()),
    });
    let (worker, repository, queue, traces) =
        agent_pool_with_traces(port, Arc::new(AgentOnlyResolver));
    let (_run_id, thread_id) = submit(&repository, &queue, "code-agent").await;

    assert!(worker.run_once().await.unwrap());
    let rows = read_agent_trace(&traces, &thread_id).await;
    let (outcome, _, _) = node_finished_reasoning(&rows);
    assert_eq!(outcome, NodeOutcomeKind::Failed);
    let ((node_usage, node_cost), (status, run_usage, run_cost)) = failed_run_figures(&rows);
    let expected_cost = Some(Cost::new(22_500_000, usd));
    assert_eq!(
        node_usage,
        TokenUsage::new(1_000, 2_000),
        "the failed NodeFinished carries the usage billed before the failure"
    );
    assert_eq!(node_cost, expected_cost, "and the cost billed before it");
    assert_eq!(status, RunFinishStatus::Failed);
    assert_eq!(run_usage, TokenUsage::new(1_000, 2_000));
    assert_eq!(run_cost, expected_cost);
}

/// 45-REVIEW WR-06 guard: a first-call failure that billed nothing still reports zero usage
/// and no cost -- the scope is read, not invented.
#[tokio::test]
async fn failed_agent_run_with_no_billed_call_reports_zero_spend() {
    let (worker, repository, queue, traces) = agent_pool_with_traces(
        Arc::new(AlwaysFailsPaladinPort),
        Arc::new(AgentOnlyResolver),
    );
    let (_run_id, thread_id) = submit(&repository, &queue, "code-agent").await;

    assert!(worker.run_once().await.unwrap());
    let rows = read_agent_trace(&traces, &thread_id).await;
    let ((node_usage, node_cost), (status, run_usage, run_cost)) = failed_run_figures(&rows);
    assert_eq!(node_usage, TokenUsage::default());
    assert_eq!(node_cost, None);
    assert_eq!(status, RunFinishStatus::Failed);
    assert_eq!(run_usage, TokenUsage::default());
    assert_eq!(run_cost, None);
}

/// Drain every event currently buffered on `rx`.
fn drain_events(
    rx: &mut tokio::sync::broadcast::Receiver<
        paladin_core::platform::container::run::RunStreamEvent,
    >,
) -> Vec<paladin_core::platform::container::run::RunStreamEvent> {
    let mut events = Vec::new();
    while let Ok(event) = rx.try_recv() {
        events.push(event);
    }
    events
}

fn terminal_count(events: &[paladin_core::platform::container::run::RunStreamEvent]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e.kind, RunStreamEventKind::Done | RunStreamEventKind::Error))
        .count()
}

/// 45-REVIEW WR-05 (D-14, T-57-17): [`bounded_run_error`] redacts secret
/// shapes BEFORE it bounds the length (`security.instructions.md`:
/// truncating first can slice a secret across the budget boundary and leak
/// its tail), and leaves plain short text untouched.
#[test]
fn bounded_run_error_redacts_before_bounding() {
    // A bare provider-key shape is redacted.
    let redacted = bounded_run_error("boom: sk-agent-secret-marker");
    assert!(
        !redacted.contains("sk-agent-secret-marker"),
        "got {redacted:?}"
    );
    assert!(redacted.starts_with("boom:"), "got {redacted:?}");

    // A long body ending in a bearer token is bounded AND the token is gone.
    let long = format!("{} Bearer abcdef0123456789", "x".repeat(5_000));
    let bounded = bounded_run_error(&long);
    assert!(
        !bounded.contains("abcdef0123456789"),
        "the trailing bearer token must not survive, got a {}-char string",
        bounded.chars().count()
    );
    assert!(
        bounded.chars().count() <= RUN_ERROR_CHAR_BUDGET + 64,
        "bounded to the budget plus the elision marker, got {} chars",
        bounded.chars().count()
    );

    // A secret straddling the budget boundary is not partially present:
    // redaction runs first, so no fragment of the key survives truncation.
    let straddle = format!(
        "{}sk-straddle-secret-abcdefghij tail",
        "y".repeat(RUN_ERROR_CHAR_BUDGET - 6)
    );
    let bounded = bounded_run_error(&straddle);
    assert!(
        !bounded.contains("straddle-secret") && !bounded.contains("abcdefghij"),
        "no fragment of a boundary-straddling secret may remain, got {} chars",
        bounded.chars().count()
    );

    // Plain short text round-trips unchanged.
    assert_eq!(
        bounded_run_error("Execution error: provider returned 503"),
        "Execution error: provider returned 503"
    );
}

/// D-15, T-45-08, T-45-10: every agent run ends with EXACTLY ONE terminal
/// wire event. A failure is one `error` (status `failed`, `message: null`,
/// exactly like a graph run's engine-emitted failure) -- never an `error`
/// plus a second publish, and never a `done`; a success is one `done`. The
/// failure text stays behind the tenant-scoped `GET /runs/{id}`.
#[tokio::test]
async fn agent_kind_run_emits_exactly_one_terminal_event() {
    // --- failure ---
    let (pool, repository, queue, bus) = agent_pool(Arc::new(AlwaysFailsPaladinPort), None);
    let (run_id, thread_id) = submit(&repository, &queue, "code-agent").await;
    bus.bind(thread_id.clone(), run_id.clone()).await;
    let mut rx = bus.subscribe(&run_id).await.expect("bound");

    assert!(pool.run_once().await.unwrap());
    let events = drain_events(&mut rx);
    assert_eq!(terminal_count(&events), 1, "got {events:?}");
    let terminal = events.last().expect("at least the terminal event");
    assert_eq!(terminal.kind, RunStreamEventKind::Error);
    assert_eq!(terminal.mode, RunStreamMode::Live);
    assert_eq!(terminal.payload["status"], "failed");
    assert!(
        terminal.payload["message"].is_null(),
        "the wire error carries no failure text (message: null)"
    );
    assert!(
        !events
            .iter()
            .any(|e| e.payload.to_string().contains("sk-agent-secret-marker")),
        "the failure text must never reach any wire event"
    );
    assert!(
        !events.iter().any(|e| e.kind == RunStreamEventKind::Done),
        "a failed agent run never emits done"
    );
    let failed = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(failed.status, RunStatus::Failed);
    // 45-REVIEW WR-05 (D-14): the stored error is redacted before it is
    // bounded and persisted, so the provider-secret marker never reaches
    // `GET /runs/{id}` -- while the non-secret prefix stays diagnosable.
    let stored_error = failed
        .error
        .as_deref()
        .expect("a failed run stores its error");
    assert!(
        stored_error.starts_with("Execution error: llm exploded:"),
        "the diagnosable prefix survives redaction, got {stored_error:?}"
    );
    assert!(
        !stored_error.contains("sk-agent-secret-marker"),
        "the stored run error must not carry the secret-shaped marker, got {stored_error:?}"
    );

    // --- success ---
    let (pool, repository, queue, bus) = agent_pool(Arc::new(AlwaysSucceedsPaladinPort), None);
    let (run_id, thread_id) = submit(&repository, &queue, "code-agent").await;
    bus.bind(thread_id.clone(), run_id.clone()).await;
    let mut rx = bus.subscribe(&run_id).await.expect("bound");

    assert!(pool.run_once().await.unwrap());
    let events = drain_events(&mut rx);
    assert_eq!(terminal_count(&events), 1, "got {events:?}");
    assert_eq!(
        events.last().map(|e| e.kind),
        Some(RunStreamEventKind::Done),
        "a successful agent run ends with one done"
    );
}

/// PLAT-08, D-15: a failing agent run subscribed to `failed` enqueues
/// exactly one `Pending` `failed` delivery, after its status write and ack.
#[tokio::test]
async fn agent_kind_run_failure_enqueues_a_failed_delivery() {
    let deliveries: Arc<dyn WebhookDeliveryRepositoryPort> =
        Arc::new(InMemoryWebhookDeliveryRepository::new());
    let (pool, repository, queue, _bus) = agent_pool(
        Arc::new(AlwaysFailsPaladinPort),
        Some(Arc::clone(&deliveries)),
    );
    let webhook = WebhookSpec {
        url: "https://example.com/hook".to_string(),
        secret: None,
        events: vec![RunEventKind::Failed],
    };
    let (run_id, _thread_id) =
        submit_with_webhook(&repository, &queue, "code-agent", webhook).await;

    assert!(pool.run_once().await.unwrap());
    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Failed);

    let page = deliveries.list_for_run(&run_id, 10, None).await.unwrap();
    assert_eq!(page.items.len(), 1, "exactly one delivery must be enqueued");
    let delivery = &page.items[0];
    assert!(matches!(delivery.event, RunEventKind::Failed));
    assert!(matches!(
        delivery.status,
        paladin_core::platform::container::webhook::WebhookDeliveryStatus::Pending
    ));
    let payload: serde_json::Value = serde_json::from_str(&delivery.payload).unwrap();
    assert_eq!(payload["status"], "failed");
    assert_eq!(payload["event"], "failed");
    assert!(
        !delivery.payload.contains("sk-agent-secret-marker"),
        "the failure text never rides in the webhook payload"
    );
}

/// P2 (T-45-11): a delivery-repository error on the FAILURE path is logged
/// and never changes the run's `Failed` status, nor leaves the bus bound.
#[tokio::test]
async fn failed_delivery_enqueue_error_never_changes_the_failed_status() {
    let deliveries: Arc<dyn WebhookDeliveryRepositoryPort> = Arc::new(AlwaysErrorWebhookDeliveries);
    let (pool, repository, queue, bus) =
        agent_pool(Arc::new(AlwaysFailsPaladinPort), Some(deliveries));
    let webhook = WebhookSpec {
        url: "https://example.com/hook".to_string(),
        secret: None,
        events: vec![RunEventKind::Failed],
    };
    let (run_id, _thread_id) =
        submit_with_webhook(&repository, &queue, "code-agent", webhook).await;

    assert!(pool.run_once().await.unwrap());
    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(
        run.status,
        RunStatus::Failed,
        "a webhook delivery repository error must never change the run's own status"
    );
    assert!(
        bus.subscribe(&run_id).await.is_none(),
        "the channel must be unbound once the run returns"
    );
}

// --- 28-06: per-run trace composition (Task 1) --------------------------

/// Build a `RunWorkerPool` over a fresh `InMemoryWaypointStore`/repository/
/// queue, wired with an `engine_factory` (required for per-run trace
/// composition, D-24's own documented limitation) and the given
/// `trace_config`/`event_bus`. Returns the pool plus the pieces a test
/// needs to submit a run and inspect its outcome.
#[allow(clippy::type_complexity)]
fn build_traced_pool(
    trace_config: crate::config::trace::TraceConfig,
    event_bus: Option<Arc<super::events::RunEventBus>>,
) -> (
    RunWorkerPool<InMemoryWaypointStore>,
    Arc<dyn RunRepositoryPort>,
    Arc<dyn RunQueuePort>,
    Arc<InMemoryWaypointStore>,
    Vec<Arc<AtomicUsize>>,
) {
    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let (graph, counters) = build_chain_graph(2, Duration::ZERO);
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("chain", graph));
    let base_engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));

    let factory_store = store.clone();
    let engine_factory: Arc<
        dyn Fn(tokio_util::sync::CancellationToken) -> WarEngine<InMemoryWaypointStore>
            + Send
            + Sync,
    > = Arc::new(move |token| {
        WarEngine::new(Arc::new(UnusedPaladinPort), factory_store.clone())
            .with_cancellation_token(token)
    });

    let mut pool = RunWorkerPool::new(
        base_engine,
        store.clone(),
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    )
    .with_engine_factory(engine_factory)
    .with_trace_config(trace_config);
    if let Some(bus) = event_bus {
        pool = pool.with_event_bus(bus);
    }

    (pool, repository, queue, store, counters)
}

/// Behavior (Task 1): with `trace.log_sink` on and an event bus present,
/// the run's bus sink is live -- proving the worker attached a composite
/// (or, at minimum, a sink that still forwards to the bus alongside the
/// log sink `build_run_sink`'s own unit tests already prove is fanned into
/// the same composite when both are configured). With `trace.log_sink`
/// off, the run still completes and the bus sink alone still works. With
/// neither configured, the run completes using the engine's own untraced
/// path (no sink attached at all).
#[tokio::test]
async fn worker_builds_one_composite_per_run() {
    use crate::application::services::run::events::RunEventBus;
    use crate::config::trace::TraceConfig;

    // --- Both `log_sink` and the event bus configured: the bus sink must
    // still receive every record, proving it is part of whatever sink
    // `build_run_sink` assembled (its own unit tests prove that assembly
    // is a `CompositeSink` of both when both are configured).
    let bus = Arc::new(RunEventBus::new());
    let (pool, repository, queue, _store, _counters) = build_traced_pool(
        TraceConfig {
            log_sink: true,
            ..TraceConfig::default()
        },
        Some(bus.clone()),
    );
    let (run_id, thread_id) = submit(&repository, &queue, "chain").await;
    // Pre-bind so a subscriber can attach before `run_once`'s own `bind`
    // call re-affirms the SAME channel (`bind` is idempotent -- see
    // `RunEventBus::bind`'s own doc comment).
    bus.bind(thread_id.clone(), run_id.clone()).await;
    let mut rx = bus
        .subscribe(&run_id)
        .await
        .expect("the channel exists once bound");

    assert!(pool.run_once().await.unwrap());
    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Completed);

    let mut saw_any_event = false;
    while let Ok(event) = rx.try_recv() {
        let _ = event;
        saw_any_event = true;
    }
    assert!(
        saw_any_event,
        "the bus sink must have received at least one record through whatever sink \
         build_run_sink assembled for this run"
    );

    // --- `trace.log_sink` off, bus still present: the bus-only path still
    // works (build_run_sink returns the bus sink alone, unwrapped).
    let bus2 = Arc::new(RunEventBus::new());
    let (pool2, repository2, queue2, _store2, _counters2) = build_traced_pool(
        TraceConfig {
            log_sink: false,
            ..TraceConfig::default()
        },
        Some(bus2.clone()),
    );
    let (run_id2, thread_id2) = submit(&repository2, &queue2, "chain").await;
    bus2.bind(thread_id2.clone(), run_id2.clone()).await;
    let mut rx2 = bus2
        .subscribe(&run_id2)
        .await
        .expect("the channel exists once bound");
    assert!(pool2.run_once().await.unwrap());
    let run2 = repository2.get(&run_id2).await.unwrap().unwrap();
    assert_eq!(run2.status, RunStatus::Completed);
    assert!(
        rx2.try_recv().is_ok(),
        "the bus sink alone (log_sink off) must still receive records"
    );

    // --- Neither configured: the run still completes -- the engine's own
    // untraced path (no `TraceSink` attached at all) never affects
    // correctness.
    let (pool3, repository3, queue3, _store3, _counters3) = build_traced_pool(
        TraceConfig {
            log_sink: false,
            ..TraceConfig::default()
        },
        None,
    );
    let (run_id3, _thread_id3) = submit(&repository3, &queue3, "chain").await;
    assert!(pool3.run_once().await.unwrap());
    let run3 = repository3.get(&run_id3).await.unwrap().unwrap();
    assert_eq!(run3.status, RunStatus::Completed);
}

/// Behavior (Task 1, prohibition): enabling any sink combination MUST NOT
/// change a run's outcome or its final executed node count -- the same
/// fixture graph, dispatched once with sinks fully off and once with both
/// `trace.log_sink` and an event bus on, must reach the SAME terminal
/// status and each of its two chain nodes must have executed EXACTLY once
/// either way.
#[tokio::test]
async fn worker_run_result_is_identical_with_and_without_sinks() {
    use crate::application::services::run::events::RunEventBus;
    use crate::config::trace::TraceConfig;

    // Sinks fully off.
    let (pool_off, repository_off, queue_off, _store_off, counters_off) = build_traced_pool(
        TraceConfig {
            log_sink: false,
            ..TraceConfig::default()
        },
        None,
    );
    let (run_id_off, _thread_id_off) = submit(&repository_off, &queue_off, "chain").await;
    assert!(pool_off.run_once().await.unwrap());
    let run_off = repository_off.get(&run_id_off).await.unwrap().unwrap();

    // Both sinks on.
    let bus = Arc::new(RunEventBus::new());
    let (pool_on, repository_on, queue_on, _store_on, counters_on) = build_traced_pool(
        TraceConfig {
            log_sink: true,
            ..TraceConfig::default()
        },
        Some(bus),
    );
    let (run_id_on, _thread_id_on) = submit(&repository_on, &queue_on, "chain").await;
    assert!(pool_on.run_once().await.unwrap());
    let run_on = repository_on.get(&run_id_on).await.unwrap().unwrap();

    assert_eq!(
        run_off.status, run_on.status,
        "the run's terminal status must be identical with and without sinks"
    );
    assert_eq!(run_off.status, RunStatus::Completed);

    assert_eq!(
        counters_off.len(),
        counters_on.len(),
        "the same fixture graph must have the same node count either way"
    );
    for (off, on) in counters_off.iter().zip(counters_on.iter()) {
        assert_eq!(
            off.load(Ordering::SeqCst),
            on.load(Ordering::SeqCst),
            "each node's own execution count must be identical with and without sinks"
        );
        assert_eq!(
            off.load(Ordering::SeqCst),
            1,
            "each of this chain's two nodes must execute exactly once"
        );
    }
}

// --- 41-07 (D-18, C6): allowance warnings on the run's own stream -------

mod allowance_warnings {
    use super::*;

    use paladin_core::platform::container::allowance::{
        AllowanceLimitKind, AllowanceScopeKind, AllowanceWarning, NoticeOutcome, NoticeRecord,
    };
    use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    use paladin_core::platform::container::heartbeat::HeartbeatHandle;
    use paladin_core::platform::container::run_scope::RunScope;
    use paladin_core::platform::container::trace::TraceRecord;
    use paladin_ports::output::treasury_ledger_port::TreasuryLedgerError;
    use paladin_ports::output::treasury_notice_port::TreasuryNoticePort;
    use paladin_storage::treasury::in_memory::InMemoryTreasuryLedger;

    use crate::config::trace::TraceConfig;

    fn persisting_config() -> TraceConfig {
        TraceConfig {
            log_sink: false,
            persist: true,
            ..TraceConfig::default()
        }
    }

    fn notice_for(run_id: &RunId) -> NoticeRecord {
        use chrono::TimeZone;
        let usd = CurrencyCode::new("USD").unwrap();
        NoticeRecord {
            notice_id: format!("notice-{run_id}"),
            tenant_id: "acme".to_string(),
            api_key_id: Some("svc-a".to_string()),
            warning: AllowanceWarning {
                scope_kind: AllowanceScopeKind::ApiKey,
                limit_kind: AllowanceLimitKind::Window,
                balance: Cost::new(20_500_000_000, usd.clone()),
                ceiling: Cost::new(25_000_000_000, usd),
                window_start: chrono::Utc.with_ymd_and_hms(2026, 10, 2, 0, 0, 0).single(),
                window_end: chrono::Utc.with_ymd_and_hms(2026, 10, 3, 0, 0, 0).single(),
                warn_at: 80,
            },
            run_id: Some(run_id.clone()),
            recorded_at: chrono::Utc::now(),
            kind: Default::default(),
        }
    }

    /// Seed `notices` with one row naming `run_id` as its admitting run.
    async fn seed(notices: &InMemoryTreasuryLedger, run_id: &RunId) {
        let outcome = notices.record(&notice_for(run_id)).await.unwrap();
        assert_eq!(outcome, NoticeOutcome::Recorded);
    }

    /// Poll the persisted trace until the terminal row lands (the persisting sink drains on
    /// its own schedule), then return every record in `seq` order.
    async fn read_traces(traces: &InMemoryRunTraceStore, thread_id: &ThreadId) -> Vec<TraceRecord> {
        let mut rows = Vec::new();
        for _ in 0..100 {
            rows = traces.read(thread_id, 0, 100).await.unwrap();
            if rows
                .iter()
                .any(|r| matches!(r.event, TraceEvent::RunFinished { .. }))
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        rows
    }

    fn allowance_rows(rows: &[TraceRecord]) -> Vec<&TraceRecord> {
        rows.iter()
            .filter(|r| matches!(r.event, TraceEvent::AllowanceWarning { .. }))
            .collect()
    }

    /// A graph pool with a persisted trace store and, when given, a notice store.
    #[allow(clippy::type_complexity)]
    fn graph_pool(
        notices: Option<Arc<dyn TreasuryNoticePort>>,
    ) -> (
        RunWorkerPool<InMemoryWaypointStore>,
        Arc<dyn RunRepositoryPort>,
        Arc<dyn RunQueuePort>,
        Arc<InMemoryRunTraceStore>,
    ) {
        let traces = Arc::new(InMemoryRunTraceStore::new());
        let (pool, repository, queue, _store, _counters) =
            build_traced_pool(persisting_config(), None);
        let mut pool = pool.with_run_trace_port(traces.clone());
        if let Some(notices) = notices {
            pool = pool.with_treasury_notices(notices);
        }
        (pool, repository, queue, traces)
    }

    #[tokio::test]
    async fn first_dispatch_emits_one_allowance_warning_before_run_started() {
        let notices = Arc::new(InMemoryTreasuryLedger::new());
        let (pool, repository, queue, traces) = graph_pool(Some(notices.clone()));
        let (run_id, thread_id) = submit(&repository, &queue, "chain").await;
        seed(&notices, &run_id).await;

        assert!(pool.run_once().await.unwrap());
        assert_eq!(
            repository.get(&run_id).await.unwrap().unwrap().status,
            RunStatus::Completed
        );

        let rows = read_traces(&traces, &thread_id).await;
        let warnings = allowance_rows(&rows);
        assert_eq!(warnings.len(), 1, "exactly one allowance_warning: {rows:?}");
        assert_eq!(warnings[0].run_id.as_ref(), Some(&run_id));
        let started = rows
            .iter()
            .find(|r| matches!(r.event, TraceEvent::RunStarted { .. }))
            .expect("the run has a RunStarted row");
        assert!(
            warnings[0].seq < started.seq,
            "the warning ({}) must precede RunStarted ({})",
            warnings[0].seq,
            started.seq
        );
        let seqs: Vec<u64> = rows.iter().map(|r| r.seq).collect();
        assert_eq!(
            seqs,
            (1..=rows.len() as u64).collect::<Vec<_>>(),
            "the stream stays gapless: no seq collision"
        );
        // The persisted row carries no tenant id or key name (D-00g).
        let json = serde_json::to_string(warnings[0]).unwrap();
        assert!(!json.contains("acme") && !json.contains("svc-a"), "{json}");
    }

    #[tokio::test]
    async fn running_redelivery_does_not_reemit_the_allowance_warning() {
        let notices = Arc::new(InMemoryTreasuryLedger::new());
        let (pool, repository, queue, traces) = graph_pool(Some(notices.clone()));
        let (run_id, thread_id) = submit(&repository, &queue, "chain").await;
        seed(&notices, &run_id).await;
        // The run was already dispatched once: a redelivery meets `Running`.
        repository
            .update_status(
                &run_id,
                RunStatus::Queued,
                RunStatus::Running,
                chrono::Utc::now(),
            )
            .await
            .unwrap();

        assert!(pool.run_once().await.unwrap());

        let rows = read_traces(&traces, &thread_id).await;
        assert!(!rows.is_empty(), "the redelivered run still traces");
        assert!(allowance_rows(&rows).is_empty(), "{rows:?}");
    }

    #[tokio::test]
    async fn awaiting_input_resume_does_not_reemit_the_allowance_warning() {
        let notices = Arc::new(InMemoryTreasuryLedger::new());
        let (pool, repository, queue, traces) = graph_pool(Some(notices.clone()));
        let (run_id, thread_id) = submit(&repository, &queue, "chain").await;
        seed(&notices, &run_id).await;
        for (from, to) in [
            (RunStatus::Queued, RunStatus::Running),
            (RunStatus::Running, RunStatus::AwaitingInput),
        ] {
            repository
                .update_status(&run_id, from, to, chrono::Utc::now())
                .await
                .unwrap();
        }

        assert!(pool.run_once().await.unwrap());

        let rows = read_traces(&traces, &thread_id).await;
        assert!(!rows.is_empty(), "the resumed run still traces");
        assert!(allowance_rows(&rows).is_empty(), "{rows:?}");
    }

    #[tokio::test]
    async fn pool_without_a_notice_store_emits_no_allowance_warning() {
        // A notice exists for the run, but this pool never had a store attached.
        let notices = Arc::new(InMemoryTreasuryLedger::new());
        let (pool, repository, queue, traces) = graph_pool(None);
        let (run_id, thread_id) = submit(&repository, &queue, "chain").await;
        seed(&notices, &run_id).await;

        assert!(pool.run_once().await.unwrap());
        assert_eq!(
            repository.get(&run_id).await.unwrap().unwrap().status,
            RunStatus::Completed
        );
        let rows = read_traces(&traces, &thread_id).await;
        assert!(!rows.is_empty());
        assert!(allowance_rows(&rows).is_empty(), "{rows:?}");
    }

    /// A notice store whose every read fails.
    struct FailingNotices;

    #[async_trait]
    impl TreasuryNoticePort for FailingNotices {
        async fn record(
            &self,
            _notice: &NoticeRecord,
        ) -> Result<NoticeOutcome, TreasuryLedgerError> {
            Err(TreasuryLedgerError::Backend {
                source: "always fails".into(),
            })
        }

        async fn notices_for_run(
            &self,
            _run_id: &RunId,
        ) -> Result<Vec<NoticeRecord>, TreasuryLedgerError> {
            Err(TreasuryLedgerError::Backend {
                source: "read failed".into(),
            })
        }

        async fn discard(&self, _notice_ids: &[String]) -> Result<(), TreasuryLedgerError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn notice_read_failure_never_fails_the_run() {
        let (pool, repository, queue, traces) = graph_pool(Some(Arc::new(FailingNotices)));
        let (run_id, thread_id) = submit(&repository, &queue, "chain").await;

        assert!(pool.run_once().await.unwrap());
        assert_eq!(
            repository.get(&run_id).await.unwrap().unwrap().status,
            RunStatus::Completed,
            "a notice read failure must never change the run's outcome"
        );
        let rows = read_traces(&traces, &thread_id).await;
        assert!(allowance_rows(&rows).is_empty(), "{rows:?}");
        assert!(
            rows.iter()
                .any(|r| matches!(r.event, TraceEvent::RunStarted { .. })),
            "the run still started"
        );
    }

    /// A [`PaladinPort`] that records whether the `RunScope` it was handed carried allowance
    /// warnings (the worker path must never pass them: the dispatcher emits them once).
    struct ScopeRecordingPort {
        scope_warning_counts: std::sync::Mutex<Vec<usize>>,
    }

    #[async_trait]
    impl PaladinPort for ScopeRecordingPort {
        async fn execute(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinResult, PaladinError> {
            unreachable!("the worker calls execute_scoped")
        }

        async fn execute_scoped(
            &self,
            _paladin: &Paladin,
            _input: &str,
            _heartbeat: &HeartbeatHandle,
            scope: &RunScope,
        ) -> Result<PaladinResult, PaladinError> {
            self.scope_warning_counts
                .lock()
                .unwrap()
                .push(scope.allowance_warnings.len());
            Ok(PaladinResult {
                output: "agent completed".to_string(),
                usage: TokenUsage::new(11, 7),
                ..Default::default()
            })
        }

        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            unreachable!("this test never streams")
        }

        fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn agent_run_first_dispatch_emits_the_allowance_warning_once() {
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let store = Arc::new(InMemoryWaypointStore::new());
        let resolver: Arc<dyn AssistantResolver> = Arc::new(AgentOnlyResolver);
        let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
        let traces = Arc::new(InMemoryRunTraceStore::new());
        let notices = Arc::new(InMemoryTreasuryLedger::new());
        let port = Arc::new(ScopeRecordingPort {
            scope_warning_counts: std::sync::Mutex::new(Vec::new()),
        });
        let pool = RunWorkerPool::new(
            engine,
            store,
            repository.clone(),
            queue.clone(),
            resolver,
            Duration::from_secs(30),
        )
        .with_paladin_port(port.clone())
        .with_trace_config(persisting_config())
        .with_run_trace_port(traces.clone())
        .with_treasury_notices(notices.clone());

        let (run_id, thread_id) = submit(&repository, &queue, "code-agent").await;
        seed(&notices, &run_id).await;

        assert!(pool.run_once().await.unwrap());
        assert_eq!(
            repository.get(&run_id).await.unwrap().unwrap().status,
            RunStatus::Completed
        );

        let rows = read_traces(&traces, &thread_id).await;
        let warnings = allowance_rows(&rows);
        assert_eq!(warnings.len(), 1, "emitted exactly once: {rows:?}");
        assert_eq!(
            warnings[0].seq, 1,
            "before RunStarted, the run's lowest seq"
        );
        assert!(matches!(rows[1].event, TraceEvent::RunStarted { .. }));
        assert_eq!(
            *port.scope_warning_counts.lock().unwrap(),
            vec![0],
            "the worker-path RunScope must not also carry the warning"
        );
    }
}

// --- ALLOW-03, Phase 42 D-00e, D-04: no guard for an unattributed run (42-04) --------------

/// A [`TreasuryLedgerPort`] over an in-memory ledger that counts every read the boundary guard
/// makes (`store_now` and `balance`), so a test can assert a run made none.
#[derive(Debug, Default)]
struct ReadCountingLedger {
    inner: paladin_storage::treasury::in_memory::InMemoryTreasuryLedger,
    reads: AtomicUsize,
    /// When set, every `store_now` and `balance` read fails with a backend error (42-09: an
    /// unreadable ledger at dispatch).
    fail_reads: std::sync::atomic::AtomicBool,
}

impl ReadCountingLedger {
    /// The backend error a failing read returns, once [`Self::fail_reads`] is set.
    fn read_failure(
        &self,
    ) -> Option<paladin_ports::output::treasury_ledger_port::TreasuryLedgerError> {
        self.fail_reads.load(Ordering::SeqCst).then(|| {
            paladin_ports::output::treasury_ledger_port::TreasuryLedgerError::Backend {
                source: "scripted ledger outage".into(),
            }
        })
    }
}

#[async_trait]
impl paladin_ports::output::treasury_ledger_port::TreasuryLedgerPort for ReadCountingLedger {
    async fn reserve(
        &self,
        request: paladin_core::platform::container::treasury_ledger::ReserveRequest,
    ) -> Result<
        paladin_core::platform::container::treasury_ledger::ReservationId,
        paladin_ports::output::treasury_ledger_port::TreasuryLedgerError,
    > {
        self.inner.reserve(request).await
    }

    async fn release(
        &self,
        reservation: paladin_core::platform::container::treasury_ledger::ReservationId,
    ) -> Result<(), paladin_ports::output::treasury_ledger_port::TreasuryLedgerError> {
        self.inner.release(reservation).await
    }

    async fn settle(
        &self,
        request: paladin_core::platform::container::treasury_ledger::SettleRequest,
    ) -> Result<
        paladin_core::platform::container::treasury_ledger::SettleOutcome,
        paladin_ports::output::treasury_ledger_port::TreasuryLedgerError,
    > {
        self.inner.settle(request).await
    }

    async fn spend(
        &self,
        query: paladin_core::platform::container::treasury_ledger::SpendQuery,
    ) -> Result<
        Vec<paladin_core::platform::container::treasury_ledger::SpendRow>,
        paladin_ports::output::treasury_ledger_port::TreasuryLedgerError,
    > {
        self.inner.spend(query).await
    }

    async fn store_now(
        &self,
    ) -> Result<
        chrono::DateTime<chrono::Utc>,
        paladin_ports::output::treasury_ledger_port::TreasuryLedgerError,
    > {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.read_failure() {
            return Err(error);
        }
        self.inner.store_now().await
    }

    async fn balance(
        &self,
        query: paladin_core::platform::container::treasury_ledger::BalanceQuery,
    ) -> Result<
        paladin_core::platform::container::cost::Cost,
        paladin_ports::output::treasury_ledger_port::TreasuryLedgerError,
    > {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.read_failure() {
            return Err(error);
        }
        self.inner.balance(query).await
    }
}

/// A run whose row records no submitter gets no guard, so it completes with zero ledger reads
/// even when a Treasurer with a ceiling for another principal is attached to the pool; the same
/// pool DOES guard an attributed run (the control that keeps the zero from being vacuous).
#[tokio::test]
async fn unattributed_run_gets_no_guard_and_reads_no_ledger() {
    use crate::application::services::treasurer::{AllowancePolicy, ScopeAllowance, Treasurer};
    use paladin_core::platform::container::cost::CurrencyCode;
    use paladin_core::platform::container::principal::{RunAttribution, TenantId};

    let ledger = Arc::new(ReadCountingLedger::default());
    let policy = AllowancePolicy::new(CurrencyCode::new("USD").unwrap(), 80)
        .with_api_key("svc-a", ScopeAllowance::new(3_600, 1_000_000_000));
    let treasurer = Arc::new(Treasurer::new(policy, ledger.clone()));

    let repository: Arc<dyn RunRepositoryPort> = Arc::new(InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let store = Arc::new(InMemoryWaypointStore::new());
    let (graph, _counters) = build_chain_graph(2, Duration::ZERO);
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("chain", graph));
    let base_engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
    let factory_store = store.clone();
    let engine_factory: Arc<
        dyn Fn(tokio_util::sync::CancellationToken) -> WarEngine<InMemoryWaypointStore>
            + Send
            + Sync,
    > = Arc::new(move |token| {
        WarEngine::new(Arc::new(UnusedPaladinPort), factory_store.clone())
            .with_cancellation_token(token)
    });
    let pool = RunWorkerPool::new(
        base_engine,
        store.clone(),
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    )
    .with_engine_factory(engine_factory)
    .with_treasurer(treasurer);

    // An unattributed run: `submit` never records a submitter.
    let (unattributed, _) = submit(&repository, &queue, "chain").await;
    assert!(pool.run_once().await.unwrap());
    let run = repository.get(&unattributed).await.unwrap().unwrap();
    assert!(run.submitted_by.is_none());
    assert_eq!(run.status, RunStatus::Completed);
    assert_eq!(
        ledger.reads.load(Ordering::SeqCst),
        0,
        "an unattributed run has no allowance identity: no guard, no ledger read"
    );

    // Control: an attributed run on the same pool is guarded and reads the ledger.
    let attributed_id = RunId::new_v7();
    let attributed_thread = ThreadId::new(format!("thread-{attributed_id}")).unwrap();
    let attributed = Run::new(
        attributed_id.clone(),
        attributed_thread.clone(),
        AssistantRef {
            assistant_id: "chain".to_string(),
            version: 1,
        },
        serde_json::json!({}),
    )
    .with_submitted_by(RunAttribution::new(TenantId::new("acme").unwrap(), "svc-a"));
    repository.insert(&attributed).await.unwrap();
    queue
        .enqueue(QueuedRun {
            run_id: attributed_id.clone(),
            thread_id: attributed_thread,
            attempt: 1,
            enqueued_at: chrono::Utc::now(),
        })
        .await
        .unwrap();
    assert!(pool.run_once().await.unwrap());
    let run = repository.get(&attributed_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Completed);
    assert!(
        ledger.reads.load(Ordering::SeqCst) > 0,
        "the attributed run's guard reads the ledger at its boundaries"
    );
}

// --- ALLOW-03, ALLOW-05, Phase 42 D-12, D-13, G8, A8: the agent-kind halt (42-09) ----------

/// The shared run-engine service as the worker's `with_paladin_port` receives it in production:
/// the `TokenBudget` installed in Treasurer-only mode (G12), so only a scope carrying a derived
/// figure is ever cut. With the `web-server` feature this IS the production constructor
/// (`shared_engine_execution_port`); without it, which the facade module's feature gate forces,
/// a local adapter installs the same middleware over the same service, so the worker's behaviour
/// is proven on both builds.
pub(super) fn shared_agent_port(
    service: crate::application::services::paladin::paladin_execution_service::PaladinExecutionService,
) -> Arc<dyn PaladinPort> {
    #[cfg(feature = "web-server")]
    {
        crate::infrastructure::web::facade_provisioner::shared_engine_execution_port(
            service,
            &crate::config::agent_runtime::TokenBudgetConfig::default(),
        )
    }
    #[cfg(not(feature = "web-server"))]
    {
        use crate::application::services::paladin::middleware::limits::TokenBudget;
        use crate::config::agent_runtime::TokenBudgetConfig;
        use paladin_ports::output::streaming_executor_port::StreamingExecutorPort;

        struct ScopedServicePort(
            Arc<
                crate::application::services::paladin::paladin_execution_service::PaladinExecutionService,
            >,
        );

        #[async_trait]
        impl PaladinPort for ScopedServicePort {
            async fn execute(
                &self,
                paladin: &Paladin,
                input: &str,
            ) -> Result<PaladinResult, PaladinError> {
                self.0.execute(paladin, input).await
            }

            async fn execute_stream(
                &self,
                paladin: &Paladin,
                input: &str,
            ) -> Result<PaladinStream, PaladinError> {
                self.0.execute_stream(paladin, input).await
            }

            fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
                Ok(())
            }

            async fn execute_scoped(
                &self,
                paladin: &Paladin,
                input: &str,
                _heartbeat: &paladin_core::platform::container::heartbeat::HeartbeatHandle,
                scope: &paladin_core::platform::container::run_scope::RunScope,
            ) -> Result<PaladinResult, PaladinError> {
                self.0.execute_scoped(paladin, input, None, scope).await
            }
        }

        let service = service.with_middleware(Arc::new(TokenBudget::new(TokenBudgetConfig {
            enabled: false,
            ..TokenBudgetConfig::default()
        })));
        Arc::new(ScopedServicePort(Arc::new(service)))
    }
}

/// `pub(super)` so the end-to-end proof in `http_surface_tests.rs` reuses the looping agent.
pub(super) mod agent_budget {
    use super::*;

    use crate::application::services::paladin::paladin_execution_service::PaladinExecutionService;
    use crate::application::services::treasurer::{AllowancePolicy, ScopeAllowance, Treasurer};
    use crate::infrastructure::resilience::circuit_breaker::CircuitBreaker;
    use paladin_core::base::entity::Entity;
    use paladin_core::platform::container::cost::{Cost, CurrencyCode, PriceRow, PriceTable};
    use paladin_core::platform::container::paladin::{MaxLoops, PaladinData};
    use paladin_core::platform::container::principal::{RunAttribution, TenantId};
    use paladin_core::platform::container::treasury_ledger::{
        LedgerScope, SettleRequest, SettlementKey,
    };
    use paladin_llm::mock::MockLlmAdapter;
    use paladin_ports::output::treasury_ledger_port::TreasuryLedgerPort;

    /// 10 USD per 1M tokens on the dearest axis: one token is 10_000 nanos, so a lifetime
    /// ceiling of 1_500_000 nanos derives exactly 150 tokens.
    const PRICE_PER_MILLION: i64 = 10_000_000_000;
    const CEILING_NANOS: i64 = 1_500_000;

    /// Resolves every assistant id to a looping `Runnable::Agent` on `model`: with a scripted
    /// model reporting 100 tokens per response, only a budget or `max_loops` ends it.
    pub(in crate::application::services::run) struct LoopingAgentResolver {
        pub(in crate::application::services::run) model: String,
    }

    #[async_trait]
    impl AssistantResolver for LoopingAgentResolver {
        async fn resolve(
            &self,
            assistant_id: &str,
            version: Option<u32>,
        ) -> Result<super::super::resolver::ResolvedAssistant, super::super::resolver::ResolveError>
        {
            Ok(super::super::resolver::ResolvedAssistant {
                reference: AssistantRef {
                    assistant_id: assistant_id.to_string(),
                    version: version.unwrap_or(1),
                },
                runnable: super::super::resolver::Runnable::Agent(Arc::new(Entity::new(
                    PaladinData {
                        system_prompt: "system".to_string(),
                        model: self.model.clone(),
                        max_loops: MaxLoops::Fixed(10),
                        ..Default::default()
                    },
                    Some(assistant_id.to_string()),
                ))),
                allowed_roles: vec![],
                source: paladin_core::platform::container::assistant::AssistantSource::Code,
            })
        }
    }

    fn usd() -> CurrencyCode {
        CurrencyCode::new("USD").expect("USD is valid")
    }

    struct Harness {
        pool: RunWorkerPool<InMemoryWaypointStore>,
        repository: Arc<dyn RunRepositoryPort>,
        queue: Arc<dyn RunQueuePort>,
        ledger: Arc<ReadCountingLedger>,
        llm: Arc<MockLlmAdapter>,
        deliveries: Arc<dyn WebhookDeliveryRepositoryPort>,
        bus: Arc<super::super::events::RunEventBus>,
    }

    /// A worker over a looping agent on `model`, a real `PaladinExecutionService` over a mock
    /// reporting 100 tokens per response, the shared-service wrapper, and a Treasurer with a
    /// lifetime ceiling of `ceiling` nanos for `svc-a` (`None`: no ceiling for anyone) priced
    /// only for `priced_model`.
    fn harness(model: &str, priced_model: &str, ceiling: Option<i64>) -> Harness {
        harness_over(
            model,
            priced_model,
            ceiling,
            Arc::new(InMemoryRunRepository::new()),
        )
    }

    /// [`harness`] over an injected repository, for the tests that hand the worker a double that
    /// fails one write (`FailingWriteRepository`).
    fn harness_over(
        model: &str,
        priced_model: &str,
        ceiling: Option<i64>,
        repository: Arc<dyn RunRepositoryPort>,
    ) -> Harness {
        let ledger = Arc::new(ReadCountingLedger::default());
        let mut policy = AllowancePolicy::new(usd(), 80);
        if let Some(cap) = ceiling {
            policy = policy.with_api_key(
                "svc-a",
                ScopeAllowance::new(86_400, i64::MAX).with_lifetime(cap),
            );
        }
        let prices = Arc::new(PriceTable::new(usd()).with_row(
            priced_model,
            PriceRow::new(PRICE_PER_MILLION, PRICE_PER_MILLION).unwrap(),
        ));
        let ledger_port: Arc<dyn TreasuryLedgerPort> = ledger.clone();
        let treasurer = Arc::new(Treasurer::new(policy, ledger_port).with_pricing(prices));

        let llm = Arc::new(
            MockLlmAdapter::new()
                .with_response("chunk")
                .with_token_usage(0, 100, 100),
        );
        let service = PaladinExecutionService::new(
            llm.clone(),
            Arc::new(CircuitBreaker::new(5, 2, Duration::from_secs(30))),
            None,
            None,
        );

        let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
        let store = Arc::new(InMemoryWaypointStore::new());
        let resolver: Arc<dyn AssistantResolver> = Arc::new(LoopingAgentResolver {
            model: model.to_string(),
        });
        let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
        let deliveries: Arc<dyn WebhookDeliveryRepositoryPort> =
            Arc::new(InMemoryWebhookDeliveryRepository::new());
        let bus = Arc::new(super::super::events::RunEventBus::new());
        let pool = RunWorkerPool::new(
            engine,
            store,
            repository.clone(),
            queue.clone(),
            resolver,
            Duration::from_secs(30),
        )
        .with_paladin_port(shared_agent_port(service))
        .with_treasurer(treasurer)
        .with_event_bus(bus.clone())
        .with_webhook_deliveries(Arc::clone(&deliveries))
        .with_trace_config(crate::config::trace::TraceConfig {
            log_sink: false,
            ..crate::config::trace::TraceConfig::default()
        });
        Harness {
            pool,
            repository,
            queue,
            ledger,
            llm,
            deliveries,
            bus,
        }
    }

    /// Insert a queued agent-kind run submitted by `acme` / `svc-a` (or by nobody) subscribed
    /// to every terminal webhook event, and return its ids with a subscribed event receiver.
    async fn submit_agent_run(
        h: &Harness,
        submitter: bool,
    ) -> (
        RunId,
        tokio::sync::broadcast::Receiver<paladin_core::platform::container::run::RunStreamEvent>,
    ) {
        let run_id = RunId::new_v7();
        let thread_id = ThreadId::new(format!("thread-{run_id}")).unwrap();
        let mut run = Run::new(
            run_id.clone(),
            thread_id.clone(),
            AssistantRef {
                assistant_id: "code-agent".to_string(),
                version: 1,
            },
            serde_json::json!({ "input": "hi" }),
        )
        .with_webhook(WebhookSpec {
            url: "https://example.com/hook".to_string(),
            secret: None,
            events: vec![
                RunEventKind::Completed,
                RunEventKind::Halted,
                RunEventKind::Failed,
            ],
        });
        if submitter {
            run =
                run.with_submitted_by(RunAttribution::new(TenantId::new("acme").unwrap(), "svc-a"));
        }
        h.repository.insert(&run).await.unwrap();
        h.queue
            .enqueue(QueuedRun {
                run_id: run_id.clone(),
                thread_id: thread_id.clone(),
                attempt: 1,
                enqueued_at: chrono::Utc::now(),
            })
            .await
            .unwrap();
        h.bus.bind(thread_id, run_id.clone()).await;
        let rx = h.bus.subscribe(&run_id).await.expect("bound");
        (run_id, rx)
    }

    /// Settle `nanos` for `acme` / `svc-a` -- the allowance spent while a run sat in the queue.
    async fn spend(h: &Harness, nanos: i64) {
        h.ledger
            .settle(SettleRequest::unreserved(
                LedgerScope::new("acme", "svc-a"),
                SettlementKey::new(RunId::new_v7(), 1, 1),
                Cost::new(nanos, usd()),
                std::collections::BTreeMap::from([("gpt-4o-mini".to_string(), nanos)]),
            ))
            .await
            .expect("the settlement is accepted");
    }

    async fn only_delivery(h: &Harness, run_id: &RunId) -> (RunEventKind, serde_json::Value) {
        let page = h.deliveries.list_for_run(run_id, 10, None).await.unwrap();
        assert_eq!(
            page.items.len(),
            1,
            "exactly one delivery: {:?}",
            page.items
        );
        let delivery = &page.items[0];
        (
            delivery.event,
            serde_json::from_str(&delivery.payload).unwrap(),
        )
    }

    /// D-12, D-13, G8: a worker-dispatched agent-kind run whose derived budget is crossed is
    /// recorded `Halted` with the `allowance_exhausted` object, `error` null, the partial output
    /// kept, and its single terminal event and `halted` webhook both carry the reason.
    #[tokio::test]
    async fn agent_kind_run_crossing_its_derived_budget_is_halted_with_the_reason() {
        let h = harness("gpt-4o-mini", "gpt-4o-mini", Some(CEILING_NANOS));
        let (run_id, mut rx) = submit_agent_run(&h, true).await;

        assert!(h.pool.run_once().await.unwrap());

        // 150 tokens derived, 100 per response: the second response crosses it.
        assert_eq!(h.llm.call_count(), 2, "cut after the crossing response");
        let run = h.repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Halted);
        assert!(run.error.is_none(), "a halt is not a failure");
        let reason = run.halt_reason.clone().expect("the reason is on the row");
        let HaltReason::AllowanceExhausted(refusal) = &reason else {
            panic!("expected allowance_exhausted, got {reason:?}");
        };
        assert_eq!(refusal.ceiling.nanos(), CEILING_NANOS);
        let output = run
            .output
            .as_ref()
            .and_then(|v| v.as_str())
            .expect("partial output kept");
        assert!(output.contains("chunk"), "partial output kept: {output}");
        assert!(
            output.contains("Allowance reached"),
            "allowance-halt notice kept: {output}"
        );
        assert!(
            run.final_waypoint_id.is_none(),
            "an agent-kind run has no checkpoint (D-08)"
        );

        // One terminal wire event, `done` with status halted and the reason (D-12, D-14).
        let events = drain_events(&mut rx);
        assert_eq!(terminal_count(&events), 1, "got {events:?}");
        let terminal = events.last().unwrap();
        assert_eq!(terminal.kind, RunStreamEventKind::Done);
        assert_eq!(terminal.payload["status"], "halted");
        assert_eq!(terminal.payload["halt_reason"], reason.wire_json());

        // The halted webhook carries the reason (D-19).
        let (event, payload) = only_delivery(&h, &run_id).await;
        assert_eq!(event, RunEventKind::Halted);
        assert_eq!(payload["status"], "halted");
        assert_eq!(payload["halt_reason"], reason.wire_json());
    }

    /// G8: the allowance was spent while the run was queued. Dispatch re-derives, finds the
    /// ceiling exhausted and records the halt with the binding figures WITHOUT calling the LLM.
    /// A derived figure of zero tokens (headroom below one token's price) is the same.
    #[tokio::test]
    async fn agent_kind_run_with_zero_budget_at_dispatch_halts_without_calling_the_llm() {
        // Spent to the ceiling while queued.
        let h = harness("gpt-4o-mini", "gpt-4o-mini", Some(CEILING_NANOS));
        let (run_id, mut rx) = submit_agent_run(&h, true).await;
        spend(&h, CEILING_NANOS).await;

        assert!(h.pool.run_once().await.unwrap());

        assert_eq!(
            h.llm.call_count(),
            0,
            "no LLM call once the allowance is spent"
        );
        let run = h.repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Halted);
        assert!(run.error.is_none());
        assert!(
            run.output.is_none(),
            "nothing ran, so there is no partial output"
        );
        let Some(HaltReason::AllowanceExhausted(refusal)) = run.halt_reason.clone() else {
            panic!("expected allowance_exhausted, got {:?}", run.halt_reason);
        };
        assert_eq!(refusal.ceiling.nanos(), CEILING_NANOS);
        assert_eq!(
            refusal.balance.nanos(),
            CEILING_NANOS,
            "the binding ceiling's real balance"
        );
        let events = drain_events(&mut rx);
        assert_eq!(terminal_count(&events), 1, "got {events:?}");
        assert_eq!(events.last().unwrap().payload["status"], "halted");
        assert_eq!(
            events.last().unwrap().payload["halt_reason"],
            run.halt_reason.as_ref().unwrap().wire_json()
        );
        let (event, payload) = only_delivery(&h, &run_id).await;
        assert_eq!(event, RunEventKind::Halted);
        assert_eq!(payload["halt_reason"], run.halt_reason.unwrap().wire_json());

        // Headroom of 5_000 nanos is half a token at 10_000 nanos per token: derived zero.
        let h = harness("gpt-4o-mini", "gpt-4o-mini", Some(CEILING_NANOS));
        let (run_id, _rx) = submit_agent_run(&h, true).await;
        spend(&h, CEILING_NANOS - 5_000).await;
        assert!(h.pool.run_once().await.unwrap());
        assert_eq!(
            h.llm.call_count(),
            0,
            "a zero derived figure is a refusal, not a run"
        );
        let run = h.repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Halted);
        assert!(matches!(
            run.halt_reason,
            Some(HaltReason::AllowanceExhausted(_))
        ));
    }

    /// 45-REVIEW WR-04 (D-14, PD-13-2): a dispatch-time halt whose terminal write fails publishes
    /// NO terminal event (the row never reached `halted`), makes no LLM call, and surfaces the
    /// repository error exactly as before.
    #[tokio::test]
    async fn agent_kind_halt_whose_terminal_write_fails_emits_no_terminal_event() {
        let repository: Arc<dyn RunRepositoryPort> = Arc::new(FailingWriteRepository::new(
            FailAt::Terminal(RunStatus::Halted),
        ));
        let h = harness_over(
            "gpt-4o-mini",
            "gpt-4o-mini",
            Some(CEILING_NANOS),
            repository,
        );
        let (_run_id, mut rx) = submit_agent_run(&h, true).await;
        spend(&h, CEILING_NANOS).await;

        let result = h.pool.run_once().await;

        assert!(
            result.is_err(),
            "the halt's repository error propagates, got {result:?}"
        );
        assert_eq!(
            h.llm.call_count(),
            0,
            "no LLM call once the allowance is spent"
        );
        let events = drain_events(&mut rx);
        assert_eq!(terminal_count(&events), 0, "got {events:?}");
    }

    /// A8, D-03: an unreadable ledger at dispatch fails closed -- `Halted` with
    /// `ledger_unavailable`, no LLM call, no figures.
    #[tokio::test]
    async fn agent_kind_run_with_an_unreadable_ledger_at_dispatch_halts_ledger_unavailable_without_calling_the_llm()
     {
        let h = harness("gpt-4o-mini", "gpt-4o-mini", Some(CEILING_NANOS));
        let (run_id, mut rx) = submit_agent_run(&h, true).await;
        h.ledger.fail_reads.store(true, Ordering::SeqCst);

        assert!(h.pool.run_once().await.unwrap());

        assert_eq!(h.llm.call_count(), 0);
        let run = h.repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Halted);
        assert!(run.error.is_none());
        assert_eq!(run.halt_reason, Some(HaltReason::LedgerUnavailable));
        let events = drain_events(&mut rx);
        assert_eq!(terminal_count(&events), 1, "got {events:?}");
        assert_eq!(
            events.last().unwrap().payload["halt_reason"],
            HaltReason::LedgerUnavailable.wire_json()
        );
        let (event, payload) = only_delivery(&h, &run_id).await;
        assert_eq!(event, RunEventKind::Halted);
        assert_eq!(
            payload["halt_reason"],
            HaltReason::LedgerUnavailable.wire_json()
        );
    }

    /// D-10, amended by FIXES-03 / D-04: a model that lost its price row between admission and
    /// dispatch is `Halted` with `model_unpriced` naming the model -- a resume point once the
    /// operator adds the row, and never a run of unmetered spend (the LLM is not called).
    #[tokio::test]
    async fn agent_kind_run_whose_model_became_unpriced_halts_without_calling_the_llm() {
        let h = harness("gpt-4o-mini", "some-other-model", Some(CEILING_NANOS));
        let (run_id, mut rx) = submit_agent_run(&h, true).await;

        assert!(h.pool.run_once().await.unwrap());

        assert_eq!(h.llm.call_count(), 0);
        let run = h.repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Halted);
        assert!(run.error.is_none(), "a halt is not a failure");
        assert!(
            run.output.is_none(),
            "nothing ran, so there is no partial output"
        );
        let reason = HaltReason::ModelUnpriced {
            model: "gpt-4o-mini".into(),
        };
        assert_eq!(run.halt_reason, Some(reason.clone()));
        let events = drain_events(&mut rx);
        assert_eq!(terminal_count(&events), 1, "got {events:?}");
        let terminal = events.last().unwrap();
        assert_eq!(terminal.kind, RunStreamEventKind::Done);
        assert_eq!(terminal.payload["status"], "halted");
        assert_eq!(terminal.payload["halt_reason"], reason.wire_json());
        let (event, payload) = only_delivery(&h, &run_id).await;
        assert_eq!(event, RunEventKind::Halted);
        assert_eq!(payload["halt_reason"], reason.wire_json());
    }

    /// A principal with no configured ceiling, and a run that records no submitter, complete as
    /// before: no budget, every loop runs, no allowance ledger read is made for the former.
    #[tokio::test]
    async fn agent_kind_run_without_a_ceiling_completes_as_before() {
        // No ceiling for anyone: `evaluate` short-circuits with no ledger read.
        let h = harness("gpt-4o-mini", "gpt-4o-mini", None);
        let (run_id, mut rx) = submit_agent_run(&h, true).await;
        assert!(h.pool.run_once().await.unwrap());
        assert_eq!(h.llm.call_count(), 10, "only max_loops ends the run");
        assert_eq!(
            h.ledger.reads.load(Ordering::SeqCst),
            0,
            "no ledger read without a ceiling"
        );
        let run = h.repository.get(&run_id).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Completed);
        assert!(run.halt_reason.is_none());
        let events = drain_events(&mut rx);
        assert_eq!(events.last().unwrap().kind, RunStreamEventKind::Done);
        assert_eq!(events.last().unwrap().payload["status"], "completed");
        assert!(events.last().unwrap().payload.get("halt_reason").is_none());
        let (event, payload) = only_delivery(&h, &run_id).await;
        assert_eq!(event, RunEventKind::Completed);
        assert!(payload.get("halt_reason").is_none());

        // A run whose row records no submitter is never derived, even under a ceiling.
        let h = harness("gpt-4o-mini", "gpt-4o-mini", Some(CEILING_NANOS));
        let (run_id, _rx) = submit_agent_run(&h, false).await;
        assert!(h.pool.run_once().await.unwrap());
        assert_eq!(h.llm.call_count(), 10);
        assert_eq!(h.ledger.reads.load(Ordering::SeqCst), 0);
        assert_eq!(
            h.repository.get(&run_id).await.unwrap().unwrap().status,
            RunStatus::Completed
        );
    }
}

// --- Phase 61 (FIXES-07, D-04, D-18): the two-mode fault-injection matrix ---------------------

/// The reusable fault-injection harness for the terminal write routes (plan 61-04 proves the
/// agent completion route; plan 61-07 reuses it for the rest).
///
/// For every mutating repository write N on a route, in both modes (the write fails *before* it
/// applies, or it applies and then reports an error), the harness drives the pool to quiescence
/// and checks the D-18 invariants: no reader ever sees a terminal row without its outcome, a
/// terminal commit that landed is never followed by a re-execution, and no `(run_id, attempt)`
/// pair executes twice. There are no sleeps: requeues are zero-delay and the driver is a bounded
/// loop over `run_once`.
mod fault_matrix {
    use super::*;

    use std::sync::Mutex;

    use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    use paladin_core::platform::container::heartbeat::HeartbeatHandle;
    use paladin_core::platform::container::run_scope::RunScope;
    use paladin_core::platform::container::treasury_ledger::{
        ReservationId, ReserveRequest, SettleOutcome, SettleRequest, SettlementKey, SpendQuery,
        SpendRow,
    };
    use paladin_ports::output::run_queue_port::{LeaseToken, LeasedRun, QueueError};
    use paladin_ports::output::treasury_ledger_port::{TreasuryLedgerError, TreasuryLedgerPort};
    use paladin_storage::treasury::in_memory::InMemoryTreasuryLedger;

    /// How the Nth counted write fails.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum FaultMode {
        /// The write is refused without being applied: the row is unchanged.
        BeforeApply,
        /// The write is applied and then reports an error: the row has changed.
        AfterApply,
    }

    /// A [`RunRepositoryPort`] double that counts the mutating calls the worker makes while
    /// `armed` and fails the `fail_nth` one exactly once, in the chosen [`FaultMode`].
    struct FaultInjectingRepository {
        inner: Arc<InMemoryRunRepository>,
        armed: AtomicBool,
        writes: AtomicUsize,
        /// The name of every counted call, in order (the dry run reads the terminal write's
        /// index from it).
        write_log: Mutex<Vec<&'static str>>,
        fail_nth: Option<usize>,
        mode: FaultMode,
    }

    impl FaultInjectingRepository {
        fn new(fail_nth: Option<usize>, mode: FaultMode) -> Self {
            Self {
                inner: Arc::new(InMemoryRunRepository::new()),
                armed: AtomicBool::new(false),
                writes: AtomicUsize::new(0),
                write_log: Mutex::new(Vec::new()),
                fail_nth,
                mode,
            }
        }

        /// Start counting. Called after the harness's own setup writes, so setup is never counted.
        fn arm(&self) {
            self.armed.store(true, Ordering::SeqCst);
        }

        /// How many mutating calls were counted while armed.
        fn writes(&self) -> usize {
            self.writes.load(Ordering::SeqCst)
        }

        /// The name of every counted call, in call order.
        fn write_log(&self) -> Vec<&'static str> {
            self.write_log.lock().expect("mutex poisoned").clone()
        }

        /// The wrapped repository, for reads that bypass the fault.
        fn inner(&self) -> Arc<InMemoryRunRepository> {
            self.inner.clone()
        }

        /// Count one mutating call named `kind`; `true` when this is the one to fail.
        fn should_fail(&self, kind: &'static str) -> bool {
            if !self.armed.load(Ordering::SeqCst) {
                return false;
            }
            self.write_log.lock().expect("mutex poisoned").push(kind);
            let count = self.writes.fetch_add(1, Ordering::SeqCst) + 1;
            self.fail_nth == Some(count)
        }

        fn injected() -> RunRepositoryError {
            RunRepositoryError::Backend {
                source: "injected write failure".into(),
            }
        }

        /// Apply `write` against the delegate under the fault policy for this call.
        async fn faulted<F>(&self, fail: bool, write: F) -> Result<(), RunRepositoryError>
        where
            F: std::future::Future<Output = Result<(), RunRepositoryError>>,
        {
            if !fail {
                return write.await;
            }
            match self.mode {
                FaultMode::BeforeApply => Err(Self::injected()),
                FaultMode::AfterApply => {
                    write.await?;
                    Err(Self::injected())
                }
            }
        }
    }

    #[async_trait]
    impl RunRepositoryPort for FaultInjectingRepository {
        async fn insert(&self, run: &Run) -> Result<(), RunRepositoryError> {
            self.inner.insert(run).await
        }

        async fn get(&self, run_id: &RunId) -> Result<Option<Run>, RunRepositoryError> {
            self.inner.get(run_id).await
        }

        async fn update_status(
            &self,
            run_id: &RunId,
            from: RunStatus,
            to: RunStatus,
            at: chrono::DateTime<chrono::Utc>,
        ) -> Result<(), RunRepositoryError> {
            let fail = self.should_fail("update_status");
            self.faulted(fail, self.inner.update_status(run_id, from, to, at))
                .await
        }

        async fn record_outcome(
            &self,
            run_id: &RunId,
            outcome: RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            let fail = self.should_fail("record_outcome");
            self.faulted(fail, self.inner.record_outcome(run_id, outcome))
                .await
        }

        async fn transition_with_outcome(
            &self,
            run_id: &RunId,
            from: RunStatus,
            to: RunStatus,
            at: chrono::DateTime<chrono::Utc>,
            outcome: RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            let fail = self.should_fail("transition_with_outcome");
            self.faulted(
                fail,
                self.inner
                    .transition_with_outcome(run_id, from, to, at, outcome),
            )
            .await
        }

        async fn list(&self, query: RunQuery) -> Result<RunPage, RunRepositoryError> {
            self.inner.list(query).await
        }

        async fn active_run_for_thread(
            &self,
            thread_id: &ThreadId,
        ) -> Result<Option<Run>, RunRepositoryError> {
            self.inner.active_run_for_thread(thread_id).await
        }

        async fn request_cancel(&self, run_id: &RunId) -> Result<RunStatus, RunRepositoryError> {
            self.inner.request_cancel(run_id).await
        }

        async fn is_cancel_requested(
            &self,
            thread_id: &ThreadId,
        ) -> Result<bool, RunRepositoryError> {
            self.inner.is_cancel_requested(thread_id).await
        }

        async fn bump_attempt(&self, run_id: &RunId) -> Result<u32, RunRepositoryError> {
            let fail = self.should_fail("bump_attempt");
            match (fail, self.mode) {
                (true, FaultMode::BeforeApply) => Err(Self::injected()),
                (true, FaultMode::AfterApply) => {
                    self.inner.bump_attempt(run_id).await?;
                    Err(Self::injected())
                }
                (false, _) => self.inner.bump_attempt(run_id).await,
            }
        }

        async fn record_resume(
            &self,
            run_id: &RunId,
            responses: Vec<ParleyResponse>,
        ) -> Result<u32, RunRepositoryError> {
            self.inner.record_resume(run_id, responses).await
        }

        async fn clear_pending_responses(&self, run_id: &RunId) -> Result<(), RunRepositoryError> {
            let fail = self.should_fail("clear_pending_responses");
            self.faulted(fail, self.inner.clear_pending_responses(run_id))
                .await
        }
    }

    /// A [`RunQueuePort`] double over an [`InMemoryRunQueue`] that requeues with ZERO delay
    /// whatever delay the worker asks for (the in-memory queue schedules with `std::time::Instant`,
    /// which tokio's paused time does not advance), counts acks and nacks, and remembers the last
    /// leased token so the harness can nack a lease a failed `run_once` left behind.
    struct ZeroDelayRequeueQueue {
        inner: InMemoryRunQueue,
        last_lease: Mutex<Option<LeaseToken>>,
        acks: AtomicUsize,
        nacks: AtomicUsize,
        /// When set, the next `ack` fails once (counted, lease untouched) and clears the flag.
        fail_next_ack: AtomicBool,
    }

    impl ZeroDelayRequeueQueue {
        fn new() -> Self {
            Self {
                inner: InMemoryRunQueue::new(),
                last_lease: Mutex::new(None),
                acks: AtomicUsize::new(0),
                nacks: AtomicUsize::new(0),
                fail_next_ack: AtomicBool::new(false),
            }
        }

        /// Make the next `ack` fail with a backend error, once.
        fn fail_next_ack(&self) {
            self.fail_next_ack.store(true, Ordering::SeqCst);
        }

        fn acks(&self) -> usize {
            self.acks.load(Ordering::SeqCst)
        }

        fn nacks(&self) -> usize {
            self.nacks.load(Ordering::SeqCst)
        }

        /// Zero the ack and nack counters and forget the last lease: a cell's setup dispatches
        /// are not part of the measured route.
        fn reset_counters(&self) {
            self.acks.store(0, Ordering::SeqCst);
            self.nacks.store(0, Ordering::SeqCst);
            *self.last_lease.lock().expect("mutex poisoned") = None;
        }

        /// Nack the most recently leased message (the graph path and a failed claim write return
        /// `Err` from `run_once` without acking or nacking their lease).
        async fn nack_last_lease(&self) {
            let token = self.last_lease.lock().expect("mutex poisoned").take();
            if let Some(token) = token {
                self.nack(&token, Duration::ZERO)
                    .await
                    .expect("the harness nacks a live lease");
            }
        }
    }

    #[async_trait]
    impl RunQueuePort for ZeroDelayRequeueQueue {
        async fn enqueue(&self, run: QueuedRun) -> Result<(), QueueError> {
            self.inner.enqueue(run).await
        }

        async fn dequeue(&self, lease: Duration) -> Result<Option<LeasedRun>, QueueError> {
            let leased = self.inner.dequeue(lease).await?;
            if let Some(leased) = &leased {
                *self.last_lease.lock().expect("mutex poisoned") = Some(leased.token.clone());
            }
            Ok(leased)
        }

        async fn extend_lease(
            &self,
            token: &LeaseToken,
            lease: Duration,
        ) -> Result<(), QueueError> {
            self.inner.extend_lease(token, lease).await
        }

        async fn ack(&self, token: &LeaseToken) -> Result<(), QueueError> {
            self.acks.fetch_add(1, Ordering::SeqCst);
            if self.fail_next_ack.swap(false, Ordering::SeqCst) {
                return Err(QueueError::Backend {
                    message: "injected ack failure".to_string(),
                });
            }
            self.inner.ack(token).await
        }

        async fn nack(
            &self,
            token: &LeaseToken,
            _requeue_delay: Duration,
        ) -> Result<(), QueueError> {
            self.nacks.fetch_add(1, Ordering::SeqCst);
            self.inner.nack(token, Duration::ZERO).await
        }

        async fn depth(&self) -> Result<u64, QueueError> {
            self.inner.depth().await
        }
    }

    /// Every `(run_id, attempt)` an execution instrument saw, in order.
    type ExecLog = Arc<Mutex<Vec<(RunId, u32)>>>;

    /// Read the attempt the run row persists right now (what the Treasurer settles under,
    /// 39-07), `0` when the row cannot be read.
    async fn persisted_attempt(repository: &InMemoryRunRepository, run_id: &RunId) -> u32 {
        repository
            .get(run_id)
            .await
            .ok()
            .flatten()
            .map_or(0, |run| run.attempt)
    }

    /// A [`PaladinPort`] that records every `(run_id, attempt)` it is asked to execute and
    /// succeeds. The run scope carries the run id; the attempt is the run row's persisted counter
    /// at the moment of execution (what the Treasurer settles under, 39-07), read from the same
    /// repository the worker writes. So this list is the execution and settlement record.
    struct RecordingAgentPort {
        repository: Arc<InMemoryRunRepository>,
        executions: ExecLog,
        /// When set, every execution is recorded and then fails (an LLM outage).
        fails: bool,
    }

    impl RecordingAgentPort {
        fn new(repository: Arc<InMemoryRunRepository>, executions: ExecLog) -> Self {
            Self {
                repository,
                executions,
                fails: false,
            }
        }

        /// A port whose every execution is recorded and then fails.
        fn failing(repository: Arc<InMemoryRunRepository>, executions: ExecLog) -> Self {
            Self {
                fails: true,
                ..Self::new(repository, executions)
            }
        }
    }

    #[async_trait]
    impl PaladinPort for RecordingAgentPort {
        async fn execute(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinResult, PaladinError> {
            if self.fails {
                return Err(PaladinError::ExecutionError(AGENT_FAILURE_TEXT.to_string()));
            }
            Ok(PaladinResult {
                output: "agent completed".to_string(),
                ..Default::default()
            })
        }

        async fn execute_scoped(
            &self,
            paladin: &Paladin,
            input: &str,
            _heartbeat: &HeartbeatHandle,
            scope: &RunScope,
        ) -> Result<PaladinResult, PaladinError> {
            if let Some(run_id) = &scope.run_id {
                let attempt = persisted_attempt(&self.repository, run_id).await;
                self.executions
                    .lock()
                    .expect("mutex poisoned")
                    .push((run_id.clone(), attempt));
            }
            self.execute(paladin, input).await
        }

        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            unreachable!("this test never streams")
        }

        fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
            Ok(())
        }
    }

    /// A [`TreasuryLedgerPort`] that records every `settle` call's key, delegating everything
    /// else to a real `InMemoryTreasuryLedger` -- mirrors `worker.rs`'s own
    /// `RecordingTreasuryLedger` (39-07), which is private to that file's test module. It records
    /// the CALL, not the ledger's idempotent outcome, so an attempted second settlement of a key
    /// is visible even though the real ledger would deduplicate it.
    #[derive(Default)]
    struct RecordingTreasuryLedger {
        inner: InMemoryTreasuryLedger,
        keys: Mutex<Vec<SettlementKey>>,
    }

    impl RecordingTreasuryLedger {
        fn keys(&self) -> Vec<SettlementKey> {
            self.keys.lock().expect("mutex poisoned").clone()
        }
    }

    #[async_trait]
    impl TreasuryLedgerPort for RecordingTreasuryLedger {
        async fn reserve(
            &self,
            request: ReserveRequest,
        ) -> Result<ReservationId, TreasuryLedgerError> {
            self.inner.reserve(request).await
        }

        async fn release(&self, reservation: ReservationId) -> Result<(), TreasuryLedgerError> {
            self.inner.release(reservation).await
        }

        async fn settle(
            &self,
            request: SettleRequest,
        ) -> Result<SettleOutcome, TreasuryLedgerError> {
            self.keys
                .lock()
                .expect("mutex poisoned")
                .push(request.key.clone());
            self.inner.settle(request).await
        }

        async fn spend(&self, query: SpendQuery) -> Result<Vec<SpendRow>, TreasuryLedgerError> {
            self.inner.spend(query).await
        }

        async fn store_now(&self) -> Result<chrono::DateTime<chrono::Utc>, TreasuryLedgerError> {
            self.inner.store_now().await
        }
    }

    /// A [`PaladinPort`] for a graph run's Paladin node: returns a priced result (45,000,000 nanos
    /// USD) and records `(run_id, attempt)` for the one run in the cell -- the attempt read from
    /// the run row at execution time, exactly as the engine's settlement context carries it.
    /// Mirrors `worker.rs`'s `PricedPaladinPort`, which is private to that file's test module.
    struct PricedGraphPort {
        repository: Arc<InMemoryRunRepository>,
        run_id: RunId,
        executions: ExecLog,
    }

    #[async_trait]
    impl PaladinPort for PricedGraphPort {
        async fn execute(
            &self,
            _paladin: &Paladin,
            input: &str,
        ) -> Result<PaladinResult, PaladinError> {
            let attempt = persisted_attempt(&self.repository, &self.run_id).await;
            self.executions
                .lock()
                .expect("mutex poisoned")
                .push((self.run_id.clone(), attempt));
            Ok(PaladinResult {
                output: input.to_string(),
                cost: Some(Cost::new(45_000_000, CurrencyCode::new("USD").unwrap())),
                ..Default::default()
            })
        }

        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            unreachable!("this test never streams")
        }

        fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
            Ok(())
        }
    }

    /// A single-node, single-superstep workflow with one Paladin node, modeled `"gpt-4o-mini"`.
    /// Mirrors `worker.rs`'s `priced_paladin_graph`.
    fn priced_paladin_graph() -> Arc<WarGraph> {
        use paladin_battalion::engine::InputMapping;
        use paladin_core::base::entity::Entity;
        use paladin_core::platform::container::battlefield::{DispatchRule, FieldName, FieldSpec};
        use paladin_core::platform::container::paladin::PaladinData;

        let field = FieldName::new("summary").unwrap();
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            field.clone(),
            DispatchRule::LastWrite,
            None,
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        let node_id = NodeId::new("summarizer");
        let paladin: Paladin = Entity::new(
            PaladinData {
                name: "summarizer".to_string(),
                model: "gpt-4o-mini".to_string(),
                ..Default::default()
            },
            Some("summarizer".to_string()),
        );
        graph.add_node(
            node_id.clone(),
            NodeSpec::paladin(paladin, InputMapping::new("summarize this"), field),
        );
        graph.add_entry(node_id);
        Arc::new(graph)
    }

    /// What distinguishes one terminal route in the matrix (D-04): the status its run must end
    /// in, the outcome fields that status must carry on the row, and what a fail-before-apply
    /// terminal write costs in extra executions.
    #[derive(Clone, Copy)]
    struct Route {
        name: &'static str,
        /// The one terminal status the route ends in; every other terminal status is a violation.
        expected_status: RunStatus,
        /// The fields `map_outcome` (graph) or the agent path writes for `expected_status`.
        outcome_present: fn(&Run) -> bool,
        /// How many times the route executes (LLM calls) fault-free, asserted against the dry run.
        executions_without_fault: usize,
        /// Executions a terminal write that changed nothing adds on redelivery (D-18 (c)): an
        /// agent run has no Waypoint, so the redelivery re-runs it (1); a graph run whose
        /// Waypoint is already durable resumes it without running a node (0).
        before_apply_extra_executions: usize,
        /// LLM calls one execution makes, checked against the scripted LLM's call count on the
        /// routes that have one (the money measure of the agent budget routes).
        llm_calls_per_execution: usize,
    }

    /// Agent completion: the output rides the row.
    const AGENT_COMPLETION: Route = Route {
        name: "agent completion",
        expected_status: RunStatus::Completed,
        outcome_present: |run| run.output.is_some(),
        executions_without_fault: 1,
        before_apply_extra_executions: 1,
        llm_calls_per_execution: 0,
    };

    /// Graph completion: the final Waypoint id rides the row (a graph run has no `output`).
    const GRAPH_COMPLETION: Route = Route {
        name: "graph completion",
        expected_status: RunStatus::Completed,
        outcome_present: |run| run.final_waypoint_id.is_some(),
        executions_without_fault: 1,
        before_apply_extra_executions: 0,
        llm_calls_per_execution: 0,
    };

    /// What a fault-free dry run of a [`Route`] measured.
    #[derive(Debug, Clone)]
    struct Measured {
        /// Counted writes the route makes (K).
        k: usize,
        /// The 1-based index of the terminal `transition_with_outcome` among those writes.
        terminal_index: usize,
        /// The attempts the dry run executed under, in order.
        attempts: Vec<u32>,
        /// The run row's attempt counter after the dry run.
        attempt: u32,
        /// The name of every counted write of the dry run, in order.
        write_log: Vec<&'static str>,
    }

    /// Everything one drive to quiescence observed.
    #[derive(Debug)]
    struct DriveReport {
        /// The run row after the last step.
        run: Run,
        /// Every D-18 (a) violation seen after any step.
        violations: Vec<String>,
        /// `run_once` calls made before the queue emptied.
        steps: usize,
        acks: usize,
        nacks: usize,
        /// Every `(run_id, attempt)` the route executed, in order.
        executions: Vec<(RunId, u32)>,
        /// Every `SettlementKey` the Treasurer ledger was asked to settle, in order; `None` for a
        /// route with no ledger attached.
        settlements: Option<Vec<SettlementKey>>,
        /// LLM calls the scripted LLM saw, for the routes that have one.
        llm_calls: Option<usize>,
        /// Counted repository writes (while armed).
        writes: usize,
        /// The name of every counted write, in order.
        write_log: Vec<&'static str>,
    }

    /// The pieces one matrix cell runs over.
    struct Cell {
        pool: RunWorkerPool<InMemoryWaypointStore>,
        /// The agent routes bind an event bus; the graph routes run without one.
        bus: Option<Arc<super::super::events::RunEventBus>>,
        repository: Arc<FaultInjectingRepository>,
        queue: Arc<ZeroDelayRequeueQueue>,
        executions: ExecLog,
        ledger: Option<Arc<RecordingTreasuryLedger>>,
        /// The graph routes' Waypoint store, for evidence about the durable thread state.
        waypoints: Option<Arc<InMemoryWaypointStore>>,
        /// The agent budget routes' scripted LLM, whose call count is the money measure.
        llm: Option<Arc<paladin_llm::mock::MockLlmAdapter>>,
        /// The webhook delivery repository of a webhook-wired graph cell (D-20), for counting
        /// the `awaiting_input` deliveries a park produced.
        deliveries: Option<Arc<InMemoryWebhookDeliveryRepository>>,
        route: Route,
        run_id: RunId,
        events: Option<
            tokio::sync::broadcast::Receiver<
                paladin_core::platform::container::run::RunStreamEvent,
            >,
        >,
    }

    /// Build a fresh pool, repository, queue and port, submit one agent run, and arm the fault.
    async fn cell(fail_nth: Option<usize>, mode: FaultMode) -> Cell {
        agent_cell(AGENT_COMPLETION, false, fail_nth, mode).await
    }

    /// [`cell`] for any route over the plain recording agent port: `fails` makes every
    /// execution fail after it is recorded.
    async fn agent_cell(
        route: Route,
        fails: bool,
        fail_nth: Option<usize>,
        mode: FaultMode,
    ) -> Cell {
        let repository = Arc::new(FaultInjectingRepository::new(fail_nth, mode));
        let queue = Arc::new(ZeroDelayRequeueQueue::new());
        let executions: ExecLog = Arc::default();
        let port = Arc::new(if fails {
            RecordingAgentPort::failing(repository.inner(), executions.clone())
        } else {
            RecordingAgentPort::new(repository.inner(), executions.clone())
        });
        let repo_port: Arc<dyn RunRepositoryPort> = repository.clone();
        let queue_port: Arc<dyn RunQueuePort> = queue.clone();
        let (pool, bus) = agent_pool_over(port, repo_port.clone(), queue_port.clone());
        let (run_id, thread_id) = submit(&repo_port, &queue_port, "code-agent").await;
        bus.bind(thread_id, run_id.clone()).await;
        let events = bus.subscribe(&run_id).await.expect("bound");
        repository.arm();
        Cell {
            pool,
            bus: Some(bus),
            repository,
            queue,
            executions,
            ledger: None,
            waypoints: None,
            llm: None,
            deliveries: None,
            route,
            run_id,
            events: Some(events),
        }
    }

    /// Build a fresh graph-route pool over a priced Paladin node, a recording Treasurer ledger
    /// and a per-run engine factory (the worker attaches a ledger only to a factory-built
    /// engine), submit one run against it, and arm the fault.
    async fn graph_completion_cell(fail_nth: Option<usize>, mode: FaultMode) -> Cell {
        use tokio_util::sync::CancellationToken;

        let repository = Arc::new(FaultInjectingRepository::new(fail_nth, mode));
        let queue = Arc::new(ZeroDelayRequeueQueue::new());
        let repo_port: Arc<dyn RunRepositoryPort> = repository.clone();
        let queue_port: Arc<dyn RunQueuePort> = queue.clone();
        let (run_id, _thread_id) = submit(&repo_port, &queue_port, "priced").await;

        let executions: ExecLog = Arc::default();
        let port = Arc::new(PricedGraphPort {
            repository: repository.inner(),
            run_id: run_id.clone(),
            executions: executions.clone(),
        });
        let ledger = Arc::new(RecordingTreasuryLedger::default());
        let ledger_port: Arc<dyn TreasuryLedgerPort> = ledger.clone();

        let store = Arc::new(InMemoryWaypointStore::new());
        let resolver: Arc<dyn AssistantResolver> =
            Arc::new(CodeWorkflowResolver::new().register("priced", priced_paladin_graph()));
        let base_engine = Arc::new(WarEngine::new(port.clone(), store.clone()));
        let factory_store = store.clone();
        let factory_port = port;
        let engine_factory: Arc<
            dyn Fn(CancellationToken) -> WarEngine<InMemoryWaypointStore> + Send + Sync,
        > = Arc::new(move |_token| WarEngine::new(factory_port.clone(), factory_store.clone()));
        let pool = RunWorkerPool::new(
            base_engine,
            store,
            repo_port,
            queue_port,
            resolver,
            Duration::from_secs(30),
        )
        .with_engine_factory(engine_factory)
        .with_treasury_ledger(ledger_port)
        .with_trace_config(crate::config::trace::TraceConfig {
            log_sink: false,
            ..crate::config::trace::TraceConfig::default()
        });
        repository.arm();
        Cell {
            pool,
            bus: None,
            repository,
            queue,
            executions,
            ledger: Some(ledger),
            waypoints: None,
            llm: None,
            deliveries: None,
            route: GRAPH_COMPLETION,
            run_id,
            events: None,
        }
    }

    // --- the other graph routes (plan 61-07 Task 2) ------------------------------------------

    /// What a graph builder needs once the run exists: the repository to read the persisted
    /// attempt from, the run's id, and the shared execution log.
    struct NodeEnv {
        repository: Arc<InMemoryRunRepository>,
        run_id: RunId,
        executions: ExecLog,
    }

    /// A [`StateNode`] that records `(run_id, persisted attempt)` for each execution and writes
    /// nothing to the Battlefield: the execution instrument of every graph route that has no
    /// priced Paladin node.
    struct RecordingNode {
        env_repository: Arc<InMemoryRunRepository>,
        run_id: RunId,
        executions: ExecLog,
    }

    impl RecordingNode {
        fn new(env: &NodeEnv) -> Arc<Self> {
            Arc::new(Self {
                env_repository: env.repository.clone(),
                run_id: env.run_id.clone(),
                executions: env.executions.clone(),
            })
        }
    }

    #[async_trait]
    impl StateNode for RecordingNode {
        async fn run(
            &self,
            _state: &Battlefield,
            _ctx: &NodeContext,
        ) -> Result<Directive, StateNodeError> {
            let attempt = persisted_attempt(&self.env_repository, &self.run_id).await;
            self.executions
                .lock()
                .expect("mutex poisoned")
                .push((self.run_id.clone(), attempt));
            Ok(StateDelta::new().into())
        }
    }

    /// `n0 -> n1`, both recording: the graph under the cancel and spend-halt routes.
    fn two_node_chain(env: &NodeEnv) -> Arc<WarGraph> {
        let mut graph = WarGraph::new(BattlefieldSchema::new(vec![]), EngineLimits::default());
        let (first, second) = (NodeId::new("n0"), NodeId::new("n1"));
        graph.add_node(first.clone(), NodeSpec::Function(RecordingNode::new(env)));
        graph.add_node(second.clone(), NodeSpec::Function(RecordingNode::new(env)));
        graph.add_edge(EdgeSpec {
            from: first.clone(),
            to: second,
            condition: None,
        });
        graph.add_entry(first);
        Arc::new(graph)
    }

    /// `n0 -> gate`: the run executes `n0` once, then parks on an approval Parley.
    fn parking_graph(env: &NodeEnv) -> Arc<WarGraph> {
        gate_chain(env, false)
    }

    /// `n0 -> gate -> n1`: parks on the gate; once answered, `n1` runs and the run completes.
    fn parking_then_completing_graph(env: &NodeEnv) -> Arc<WarGraph> {
        gate_chain(env, true)
    }

    /// `n0 -> gate -> n1 -> gate2`: parks on the first gate; once answered, `n1` runs and the
    /// run parks AGAIN on a second gate that writes its own schema field. The resume that
    /// consumes the first answers therefore ends `AwaitingInput`, not `Completed`.
    fn parking_twice_graph(env: &NodeEnv) -> Arc<WarGraph> {
        use paladin_battalion::engine::InputMapping;
        use paladin_battalion::engine::graph::GateRequestTemplate;
        use paladin_core::platform::container::battlefield::{DispatchRule, FieldName, FieldSpec};
        use paladin_core::platform::container::parley::ParleyKind;

        let first_field = FieldName::new("approved").unwrap();
        let second_field = FieldName::new("approved_again").unwrap();
        let schema = BattlefieldSchema::new(vec![
            FieldSpec::new(
                first_field.clone(),
                DispatchRule::LastWrite,
                Some(serde_json::json!(false)),
                false,
            ),
            FieldSpec::new(
                second_field.clone(),
                DispatchRule::LastWrite,
                Some(serde_json::json!(false)),
                false,
            ),
        ]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        let (head, gate, tail, gate2) = (
            NodeId::new("n0"),
            NodeId::new("gate"),
            NodeId::new("n1"),
            NodeId::new("gate2"),
        );
        graph.add_node(head.clone(), NodeSpec::Function(RecordingNode::new(env)));
        graph.add_node(
            gate.clone(),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("Proceed?")),
                Some(first_field),
            ),
        );
        graph.add_node(tail.clone(), NodeSpec::Function(RecordingNode::new(env)));
        graph.add_node(
            gate2.clone(),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("Proceed again?")),
                Some(second_field),
            ),
        );
        for (from, to) in [
            (head.clone(), gate.clone()),
            (gate, tail.clone()),
            (tail, gate2),
        ] {
            graph.add_edge(EdgeSpec {
                from,
                to,
                condition: None,
            });
        }
        graph.add_entry(head);
        Arc::new(graph)
    }

    fn gate_chain(env: &NodeEnv, with_tail: bool) -> Arc<WarGraph> {
        use paladin_battalion::engine::InputMapping;
        use paladin_battalion::engine::graph::GateRequestTemplate;
        use paladin_core::platform::container::battlefield::{DispatchRule, FieldName, FieldSpec};
        use paladin_core::platform::container::parley::ParleyKind;

        let field = FieldName::new("approved").unwrap();
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            field.clone(),
            DispatchRule::LastWrite,
            Some(serde_json::json!(false)),
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        let (head, gate) = (NodeId::new("n0"), NodeId::new("gate"));
        graph.add_node(head.clone(), NodeSpec::Function(RecordingNode::new(env)));
        graph.add_node(
            gate.clone(),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("Proceed?")),
                Some(field),
            ),
        );
        graph.add_edge(EdgeSpec {
            from: head.clone(),
            to: gate.clone(),
            condition: None,
        });
        if with_tail {
            let tail = NodeId::new("n1");
            graph.add_node(tail.clone(), NodeSpec::Function(RecordingNode::new(env)));
            graph.add_edge(EdgeSpec {
                from: gate,
                to: tail,
                condition: None,
            });
        }
        graph.add_entry(head);
        Arc::new(graph)
    }

    /// A graph with a node no edge or entry reaches: `WarEngine::start` rejects it
    /// (`UnreachableNode`) before any Waypoint is written, so the run fails through
    /// `record_engine_failure` and no node ever executes.
    fn graph_the_engine_rejects(env: &NodeEnv) -> Arc<WarGraph> {
        let mut graph = WarGraph::new(BattlefieldSchema::new(vec![]), EngineLimits::default());
        let (entry, orphan) = (NodeId::new("n0"), NodeId::new("orphan"));
        graph.add_node(entry.clone(), NodeSpec::Function(RecordingNode::new(env)));
        graph.add_node(orphan, NodeSpec::Function(RecordingNode::new(env)));
        graph.add_entry(entry);
        Arc::new(graph)
    }

    /// How a graph cell prepares the run before the fault is armed.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Setup {
        /// Nothing: the run is submitted `Queued`.
        Plain,
        /// Every factory-built engine carries a spend guard that halts at its first check.
        SpendHalt,
        /// The caller's durable cancel flag is set before dispatch, and the pool probes it.
        CancelBeforeDispatch,
        /// The run's stored `fork_from` waypoint id does not parse.
        CorruptFork,
        /// The run is dispatched once fault-free to park on the gate; answers are then recorded
        /// and the run re-enqueued, and only then is the fault armed.
        ParkThenAnswer,
    }

    /// One graph route: its [`Route`], the assistant id, the graph builder and the [`Setup`].
    #[derive(Clone, Copy)]
    struct GraphSpec {
        route: Route,
        graph: fn(&NodeEnv) -> Arc<WarGraph>,
        setup: Setup,
    }

    /// Insert a `Queued` run whose stored fork point is not a parseable waypoint id, and enqueue
    /// it.
    async fn submit_corrupt_fork(
        repository: &Arc<dyn RunRepositoryPort>,
        queue: &Arc<dyn RunQueuePort>,
        assistant_id: &str,
    ) -> (RunId, ThreadId) {
        use paladin_core::platform::container::run::ForkSpec;

        let run_id = RunId::new_v7();
        let thread_id = ThreadId::new(format!("thread-{run_id}")).unwrap();
        let run = Run::new(
            run_id.clone(),
            thread_id.clone(),
            AssistantRef {
                assistant_id: assistant_id.to_string(),
                version: 1,
            },
            serde_json::json!({}),
        )
        .with_fork_from(ForkSpec {
            from_waypoint_id: "not-a-waypoint-id".to_string(),
            edit: None,
        });
        repository.insert(&run).await.unwrap();
        queue
            .enqueue(QueuedRun {
                run_id: run_id.clone(),
                thread_id: thread_id.clone(),
                attempt: 1,
                enqueued_at: chrono::Utc::now(),
            })
            .await
            .unwrap();
        (run_id, thread_id)
    }

    /// Answer the one parley a parked run's thread awaits with an approval, record the answer
    /// on the run row, and enqueue the run again: the caller's side of a resume (D-19). Returns
    /// the attempt `record_resume` assigned. Shared by `Setup::ParkThenAnswer` and the park
    /// regression test, so both answer a park the way a caller does.
    async fn answer_parked_run(
        repository: &InMemoryRunRepository,
        store: &InMemoryWaypointStore,
        queue: &ZeroDelayRequeueQueue,
        run_id: &RunId,
        thread_id: &ThreadId,
    ) -> u32 {
        let parked = repository.get(run_id).await.unwrap().unwrap();
        assert_eq!(
            parked.status,
            RunStatus::AwaitingInput,
            "only a parked run can be answered"
        );
        let latest = store.latest(thread_id).await.unwrap().unwrap();
        let WaypointStatus::AwaitingInput { parleys, .. } = latest.status else {
            panic!("the parked thread's latest Waypoint awaits input");
        };
        let parley = parleys.first().expect("the gate raised one parley");
        let response = ParleyResponse {
            parley_id: parley.parley_id,
            kind: parley.kind.clone(),
            prompt: parley.prompt.clone(),
            value: serde_json::json!(true),
            responded_by: Some("matrix".to_string()),
            responded_at: chrono::Utc::now(),
            defaulted: false,
        };
        let attempt = repository
            .record_resume(run_id, vec![response])
            .await
            .expect("a parked run accepts an answer");
        queue
            .enqueue(QueuedRun {
                run_id: run_id.clone(),
                thread_id: thread_id.clone(),
                attempt,
                enqueued_at: chrono::Utc::now(),
            })
            .await
            .unwrap();
        attempt
    }

    /// Build a fresh graph-route pool for `spec` over a per-run engine factory, run its setup
    /// fault-free, then arm the fault. Setup never counts: the repository is armed last, and
    /// the execution log and queue counters are cleared first.
    async fn graph_cell(spec: GraphSpec, fail_nth: Option<usize>, mode: FaultMode) -> Cell {
        graph_cell_with(spec, fail_nth, mode, false).await
    }

    /// [`graph_cell`] with the run optionally subscribed to `awaiting_input` webhook deliveries
    /// (D-20): `webhook` attaches an in-memory delivery repository, exposed on [`Cell`].
    async fn graph_cell_with(
        spec: GraphSpec,
        fail_nth: Option<usize>,
        mode: FaultMode,
        webhook: bool,
    ) -> Cell {
        use tokio_util::sync::CancellationToken;

        const ASSISTANT: &str = "matrix-graph";
        let repository = Arc::new(FaultInjectingRepository::new(fail_nth, mode));
        let queue = Arc::new(ZeroDelayRequeueQueue::new());
        let repo_port: Arc<dyn RunRepositoryPort> = repository.clone();
        let queue_port: Arc<dyn RunQueuePort> = queue.clone();
        let (run_id, thread_id) = if spec.setup == Setup::CorruptFork {
            submit_corrupt_fork(&repo_port, &queue_port, ASSISTANT).await
        } else if webhook {
            let subscription = WebhookSpec {
                url: "https://example.com/hook".to_string(),
                secret: None,
                events: vec![RunEventKind::AwaitingInput],
            };
            super::submit_with_webhook(&repo_port, &queue_port, ASSISTANT, subscription).await
        } else {
            submit(&repo_port, &queue_port, ASSISTANT).await
        };

        let executions: ExecLog = Arc::default();
        let env = NodeEnv {
            repository: repository.inner(),
            run_id: run_id.clone(),
            executions: executions.clone(),
        };
        let store = Arc::new(InMemoryWaypointStore::new());
        let resolver: Arc<dyn AssistantResolver> =
            Arc::new(CodeWorkflowResolver::new().register(ASSISTANT, (spec.graph)(&env)));
        let base_engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
        let factory_store = store.clone();
        let spend_halt = spec.setup == Setup::SpendHalt;
        let engine_factory: Arc<
            dyn Fn(CancellationToken) -> WarEngine<InMemoryWaypointStore> + Send + Sync,
        > = Arc::new(move |token| {
            let engine = WarEngine::new(Arc::new(UnusedPaladinPort), factory_store.clone())
                .with_cancellation_token(token);
            if spend_halt {
                engine.with_spend_guard(Arc::new(AlwaysHalts(HaltReason::LedgerUnavailable)))
            } else {
                engine
            }
        });
        let mut pool = RunWorkerPool::new(
            base_engine,
            store.clone(),
            repo_port.clone(),
            queue_port.clone(),
            resolver,
            Duration::from_secs(30),
        )
        .with_engine_factory(engine_factory)
        .with_trace_config(crate::config::trace::TraceConfig {
            log_sink: false,
            ..crate::config::trace::TraceConfig::default()
        });
        let deliveries = webhook.then(|| Arc::new(InMemoryWebhookDeliveryRepository::new()));
        if let Some(deliveries) = &deliveries {
            let delivery_port: Arc<dyn WebhookDeliveryRepositoryPort> = deliveries.clone();
            pool = pool.with_webhook_deliveries(delivery_port);
        }

        match spec.setup {
            Setup::CancelBeforeDispatch => {
                pool = pool.with_cancellation_probing(Duration::ZERO);
                repository
                    .inner()
                    .request_cancel(&run_id)
                    .await
                    .expect("the queued run accepts a cancel request");
            }
            Setup::ParkThenAnswer => {
                assert!(
                    pool.run_once().await.expect("the fault-free park dispatch"),
                    "the setup dispatch processed the run"
                );
                answer_parked_run(&repository.inner(), &store, &queue, &run_id, &thread_id).await;
                executions.lock().expect("mutex poisoned").clear();
                queue.reset_counters();
            }
            Setup::Plain | Setup::SpendHalt | Setup::CorruptFork => {}
        }

        repository.arm();
        Cell {
            pool,
            bus: None,
            repository,
            queue,
            executions,
            ledger: None,
            waypoints: Some(store),
            llm: None,
            deliveries,
            route: spec.route,
            run_id,
            events: None,
        }
    }

    /// Graph AwaitingInput park: the run executes `n0`, then parks; the row carries the park
    /// Waypoint id.
    const GRAPH_AWAITING_INPUT: GraphSpec = GraphSpec {
        route: Route {
            name: "graph awaiting input",
            expected_status: RunStatus::AwaitingInput,
            outcome_present: |run| run.final_waypoint_id.is_some(),
            executions_without_fault: 1,
            before_apply_extra_executions: 0,
            llm_calls_per_execution: 0,
        },
        graph: parking_graph,
        setup: Setup::Plain,
    };

    /// Graph resume-with-answers: a parked run with recorded answers resumes to completion; `n1`
    /// runs once after the gate.
    const GRAPH_RESUME_WITH_ANSWERS: GraphSpec = GraphSpec {
        route: Route {
            name: "graph resume with answers",
            expected_status: RunStatus::Completed,
            outcome_present: |run| run.final_waypoint_id.is_some(),
            executions_without_fault: 1,
            before_apply_extra_executions: 0,
            llm_calls_per_execution: 0,
        },
        graph: parking_then_completing_graph,
        setup: Setup::ParkThenAnswer,
    };

    /// Graph resume into a second park: a parked run with recorded answers resumes, executes `n1`
    /// once, and parks again on a second gate; the row carries the second park's Waypoint id and
    /// its `pending_responses` are cleared. Same three counted writes as the resume route.
    const GRAPH_RESUME_INTO_SECOND_PARK: GraphSpec = GraphSpec {
        route: Route {
            name: "graph resume into a second park",
            expected_status: RunStatus::AwaitingInput,
            outcome_present: |run| run.final_waypoint_id.is_some(),
            executions_without_fault: 1,
            before_apply_extra_executions: 0,
            llm_calls_per_execution: 0,
        },
        graph: parking_twice_graph,
        setup: Setup::ParkThenAnswer,
    };

    /// Graph cancelled: the durable cancel flag is set before dispatch, the engine halts at its
    /// first boundary and the halting arm records `Cancelled` with the halt Waypoint.
    const GRAPH_CANCELLED: GraphSpec = GraphSpec {
        route: Route {
            name: "graph cancelled",
            expected_status: RunStatus::Cancelled,
            outcome_present: |run| run.final_waypoint_id.is_some(),
            executions_without_fault: 0,
            before_apply_extra_executions: 0,
            llm_calls_per_execution: 0,
        },
        graph: two_node_chain,
        setup: Setup::CancelBeforeDispatch,
    };

    /// Graph spend halt: the engine's spend guard halts at its first check; the halting arm
    /// records `Halted` with the typed reason.
    const GRAPH_SPEND_HALT: GraphSpec = GraphSpec {
        route: Route {
            name: "graph spend halt",
            expected_status: RunStatus::Halted,
            outcome_present: |run| run.halt_reason.is_some() && run.final_waypoint_id.is_some(),
            executions_without_fault: 0,
            before_apply_extra_executions: 0,
            llm_calls_per_execution: 0,
        },
        graph: two_node_chain,
        setup: Setup::SpendHalt,
    };

    /// Graph engine failure: `start` returns an error before any Waypoint is written, so
    /// `record_engine_failure` -> `persist_failure` records `Failed` with the error text.
    const GRAPH_ENGINE_FAILURE: GraphSpec = GraphSpec {
        route: Route {
            name: "graph engine failure",
            expected_status: RunStatus::Failed,
            outcome_present: |run| run.error.is_some(),
            executions_without_fault: 0,
            before_apply_extra_executions: 0,
            llm_calls_per_execution: 0,
        },
        graph: graph_the_engine_rejects,
        setup: Setup::Plain,
    };

    /// Corrupt fork: the stored fork point does not parse, so the engine never executes and
    /// `record_engine_failure` records `Failed` with a "corrupt fork_from" error.
    const CORRUPT_FORK: GraphSpec = GraphSpec {
        route: Route {
            name: "corrupt fork",
            expected_status: RunStatus::Failed,
            outcome_present: |run| {
                run.error
                    .as_deref()
                    .is_some_and(|error| error.contains("corrupt fork_from"))
            },
            executions_without_fault: 0,
            before_apply_extra_executions: 0,
            llm_calls_per_execution: 0,
        },
        graph: two_node_chain,
        setup: Setup::CorruptFork,
    };

    // --- the agent routes (plan 61-07 Task 3) --------------------------------------------------

    /// Agent failure: every execution fails after it is recorded, `persist_failure` writes
    /// `Failed` with the redacted error. An agent run has no Waypoint, so a redelivery after a
    /// terminal write that changed nothing runs the agent again.
    const AGENT_FAILURE: Route = Route {
        name: "agent failure",
        expected_status: RunStatus::Failed,
        outcome_present: |run| run.error.is_some(),
        executions_without_fault: 1,
        before_apply_extra_executions: 1,
        llm_calls_per_execution: 0,
    };

    /// Agent budget halt at dispatch: the allowance was spent while the run sat in the queue,
    /// the worker re-derives, finds it exhausted and halts BEFORE any LLM call.
    const AGENT_BUDGET_HALT_AT_DISPATCH: Route = Route {
        name: "agent budget halt at dispatch",
        expected_status: RunStatus::Halted,
        outcome_present: |run| run.halt_reason.is_some() && run.output.is_none(),
        executions_without_fault: 0,
        before_apply_extra_executions: 0,
        llm_calls_per_execution: 0,
    };

    /// Agent derived-budget halt after a call: the second scripted response crosses the derived
    /// token budget; the partial output is kept with the typed reason. One execution makes two
    /// LLM calls, and a redelivery after a terminal write that changed nothing makes two more.
    const AGENT_BUDGET_HALT_AFTER_CALL: Route = Route {
        name: "agent budget halt after a call",
        expected_status: RunStatus::Halted,
        outcome_present: |run| run.halt_reason.is_some() && run.output.is_some(),
        executions_without_fault: 1,
        before_apply_extra_executions: 1,
        llm_calls_per_execution: 2,
    };

    /// A [`PaladinPort`] that records `(run_id, persisted attempt)` for every scoped execution and
    /// delegates to the real shared agent port, so the derived budget the worker puts on the
    /// `RunScope` still cuts the loop.
    struct RecordingDelegatingPort {
        inner: Arc<dyn PaladinPort>,
        repository: Arc<InMemoryRunRepository>,
        executions: ExecLog,
    }

    #[async_trait]
    impl PaladinPort for RecordingDelegatingPort {
        async fn execute(
            &self,
            paladin: &Paladin,
            input: &str,
        ) -> Result<PaladinResult, PaladinError> {
            self.inner.execute(paladin, input).await
        }

        async fn execute_scoped(
            &self,
            paladin: &Paladin,
            input: &str,
            heartbeat: &HeartbeatHandle,
            scope: &RunScope,
        ) -> Result<PaladinResult, PaladinError> {
            if let Some(run_id) = &scope.run_id {
                let attempt = persisted_attempt(&self.repository, run_id).await;
                self.executions
                    .lock()
                    .expect("mutex poisoned")
                    .push((run_id.clone(), attempt));
            }
            self.inner
                .execute_scoped(paladin, input, heartbeat, scope)
                .await
        }

        async fn execute_stream(
            &self,
            _paladin: &Paladin,
            _input: &str,
        ) -> Result<PaladinStream, PaladinError> {
            unreachable!("this test never streams")
        }

        fn validate(&self, paladin: &Paladin) -> Result<(), PaladinError> {
            self.inner.validate(paladin)
        }
    }

    /// Build a fresh agent pool over a real `PaladinExecutionService` (a scripted LLM answering
    /// 100 tokens per response), a Treasurer with a lifetime ceiling of 1_500_000 nanos for
    /// `acme` / `svc-a` (150 tokens at 10_000 nanos each), and a run submitted by that principal.
    /// `spent_to_ceiling` settles the whole ceiling on the ledger before dispatch, so the worker
    /// halts at dispatch without calling the LLM; otherwise the second response crosses the
    /// derived budget. Mirrors `agent_budget::harness_over`, which is private to that module.
    /// No event bus is wired: a bus only adds a fixed drain wait to every agent exit.
    async fn agent_budget_cell(
        route: Route,
        spent_to_ceiling: bool,
        fail_nth: Option<usize>,
        mode: FaultMode,
    ) -> Cell {
        use crate::application::services::paladin::paladin_execution_service::PaladinExecutionService;
        use crate::application::services::treasurer::{AllowancePolicy, ScopeAllowance, Treasurer};
        use crate::infrastructure::resilience::circuit_breaker::CircuitBreaker;
        use paladin_core::platform::container::cost::{PriceRow, PriceTable};
        use paladin_core::platform::container::principal::{RunAttribution, TenantId};
        use paladin_core::platform::container::treasury_ledger::LedgerScope;
        use paladin_llm::mock::MockLlmAdapter;

        const PRICE_PER_MILLION: i64 = 10_000_000_000;
        const CEILING_NANOS: i64 = 1_500_000;
        let usd = || CurrencyCode::new("USD").expect("USD is valid");

        let repository = Arc::new(FaultInjectingRepository::new(fail_nth, mode));
        let queue = Arc::new(ZeroDelayRequeueQueue::new());
        let repo_port: Arc<dyn RunRepositoryPort> = repository.clone();
        let queue_port: Arc<dyn RunQueuePort> = queue.clone();

        let ledger = Arc::new(InMemoryTreasuryLedger::default());
        let ledger_port: Arc<dyn TreasuryLedgerPort> = ledger.clone();
        let policy = AllowancePolicy::new(usd(), 80).with_api_key(
            "svc-a",
            ScopeAllowance::new(86_400, i64::MAX).with_lifetime(CEILING_NANOS),
        );
        let prices = Arc::new(PriceTable::new(usd()).with_row(
            "gpt-4o-mini",
            PriceRow::new(PRICE_PER_MILLION, PRICE_PER_MILLION).unwrap(),
        ));
        let treasurer = Arc::new(Treasurer::new(policy, ledger_port.clone()).with_pricing(prices));
        if spent_to_ceiling {
            ledger_port
                .settle(SettleRequest::unreserved(
                    LedgerScope::new("acme", "svc-a"),
                    SettlementKey::new(RunId::new_v7(), 1, 1),
                    Cost::new(CEILING_NANOS, usd()),
                    std::collections::BTreeMap::from([("gpt-4o-mini".to_string(), CEILING_NANOS)]),
                ))
                .await
                .expect("the pre-spend settlement is accepted");
        }

        let llm = Arc::new(
            MockLlmAdapter::new()
                .with_response("chunk")
                .with_token_usage(0, 100, 100),
        );
        let service = PaladinExecutionService::new(
            llm.clone(),
            Arc::new(CircuitBreaker::new(5, 2, Duration::from_secs(30))),
            None,
            None,
        );
        let executions: ExecLog = Arc::default();
        let port = Arc::new(RecordingDelegatingPort {
            inner: shared_agent_port(service),
            repository: repository.inner(),
            executions: executions.clone(),
        });

        let run_id = RunId::new_v7();
        let thread_id = ThreadId::new(format!("thread-{run_id}")).unwrap();
        let run = Run::new(
            run_id.clone(),
            thread_id.clone(),
            AssistantRef {
                assistant_id: "code-agent".to_string(),
                version: 1,
            },
            serde_json::json!({ "input": "hi" }),
        )
        .with_submitted_by(RunAttribution::new(TenantId::new("acme").unwrap(), "svc-a"));
        repo_port.insert(&run).await.unwrap();
        queue_port
            .enqueue(QueuedRun {
                run_id: run_id.clone(),
                thread_id,
                attempt: 1,
                enqueued_at: chrono::Utc::now(),
            })
            .await
            .unwrap();

        let store = Arc::new(InMemoryWaypointStore::new());
        let resolver: Arc<dyn AssistantResolver> = Arc::new(agent_budget::LoopingAgentResolver {
            model: "gpt-4o-mini".to_string(),
        });
        let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
        let pool = RunWorkerPool::new(
            engine,
            store,
            repo_port,
            queue_port,
            resolver,
            Duration::from_secs(30),
        )
        .with_paladin_port(port)
        .with_treasurer(treasurer)
        .with_trace_config(crate::config::trace::TraceConfig {
            log_sink: false,
            ..crate::config::trace::TraceConfig::default()
        });
        repository.arm();
        Cell {
            pool,
            bus: None,
            repository,
            queue,
            executions,
            ledger: None,
            waypoints: None,
            llm: Some(llm),
            deliveries: None,
            route,
            run_id,
            events: None,
        }
    }

    /// The D-18 (a) violation in `run`, if any: the row shows the route's terminal status
    /// without that status's outcome fields, or shows any other terminal status at all.
    fn row_violation(route: &Route, run: &Run) -> Option<String> {
        if run.status == route.expected_status {
            return (!(route.outcome_present)(run))
                .then(|| format!("{} without its outcome", run.status));
        }
        matches!(
            run.status,
            RunStatus::Completed | RunStatus::Failed | RunStatus::Halted | RunStatus::Cancelled
        )
        .then(|| {
            format!(
                "unexpected terminal status {} (route ends in {})",
                run.status, route.expected_status
            )
        })
    }

    /// Record a D-18 (a) violation when the row shows a terminal status without its outcome.
    async fn check_row(cell: &Cell, after_step: usize, violations: &mut Vec<String>) -> Run {
        let run = cell
            .repository
            .inner()
            .get(&cell.run_id)
            .await
            .expect("read")
            .expect("the run exists");
        if let Some(what) = row_violation(&cell.route, &run) {
            violations.push(format!("after step {after_step}: {what}: {run:?}"));
        }
        run
    }

    /// Drive `run_once` until the queue is empty (at most 8 steps), nacking the lease a failed
    /// step left behind, and checking the row after every step.
    async fn drive_to_quiescence(cell: &Cell) -> DriveReport {
        const MAX_STEPS: usize = 8;
        let mut violations = Vec::new();
        let mut steps = 0;
        let mut quiescent = false;
        while steps < MAX_STEPS {
            let outcome = cell.pool.run_once().await;
            steps += 1;
            check_row(cell, steps, &mut violations).await;
            match outcome {
                Ok(true) => {}
                Ok(false) => {
                    quiescent = true;
                    break;
                }
                Err(_) => cell.queue.nack_last_lease().await,
            }
        }
        assert!(
            quiescent,
            "the queue did not empty within {MAX_STEPS} steps: {violations:?}"
        );
        let run = check_row(cell, steps, &mut violations).await;
        DriveReport {
            run,
            violations,
            steps,
            acks: cell.queue.acks(),
            nacks: cell.queue.nacks(),
            executions: cell.executions.lock().expect("mutex poisoned").clone(),
            settlements: cell.ledger.as_ref().map(|ledger| ledger.keys()),
            llm_calls: cell.llm.as_ref().map(|llm| llm.call_count()),
            writes: cell.repository.writes(),
            write_log: cell.repository.write_log(),
        }
    }

    /// The D-04 and D-18 invariants for `route` with the fault at write `n` of `m.k` in `mode`.
    ///
    /// * (a) no reader-visible row shows a terminal status without its outcome;
    /// * (b) a terminal write that applied but reported an error is followed by no re-execution
    ///   and no second settlement, and the redelivery is acked: by the stale-message arm for a
    ///   terminal route, or, on the AwaitingInput route, after the redelivery is claimed and the
    ///   durable park is restated (plan 61-09; the park is not terminal, so the stale-message arm
    ///   never sees it). The `acks` assertion below holds for both;
    /// * (c) a terminal write that changed nothing leaves the row `Running`, and redelivery
    ///   bumps the attempt and adds exactly the route's documented extra executions;
    /// * no `(run_id, attempt)` executes twice, no settlement key is settled twice, and every
    ///   settlement carries the attempt of an execution that happened.
    fn assert_route_invariants(
        report: &DriveReport,
        route: &Route,
        m: &Measured,
        n: usize,
        mode: FaultMode,
    ) {
        let ctx = format!(
            "route={} n={n} of k={} (terminal write at {}), mode={mode:?}, report={report:?}",
            route.name, m.k, m.terminal_index
        );
        assert!(report.violations.is_empty(), "D-18 (a): {ctx}");
        assert_eq!(report.run.status, route.expected_status, "{ctx}");
        assert!(
            (route.outcome_present)(&report.run),
            "the outcome is on the row: {ctx}"
        );

        let mut seen = std::collections::HashSet::new();
        for pair in &report.executions {
            assert!(
                seen.insert(pair.clone()),
                "no (run_id, attempt) executes twice: {ctx}"
            );
        }
        let attempts: Vec<u32> = report.executions.iter().map(|(_, a)| *a).collect();
        if let Some(calls) = report.llm_calls {
            assert_eq!(
                calls,
                report.executions.len() * route.llm_calls_per_execution,
                "every LLM call belongs to a recorded execution, none is spent twice: {ctx}"
            );
        }
        if route.executions_without_fault == 0 {
            assert!(
                report.executions.is_empty()
                    && report.settlements.as_ref().is_none_or(Vec::is_empty),
                "a route that never executes shows zero executions and zero settlements in \
                 every row: {ctx}"
            );
        }

        if let Some(keys) = &report.settlements {
            let mut settled = std::collections::HashSet::new();
            for key in keys {
                assert!(
                    settled.insert(key.clone()),
                    "no SettlementKey is settled twice ({key:?}): {ctx}"
                );
                assert!(
                    attempts.contains(&key.attempt),
                    "a settlement carries the attempt of an execution that made it ({key:?}): {ctx}"
                );
            }
            assert_eq!(
                keys.len(),
                report.executions.len(),
                "one settlement per execution, none without one: {ctx}"
            );
        }

        let at_terminal = n == m.terminal_index;
        if at_terminal {
            assert!(
                report.nacks >= 1,
                "a failed terminal write is nacked for redelivery, never swallowed: {ctx}"
            );
        }
        match (at_terminal, mode) {
            (true, FaultMode::AfterApply) => {
                assert_eq!(
                    report.executions.len(),
                    route.executions_without_fault,
                    "a landed terminal commit is never re-executed: {ctx}"
                );
                assert!(
                    report.acks >= 1,
                    "the stale-message arm acked the redelivery: {ctx}"
                );
                assert_eq!(
                    report.run.attempt, m.attempt,
                    "a stale redelivery does not bump the attempt: {ctx}"
                );
            }
            (true, FaultMode::BeforeApply) => {
                assert_eq!(
                    report.executions.len(),
                    route.executions_without_fault + route.before_apply_extra_executions,
                    "a terminal write that changed nothing re-executes exactly as documented: {ctx}"
                );
                assert_eq!(
                    report.run.attempt,
                    m.attempt + 1,
                    "the redelivery of the still-Running row bumped the attempt: {ctx}"
                );
                if route.before_apply_extra_executions == 1 {
                    let mut expected = m.attempts.clone();
                    expected.push(m.attempt + 1);
                    assert_eq!(
                        attempts, expected,
                        "the extra execution runs under the bumped attempt: {ctx}"
                    );
                }
            }
            (false, _) => {}
        }
        if n == 1 {
            assert_eq!(
                report.executions.len(),
                route.executions_without_fault,
                "a failed claim write executes the run once in total: {ctx}"
            );
        }
    }

    /// A fault-free dry run of the route: measures K, the terminal write's index and the
    /// attempts the route executes under, and checks the baseline itself is clean.
    async fn measure<F, Fut>(route: &Route, build: &F) -> Measured
    where
        F: Fn(Option<usize>, FaultMode) -> Fut,
        Fut: std::future::Future<Output = Cell>,
    {
        let dry = build(None, FaultMode::BeforeApply).await;
        let baseline = drive_to_quiescence(&dry).await;
        let ctx = format!("route={} dry run: {baseline:?}", route.name);
        assert!(baseline.violations.is_empty(), "{ctx}");
        assert_eq!(baseline.run.status, route.expected_status, "{ctx}");
        assert!((route.outcome_present)(&baseline.run), "{ctx}");
        assert_eq!(
            baseline.executions.len(),
            route.executions_without_fault,
            "{ctx}"
        );
        assert_eq!(baseline.nacks, 0, "a fault-free run never nacks: {ctx}");
        assert_eq!(
            baseline.steps, 2,
            "one dispatch, then the empty queue: {ctx}"
        );
        let terminal_index = baseline
            .write_log
            .iter()
            .rposition(|kind| *kind == "transition_with_outcome")
            .map(|index| index + 1)
            .unwrap_or_else(|| panic!("the route makes a terminal write: {ctx}"));
        let measured = Measured {
            k: baseline.writes,
            terminal_index,
            attempts: baseline.executions.iter().map(|(_, a)| *a).collect(),
            attempt: baseline.run.attempt,
            write_log: baseline.write_log.clone(),
        };
        assert!(measured.k >= measured.terminal_index, "{ctx}");
        measured
    }

    /// Sweep a fault over every counted write of a route, in both modes. K and the terminal
    /// write's index are MEASURED by a fault-free dry run of the same scenario, never assumed.
    async fn run_matrix<F, Fut>(route: Route, build: F) -> Measured
    where
        F: Fn(Option<usize>, FaultMode) -> Fut,
        Fut: std::future::Future<Output = Cell>,
    {
        let measured = measure(&route, &build).await;
        for n in 1..=measured.k {
            for mode in [FaultMode::BeforeApply, FaultMode::AfterApply] {
                let cell = build(Some(n), mode).await;
                let report = drive_to_quiescence(&cell).await;
                assert_route_invariants(&report, &route, &measured, n, mode);
            }
        }
        measured
    }

    /// CR-01 (57-REVIEW, D-18 (b)): an agent completion whose terminal write COMMITS but reports
    /// an error emits no terminal event and is nacked; after redelivery the row is `Completed`
    /// with its output, the run executed exactly once, and the redelivery was acked by
    /// `run_once`'s stale-message arm without re-execution.
    #[tokio::test]
    async fn agent_completion_whose_terminal_write_commits_but_errors_keeps_its_outcome_after_redelivery()
     {
        // The dry run's write count: the claim flip is write 1, the terminal write is write 2.
        let mut cell = cell(Some(2), FaultMode::AfterApply).await;

        let first = cell.pool.run_once().await;
        assert!(
            matches!(first, Ok(true)),
            "a failed terminal write nacks and returns Ok(true), got {first:?}"
        );
        let events = drain_events(cell.events.as_mut().expect("the agent cell binds a bus"));
        assert_eq!(terminal_count(&events), 0, "no terminal event: {events:?}");
        assert_eq!(
            (cell.queue.acks(), cell.queue.nacks()),
            (0, 1),
            "nack, never ack"
        );

        let report = drive_to_quiescence(&cell).await;
        assert_eq!(report.run.status, RunStatus::Completed, "{report:?}");
        assert_eq!(
            report.run.output,
            Some(serde_json::Value::String("agent completed".to_string())),
            "the outcome survived the redelivery: {report:?}"
        );
        assert_eq!(
            report.executions.len(),
            1,
            "executed exactly once: {report:?}"
        );
        assert!(
            report.acks >= 1,
            "the stale redelivery was acked: {report:?}"
        );
        assert!(report.violations.is_empty(), "{report:?}");
        drop(cell.bus);
    }

    /// D-18 (a), (b), (c): a fault at EVERY counted write N on the agent completion route, in
    /// BOTH modes, holds every invariant. K is measured by a fault-free dry run, not assumed.
    #[tokio::test]
    async fn agent_completion_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(AGENT_COMPLETION, cell).await;
        assert!(
            measured.k >= 2,
            "the route writes at least claim and terminal: {measured:?}"
        );
    }

    /// T-61-25, D-18 (a), (b), (c): the graph completion route with a priced Paladin node and a
    /// recording Treasurer ledger. A fault at EVERY counted write, in BOTH modes, never settles
    /// a `SettlementKey` twice, never settles under an attempt that did not execute, and (a
    /// graph run's Waypoint being durable) never re-runs the node after a terminal write that
    /// landed OR one that changed nothing: the redelivery resumes the `Completed` Waypoint.
    #[tokio::test]
    async fn graph_completion_fault_matrix_never_settles_a_key_twice() {
        let measured = run_matrix(GRAPH_COMPLETION, graph_completion_cell).await;
        assert!(
            measured.k >= 2,
            "the route writes at least claim and terminal: {measured:?}"
        );
    }

    // --- the other graph routes: matrix tests -------------------------------------------------

    /// The park regression test's spec: the AwaitingInput route over a graph with a node after
    /// the gate (`n0 -> gate -> n1`), so a node that wrongly ran again after the answer, or
    /// before it, would show in the execution log.
    const GRAPH_AWAITING_INPUT_WITH_TAIL: GraphSpec = GraphSpec {
        graph: parking_then_completing_graph,
        ..GRAPH_AWAITING_INPUT
    };

    /// D-04, D-18: graph AwaitingInput park. Every cell holds the D-18 invariants, the park
    /// write's two included: a redelivery restates the durable park Waypoint instead of making
    /// the engine call it would refuse (plan 61-09, D-18 (b) and (c)).
    #[tokio::test]
    async fn graph_awaiting_input_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(GRAPH_AWAITING_INPUT.route, |n, mode| {
            graph_cell(GRAPH_AWAITING_INPUT, n, mode)
        })
        .await;
        assert_eq!(
            measured.write_log,
            ["update_status", "transition_with_outcome"],
            "{measured:?}"
        );
    }

    /// WINDOWS 109 (plan 61-07 finding 1): a park write that fails, in either mode, keeps the
    /// run parked and answerable. Phase A: after redelivery the row is `AwaitingInput` on the
    /// thread's own park Waypoint (still awaiting its one unanswered parley), no node ran twice
    /// and exactly one `awaiting_input` webhook delivery was enqueued (D-20). Phase B: an answer
    /// is accepted by `record_resume`, and the re-enqueued run completes, the node after the
    /// gate having executed exactly once under the attempt `record_resume` returned.
    #[tokio::test]
    async fn graph_awaiting_input_park_write_fault_keeps_the_run_parked_and_answerable() {
        let spec = GRAPH_AWAITING_INPUT_WITH_TAIL;
        let build = |n, mode| graph_cell_with(spec, n, mode, true);
        let measured = measure(&spec.route, &build).await;
        let park = measured.terminal_index;
        assert_eq!(
            measured.write_log[park - 1],
            "transition_with_outcome",
            "{measured:?}"
        );

        for mode in [FaultMode::BeforeApply, FaultMode::AfterApply] {
            let cell = build(Some(park), mode).await;
            let thread_id = ThreadId::new(format!("thread-{}", cell.run_id)).unwrap();
            let store = cell.waypoints.clone().expect("a graph cell has a store");
            let inner = cell.repository.inner();
            let deliveries = cell.deliveries.clone().expect("the cell is webhook-wired");

            // Phase A: the parked run survives its failed park write.
            let report = drive_to_quiescence(&cell).await;
            let ctx = format!("mode={mode:?}, measured={measured:?}, report={report:?}");
            assert!(report.violations.is_empty(), "no read showed Failed: {ctx}");
            assert_eq!(report.run.status, RunStatus::AwaitingInput, "{ctx}");
            let latest = store.latest(&thread_id).await.unwrap().unwrap();
            assert_eq!(
                report.run.final_waypoint_id.as_deref(),
                Some(latest.waypoint_id.to_string().as_str()),
                "the row names the thread's own park Waypoint: {ctx}"
            );
            let WaypointStatus::AwaitingInput { parleys, responses } = &latest.status else {
                panic!("the park Waypoint still awaits input: {ctx}");
            };
            assert_eq!(parleys.len(), 1, "{ctx}");
            assert!(responses.is_empty(), "the parley is unanswered: {ctx}");
            assert_eq!(report.executions.len(), 1, "n0 ran exactly once: {ctx}");
            assert!(report.acks >= 1 && report.nacks >= 1, "{ctx}");
            let expected_attempt = match mode {
                FaultMode::BeforeApply => measured.attempt + 1,
                FaultMode::AfterApply => measured.attempt,
            };
            assert_eq!(report.run.attempt, expected_attempt, "{ctx}");

            let parley_id = parleys[0].parley_id.to_string();
            let page = deliveries
                .list_for_run(&cell.run_id, 10, None)
                .await
                .unwrap();
            assert_eq!(
                page.items.len(),
                1,
                "exactly one awaiting_input delivery: {ctx}"
            );
            assert!(
                matches!(page.items[0].event, RunEventKind::AwaitingInput),
                "{ctx}"
            );
            assert!(
                page.items[0].payload.contains(&parley_id),
                "the delivery carries the unanswered parley: {ctx}"
            );

            // Phase B: the parked run can still be answered, and completes.
            let attempt =
                answer_parked_run(&inner, &store, &cell.queue, &cell.run_id, &thread_id).await;
            let mut calls = 0;
            loop {
                calls += 1;
                assert!(calls <= 4, "the resumed run did not settle: {ctx}");
                match cell.pool.run_once().await {
                    Ok(false) => break,
                    Ok(true) => {}
                    Err(error) => panic!("the fault is spent, yet run_once failed: {error}: {ctx}"),
                }
            }
            let run = inner.get(&cell.run_id).await.unwrap().unwrap();
            assert_eq!(run.status, RunStatus::Completed, "{ctx} / {run:?}");
            assert!(run.final_waypoint_id.is_some(), "{ctx} / {run:?}");
            assert!(run.pending_responses.is_empty(), "{ctx} / {run:?}");
            let executions = cell.executions.lock().expect("mutex poisoned").clone();
            assert_eq!(executions.len(), 2, "n0 once, then n1 once: {ctx}");
            assert_eq!(executions[0], report.executions[0], "{ctx}");
            assert_eq!(
                executions[1],
                (cell.run_id.clone(), attempt),
                "the tail node ran once, under the answers' attempt: {ctx}"
            );
            let page = deliveries
                .list_for_run(&cell.run_id, 10, None)
                .await
                .unwrap();
            assert_eq!(page.items.len(), 1, "still one delivery: {ctx}");
        }
    }

    /// D-20, D-22: a message delivered a second time for an already parked run restates the
    /// park and enqueues a second `awaiting_input` delivery (deliveries are not de-duplicated,
    /// so it is a real second POST). Nothing else moves: same park Waypoint, same attempt, no
    /// node, and the only writes of the second dispatch are the claim flip to `Running` and the
    /// park write back to `AwaitingInput`.
    #[tokio::test]
    async fn graph_awaiting_input_message_delivered_twice_restates_the_park_and_notifies_again() {
        let cell = graph_cell_with(
            GRAPH_AWAITING_INPUT_WITH_TAIL,
            None,
            FaultMode::BeforeApply,
            true,
        )
        .await;
        let thread_id = ThreadId::new(format!("thread-{}", cell.run_id)).unwrap();
        let store = cell.waypoints.clone().expect("a graph cell has a store");
        let inner = cell.repository.inner();
        let deliveries = cell.deliveries.clone().expect("the cell is webhook-wired");

        assert!(cell.pool.run_once().await.unwrap());
        let parked = inner.get(&cell.run_id).await.unwrap().unwrap();
        assert_eq!(parked.status, RunStatus::AwaitingInput, "{parked:?}");
        let park_waypoint = store.latest(&thread_id).await.unwrap().unwrap();
        assert_eq!(
            deliveries
                .list_for_run(&cell.run_id, 10, None)
                .await
                .unwrap()
                .items
                .len(),
            1,
            "the first park notified once"
        );
        assert_eq!(
            cell.repository.write_log(),
            ["update_status", "transition_with_outcome"]
        );

        // The duplicate delivery of the run's message, with no answer recorded.
        cell.queue
            .enqueue(QueuedRun {
                run_id: cell.run_id.clone(),
                thread_id: thread_id.clone(),
                attempt: parked.attempt,
                enqueued_at: chrono::Utc::now(),
            })
            .await
            .unwrap();
        assert!(cell.pool.run_once().await.unwrap());

        let again = inner.get(&cell.run_id).await.unwrap().unwrap();
        assert_eq!(again.status, RunStatus::AwaitingInput, "{again:?}");
        assert_eq!(again.final_waypoint_id, parked.final_waypoint_id);
        assert_eq!(again.attempt, parked.attempt, "no attempt bump: {again:?}");
        let latest = store.latest(&thread_id).await.unwrap().unwrap();
        assert_eq!(latest, park_waypoint, "no new Waypoint was written");
        assert!(matches!(
            latest.status,
            WaypointStatus::AwaitingInput { .. }
        ));
        assert_eq!(
            cell.executions.lock().expect("mutex poisoned").len(),
            1,
            "no node ran on the restated park"
        );

        let page = deliveries
            .list_for_run(&cell.run_id, 10, None)
            .await
            .unwrap();
        assert_eq!(page.items.len(), 2, "D-20: the park is notified again");
        let WaypointStatus::AwaitingInput { parleys, .. } = &latest.status else {
            unreachable!("asserted above");
        };
        let parley_id = parleys[0].parley_id.to_string();
        for delivery in &page.items {
            assert!(matches!(delivery.event, RunEventKind::AwaitingInput));
            assert!(delivery.payload.contains(&parley_id), "{delivery:?}");
        }

        // D-22: the second dispatch wrote exactly the claim flip and the park write.
        assert_eq!(
            cell.repository.write_log(),
            [
                "update_status",
                "transition_with_outcome",
                "update_status",
                "transition_with_outcome"
            ]
        );
        assert!(!cell.pool.run_once().await.unwrap(), "the queue is empty");
    }

    /// Insert `run` and enqueue its pointer, on whatever thread `run` carries.
    async fn submit_run_on_its_thread(
        repository: &Arc<dyn RunRepositoryPort>,
        queue: &Arc<dyn RunQueuePort>,
        run: Run,
    ) {
        repository.insert(&run).await.unwrap();
        queue
            .enqueue(QueuedRun {
                run_id: run.run_id.clone(),
                thread_id: run.thread_id.clone(),
                attempt: 1,
                enqueued_at: chrono::Utc::now(),
            })
            .await
            .unwrap();
    }

    /// WR-01 (phase 61 review), D-21: a redelivery restates a park only when the park is this
    /// run's own. Run A parks on a thread and is then cancelled, so the thread still holds A's
    /// park Waypoint (a Waypoint carries no run id). Run B is submitted on that thread; its
    /// first dispatch is refused by the engine, and a write fault keeps B from being recorded
    /// `Failed` (the terminal write is refused, or the claim write applies and reports an
    /// error), so B is redelivered as `Running`. Before the fix the redelivery read A's park
    /// as B's own and wrote B `AwaitingInput` on A's Waypoint with a webhook carrying A's
    /// parley. After it, B is refused and recorded `Failed` exactly as it would be without the
    /// fault, and A's park is untouched.
    #[tokio::test]
    async fn graph_second_run_on_a_parked_thread_is_not_parked_on_the_first_runs_waypoint() {
        for (fail_nth, mode) in [
            (2, FaultMode::BeforeApply),
            (1, FaultMode::AfterApply),
            (1, FaultMode::BeforeApply),
        ] {
            let ctx = format!("fail_nth={fail_nth}, mode={mode:?}");
            const ASSISTANT: &str = "matrix-graph";
            let repository = Arc::new(FaultInjectingRepository::new(Some(fail_nth), mode));
            let queue = Arc::new(ZeroDelayRequeueQueue::new());
            let repo_port: Arc<dyn RunRepositoryPort> = repository.clone();
            let queue_port: Arc<dyn RunQueuePort> = queue.clone();
            let inner = repository.inner();
            let thread_id = ThreadId::new("thread-shared-by-two-runs").unwrap();
            let assistant = AssistantRef {
                assistant_id: ASSISTANT.to_string(),
                version: 1,
            };

            let run_a = RunId::new_v7();
            let executions: ExecLog = Arc::default();
            let env = NodeEnv {
                repository: inner.clone(),
                run_id: run_a.clone(),
                executions: executions.clone(),
            };
            let store = Arc::new(InMemoryWaypointStore::new());
            let resolver: Arc<dyn AssistantResolver> =
                Arc::new(CodeWorkflowResolver::new().register(ASSISTANT, parking_graph(&env)));
            let engine = Arc::new(WarEngine::new(Arc::new(UnusedPaladinPort), store.clone()));
            let deliveries = Arc::new(InMemoryWebhookDeliveryRepository::new());
            let delivery_port: Arc<dyn WebhookDeliveryRepositoryPort> = deliveries.clone();
            let pool = RunWorkerPool::new(
                engine,
                store.clone(),
                repo_port.clone(),
                queue_port.clone(),
                resolver,
                Duration::from_secs(30),
            )
            .with_webhook_deliveries(delivery_port);

            // Run A parks, then is cancelled: terminal, but the thread keeps A's park Waypoint.
            submit_run_on_its_thread(
                &repo_port,
                &queue_port,
                Run::new(
                    run_a.clone(),
                    thread_id.clone(),
                    assistant.clone(),
                    serde_json::json!({}),
                ),
            )
            .await;
            assert!(pool.run_once().await.unwrap(), "{ctx}");
            let parked = inner.get(&run_a).await.unwrap().unwrap();
            assert_eq!(
                parked.status,
                RunStatus::AwaitingInput,
                "{ctx} / {parked:?}"
            );
            inner
                .update_status(
                    &run_a,
                    RunStatus::AwaitingInput,
                    RunStatus::Cancelled,
                    chrono::Utc::now(),
                )
                .await
                .unwrap();
            let park_of_a = store.latest(&thread_id).await.unwrap().unwrap();
            assert!(
                matches!(park_of_a.status, WaypointStatus::AwaitingInput { .. }),
                "{ctx}"
            );

            // Run B on the same thread, subscribed to `awaiting_input`.
            let run_b = RunId::new_v7();
            submit_run_on_its_thread(
                &repo_port,
                &queue_port,
                Run::new(
                    run_b.clone(),
                    thread_id.clone(),
                    assistant,
                    serde_json::json!({}),
                )
                .with_webhook(WebhookSpec {
                    url: "https://example.com/hook".to_string(),
                    secret: None,
                    events: vec![RunEventKind::AwaitingInput],
                }),
            )
            .await;

            // Drive B (and only B) to quiescence under the fault, nacking a lease a failed
            // `run_once` leaves behind, as the queue's own expiry would.
            repository.arm();
            let mut calls = 0;
            loop {
                calls += 1;
                assert!(calls <= 6, "B did not settle: {ctx}");
                match pool.run_once().await {
                    Ok(false) => break,
                    Ok(true) => {}
                    Err(_) => queue.nack_last_lease().await,
                }
            }

            let b = inner.get(&run_b).await.unwrap().unwrap();
            assert_eq!(
                b.status,
                RunStatus::Failed,
                "B is refused on A's parked thread, not parked on A's Waypoint: {ctx} / {b:?}"
            );
            assert!(
                b.error.as_deref().is_some_and(|error| {
                    error.contains("awaiting input and cannot be resumed with plain `resume`")
                }),
                "the engine's refusal is B's error: {ctx} / {b:?}"
            );
            assert_eq!(b.final_waypoint_id, None, "{ctx} / {b:?}");
            assert_eq!(
                store.latest(&thread_id).await.unwrap().unwrap(),
                park_of_a,
                "A's park Waypoint is unchanged: {ctx}"
            );
            let a = inner.get(&run_a).await.unwrap().unwrap();
            assert_eq!(a.status, RunStatus::Cancelled, "{ctx} / {a:?}");
            assert_eq!(
                executions.lock().expect("mutex poisoned").len(),
                1,
                "only A's n0 ever ran: {ctx}"
            );
            let page = deliveries.list_for_run(&run_b, 10, None).await.unwrap();
            assert!(
                page.items.is_empty(),
                "no awaiting_input delivery for B: {ctx} / {:?}",
                page.items
            );
        }
    }

    /// D-04, D-18: graph resume-with-answers. Every cell holds the D-18 invariants, the clear
    /// write failing before it applies included: the redelivery finds the answers already
    /// consumed by the completed thread and completes the run from its durable Waypoint (plan
    /// 61-09). The clear write failing AFTER it applied is asserted as observed: the run
    /// completes, the node `n1` executes exactly once (under attempt 2), and the redelivery runs
    /// under attempt 3 and acks as a `Completed` resume with no further execution.
    #[tokio::test]
    async fn graph_resume_with_answers_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(GRAPH_RESUME_WITH_ANSWERS.route, |n, mode| {
            graph_cell(GRAPH_RESUME_WITH_ANSWERS, n, mode)
        })
        .await;
        assert_eq!(
            measured.write_log,
            [
                "update_status",
                "clear_pending_responses",
                "transition_with_outcome"
            ],
            "{measured:?}"
        );
        assert_eq!(measured.attempts, [2], "{measured:?}");

        // The AfterApply clear cell, as observed.
        let n = 2;
        let cell = graph_cell(GRAPH_RESUME_WITH_ANSWERS, Some(n), FaultMode::AfterApply).await;
        let report = drive_to_quiescence(&cell).await;
        assert_eq!(
            report.write_log[n - 1],
            "clear_pending_responses",
            "{report:?}"
        );
        assert_eq!(report.run.status, RunStatus::Completed, "{report:?}");
        assert!(report.run.pending_responses.is_empty(), "{report:?}");
        assert_eq!(
            report
                .executions
                .iter()
                .map(|(_, a)| *a)
                .collect::<Vec<_>>(),
            [2],
            "the tail node ran exactly once, under the answers' attempt: {report:?}"
        );
        assert_eq!(
            report.run.attempt, 3,
            "the redelivery bumped once: {report:?}"
        );
    }

    /// WINDOWS 110 (plan 61-07 finding 2): a `clear_pending_responses` write that changed
    /// nothing, after the resume already completed the thread, no longer fails the run. The
    /// redelivery sees the answers were consumed and completes the run from the thread's
    /// `Completed` Waypoint, running no node: the row ends `Completed` with its Waypoint id and
    /// no pending answers, the node after the gate ran once (under attempt 2), and the row's
    /// attempt is 3.
    #[tokio::test]
    async fn graph_resume_clear_write_fault_before_apply_completes_the_run() {
        let spec = GRAPH_RESUME_WITH_ANSWERS;
        let build = |n, mode| graph_cell(spec, n, mode);
        let measured = measure(&spec.route, &build).await;
        let clear = measured
            .write_log
            .iter()
            .position(|write| *write == "clear_pending_responses")
            .map(|index| index + 1)
            .expect("the resume route makes the clear write");
        let cell = build(Some(clear), FaultMode::BeforeApply).await;
        let thread_id = ThreadId::new(format!("thread-{}", cell.run_id)).unwrap();
        let store = cell.waypoints.clone().expect("a graph cell has a store");

        let report = drive_to_quiescence(&cell).await;
        let ctx = format!("measured={measured:?}, report={report:?}");
        assert_eq!(
            report.write_log[clear - 1],
            "clear_pending_responses",
            "{ctx}"
        );
        assert!(report.violations.is_empty(), "no read showed Failed: {ctx}");
        assert_eq!(report.run.status, RunStatus::Completed, "{ctx}");
        let latest = store.latest(&thread_id).await.unwrap().unwrap();
        assert!(
            matches!(latest.status, WaypointStatus::Completed),
            "the thread's latest Waypoint is Completed: {ctx}"
        );
        assert_eq!(
            report.run.final_waypoint_id.as_deref(),
            Some(latest.waypoint_id.to_string().as_str()),
            "the row names the thread's own Completed Waypoint: {ctx}"
        );
        assert!(report.run.pending_responses.is_empty(), "{ctx}");
        assert_eq!(
            report
                .executions
                .iter()
                .map(|(_, a)| *a)
                .collect::<Vec<_>>(),
            [2],
            "the node after the gate ran once, under the answers' attempt: {ctx}"
        );
        assert_eq!(report.run.attempt, 3, "{ctx}");
        assert!(report.acks >= 1 && report.nacks >= 1, "{ctx}");
    }

    /// Plan 61-09, same class as WINDOWS 110, proven and not argued: a resume that consumes its
    /// answers and then parks on a SECOND gate holds the D-18 invariants at every counted write
    /// (claim, clear, park) in both fault modes. The clear write failing before it applies is
    /// the cell where the redelivery's pending answers belong to the FIRST park while the
    /// thread's latest Waypoint awaits input on the second: handing the engine those answers
    /// again would be refused as an unknown parley, so the answers' parley ids, not the
    /// Waypoint's status, decide that they were consumed.
    #[tokio::test]
    async fn graph_resume_into_a_second_park_fault_matrix_holds_the_d18_invariants() {
        let spec = GRAPH_RESUME_INTO_SECOND_PARK;
        let measured = run_matrix(spec.route, |n, mode| graph_cell(spec, n, mode)).await;
        assert_eq!(
            measured.write_log,
            [
                "update_status",
                "clear_pending_responses",
                "transition_with_outcome"
            ],
            "{measured:?}"
        );
        assert_eq!(measured.attempts, [2], "{measured:?}");

        // The clear write failing before it applies, as observed: the row ends parked on the
        // SECOND park's Waypoint, with its answers cleared and one execution.
        let clear = 2;
        let cell = graph_cell(spec, Some(clear), FaultMode::BeforeApply).await;
        let thread_id = ThreadId::new(format!("thread-{}", cell.run_id)).unwrap();
        let store = cell.waypoints.clone().expect("a graph cell has a store");
        let report = drive_to_quiescence(&cell).await;
        let ctx = format!("measured={measured:?}, report={report:?}");
        assert_eq!(
            report.write_log[clear - 1],
            "clear_pending_responses",
            "{ctx}"
        );
        assert_eq!(report.run.status, RunStatus::AwaitingInput, "{ctx}");
        let latest = store.latest(&thread_id).await.unwrap().unwrap();
        let WaypointStatus::AwaitingInput { parleys, responses } = &latest.status else {
            panic!("the second park's Waypoint awaits input: {ctx}");
        };
        assert_eq!(parleys.len(), 1, "{ctx}");
        assert!(
            responses.is_empty(),
            "the second parley is unanswered: {ctx}"
        );
        assert_eq!(
            report.run.final_waypoint_id.as_deref(),
            Some(latest.waypoint_id.to_string().as_str()),
            "the row names the second park's Waypoint: {ctx}"
        );
        assert!(report.run.pending_responses.is_empty(), "{ctx}");
        assert_eq!(report.executions.len(), 1, "{ctx}");
    }

    /// D-04, D-18: graph cancelled. The halting arm's one atomic write; zero executions in every
    /// row (the engine halts at its first boundary); both modes at both writes.
    #[tokio::test]
    async fn graph_cancelled_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(GRAPH_CANCELLED.route, |n, mode| {
            graph_cell(GRAPH_CANCELLED, n, mode)
        })
        .await;
        assert_eq!(measured.k, 2, "{measured:?}");
    }

    /// D-04, D-18: graph spend halt. The halting arm writes `Halted` and its typed reason in one
    /// atomic write; zero executions and a reason on every row that shows `Halted`.
    #[tokio::test]
    async fn graph_spend_halt_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(GRAPH_SPEND_HALT.route, |n, mode| {
            graph_cell(GRAPH_SPEND_HALT, n, mode)
        })
        .await;
        assert_eq!(measured.k, 2, "{measured:?}");
    }

    /// D-04, D-18: graph engine failure through `record_engine_failure` and `persist_failure`:
    /// the engine rejects the graph before any Waypoint exists, so the redelivery fails the same
    /// way and ends `Failed` with the error text; no node ever executes.
    #[tokio::test]
    async fn graph_engine_failure_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(GRAPH_ENGINE_FAILURE.route, |n, mode| {
            graph_cell(GRAPH_ENGINE_FAILURE, n, mode)
        })
        .await;
        assert_eq!(measured.k, 2, "{measured:?}");
    }

    /// D-04, D-18: corrupt fork. The stored fork point does not parse, the engine is never
    /// asked to run, and the run ends `Failed` with a "corrupt fork_from" error in every row.
    #[tokio::test]
    async fn corrupt_fork_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(CORRUPT_FORK.route, |n, mode| {
            graph_cell(CORRUPT_FORK, n, mode)
        })
        .await;
        assert_eq!(measured.k, 2, "{measured:?}");
    }

    // --- the agent routes: matrix tests ---------------------------------------------------------

    /// D-04, D-18: agent failure. A fault at every counted write in both modes; the redelivery
    /// after a terminal write that changed nothing runs the agent once more under the bumped
    /// attempt (an agent run has no Waypoint), and one after a write that landed does not.
    #[tokio::test]
    async fn agent_failure_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(AGENT_FAILURE, |n, mode| {
            agent_cell(AGENT_FAILURE, true, n, mode)
        })
        .await;
        assert_eq!(measured.k, 2, "{measured:?}");
    }

    /// D-04, D-18: agent budget halt at dispatch. The allowance is already spent when the run
    /// dispatches: zero executions and zero LLM calls in every row, `Halted` with its typed
    /// reason in every final state.
    #[tokio::test]
    async fn agent_budget_halt_at_dispatch_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(AGENT_BUDGET_HALT_AT_DISPATCH, |n, mode| {
            agent_budget_cell(AGENT_BUDGET_HALT_AT_DISPATCH, true, n, mode)
        })
        .await;
        assert_eq!(measured.k, 2, "{measured:?}");
    }

    /// D-04, D-18: agent derived-budget halt after a call. One execution makes two LLM calls and
    /// is then cut; the halt keeps the partial output. A terminal write that landed never
    /// re-calls the LLM (exactly 2 calls), and one that changed nothing re-runs the agent once
    /// under the bumped attempt (exactly 4 calls), never more.
    #[tokio::test]
    async fn agent_budget_halt_after_a_call_fault_matrix_holds_the_d18_invariants() {
        let measured = run_matrix(AGENT_BUDGET_HALT_AFTER_CALL, |n, mode| {
            agent_budget_cell(AGENT_BUDGET_HALT_AFTER_CALL, false, n, mode)
        })
        .await;
        assert_eq!(measured.k, 2, "{measured:?}");
    }

    /// D-18 (b): an agent completion whose terminal write COMMITS and whose `ack` then fails.
    /// `run_once` returns the queue error (no nack after a failed ack, as today), the harness
    /// nacks the leftover lease, and the redelivery is acked by the stale-message arm: exactly
    /// one execution, the row `Completed` with its output.
    #[tokio::test]
    async fn agent_completion_whose_ack_fails_is_not_re_executed() {
        let cell = cell(None, FaultMode::BeforeApply).await;
        cell.queue.fail_next_ack();

        let first = cell.pool.run_once().await;
        assert!(
            first.is_err(),
            "the failed ack propagates and is not nacked by run_once, got {first:?}"
        );
        assert_eq!(cell.queue.nacks(), 0, "no nack after a failed ack");
        let committed = cell
            .repository
            .inner()
            .get(&cell.run_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            committed.status,
            RunStatus::Completed,
            "the write committed"
        );
        cell.queue.nack_last_lease().await;

        let report = drive_to_quiescence(&cell).await;
        assert_eq!(report.run.status, RunStatus::Completed, "{report:?}");
        assert_eq!(
            report.run.output,
            Some(serde_json::Value::String("agent completed".to_string())),
            "{report:?}"
        );
        assert_eq!(
            report.executions.len(),
            1,
            "executed exactly once: {report:?}"
        );
        assert_eq!(
            report.run.attempt, 1,
            "a stale redelivery never bumps: {report:?}"
        );
        assert!(report.violations.is_empty(), "{report:?}");
        assert_eq!(
            report.acks, 2,
            "the failed ack and the stale-message ack: {report:?}"
        );
        assert_eq!(report.nacks, 1, "only the harness's nack: {report:?}");
    }
}
