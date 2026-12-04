//! Cross-instance cancellation proof (27-07 Task 2, D-14/D-15/D-16,
//! PLAT-FR-04): `cross_instance_cancel_probe` proves a flag written through
//! ONE instance's repository handle halts a run executing on ANOTHER
//! instance at its next superstep boundary; `local_cancel_signals_token`
//! proves the same-instance fast path is instant, bypassing the probe's
//! debounce window entirely.
//!
//! Tier 1 per D-51: `SqliteRunRepository`/`SqliteWaypointStore` over a real
//! on-disk temp file (never `:memory:` -- these tests need the SAME
//! database observed from two logically separate service/pool instances,
//! which is the point: the durable flag, not an in-process shortcut, is
//! what reaches the other instance), no Docker.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;

use paladin_battalion::engine::{
    EdgeSpec, EngineLimits, NodeContext, NodeSpec, StateNode, StateNodeError, WarEngine, WarGraph,
};
use paladin_core::platform::container::battlefield::{Battlefield, BattlefieldSchema, StateDelta};
use paladin_core::platform::container::directive::Directive;
use paladin_core::platform::container::execution_result::PaladinResult;
use paladin_core::platform::container::paladin::Paladin;
use paladin_core::platform::container::paladin_error::PaladinError;
use paladin_core::platform::container::run::{
    AssistantRef, Run, RunId, RunStatus, RunStreamEventKind,
};
use paladin_core::platform::container::waypoint::{NodeId, ThreadId, WaypointStatus};
use paladin_ports::input::run_submission_port::RunSubmissionPort;
use paladin_ports::output::paladin_port::{PaladinPort, PaladinStream};
use paladin_ports::output::run_queue_port::{QueuedRun, RunQueuePort};
use paladin_ports::output::run_repository_port::RunRepositoryPort;
use paladin_ports::output::waypoint_port::WaypointPort;
use paladin_storage::run::sqlite::SqliteRunRepository;
use paladin_storage::run_queue::in_memory::InMemoryRunQueue;
use paladin_storage::waypoint::sqlite::SqliteWaypointStore;

use super::events::RunEventBus;
use super::resolver::{AssistantResolver, CodeWorkflowResolver};
use super::submission::RunSubmissionService;
use super::worker::RunWorkerPool;

/// A [`PaladinPort`] that must never be called -- every graph in this module
/// is Function-only (mirrors `worker_tests.rs`'s `UnusedPaladinPort`
/// precedent).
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

/// A [`StateNode`] that sleeps `delay` then completes -- the slow node
/// instrument (mirrors `worker_tests.rs`'s `DelayedCountingNode`, minus the
/// counter this module's tests do not need).
struct SlowNode {
    delay: Duration,
}

#[async_trait]
impl StateNode for SlowNode {
    async fn run(
        &self,
        _state: &Battlefield,
        _ctx: &NodeContext,
    ) -> Result<Directive, StateNodeError> {
        tokio::time::sleep(self.delay).await;
        Ok(StateDelta::new().into())
    }
}

/// Build a linear `count`-node chain (`n0 -> n1 -> ... -> n{count-1}`), each
/// node sleeping `delay` before completing -- one node dispatched per
/// superstep.
fn build_slow_chain_graph(count: usize, delay: Duration) -> Arc<WarGraph> {
    let mut graph = WarGraph::new(BattlefieldSchema::new(vec![]), EngineLimits::default());
    let ids: Vec<NodeId> = (0..count).map(|i| NodeId::new(format!("n{i}"))).collect();
    for id in &ids {
        graph.add_node(id.clone(), NodeSpec::Function(Arc::new(SlowNode { delay })));
    }
    for pair in ids.windows(2) {
        graph.add_edge(EdgeSpec {
            from: pair[0].clone(),
            to: pair[1].clone(),
            condition: None,
        });
    }
    graph.add_entry(ids[0].clone());
    Arc::new(graph)
}

/// A level-triggered two-way gate between a test body and the one
/// [`GatedSlowNode`] that holds a run in flight (D-16, FIXES-10).
///
/// `entered` tells the test the run is provably inside the gated node;
/// `release` lets the node continue once the test has finished its
/// `cancel()` call. Both are semaphores, not `Notify`: a permit added before
/// the other side starts waiting is kept, whereas an edge-triggered wake-up
/// that nobody is yet waiting on would be silently lost. The run therefore cannot
/// reach a terminal state before `cancel()` returns, so the test never races
/// the run's own completion.
struct RunGate {
    entered: tokio::sync::Semaphore,
    release: tokio::sync::Semaphore,
}

impl RunGate {
    /// A fresh gate: nothing entered yet, nothing released yet.
    fn new() -> Arc<Self> {
        Arc::new(Self {
            entered: tokio::sync::Semaphore::new(0),
            release: tokio::sync::Semaphore::new(0),
        })
    }

    /// Wait until the gated node has been dispatched and is holding the run.
    async fn wait_entered(&self) {
        self.entered
            .acquire()
            .await
            .expect("the entered semaphore is never closed")
            .forget();
    }

    /// Let the gated node continue.
    fn release(&self) {
        self.release.add_permits(1);
    }
}

/// A [`StateNode`] that, on its FIRST dispatch only, signals the test it has
/// been entered and then parks until the test releases it, and on every
/// dispatch waits `delay` like [`SlowNode`]. The `delay` is the run's
/// simulated work, not a test-side wait.
struct GatedSlowNode {
    delay: Duration,
    gate: Arc<RunGate>,
    first: std::sync::atomic::AtomicBool,
}

#[async_trait]
impl StateNode for GatedSlowNode {
    async fn run(
        &self,
        _state: &Battlefield,
        _ctx: &NodeContext,
    ) -> Result<Directive, StateNodeError> {
        if self.first.swap(false, std::sync::atomic::Ordering::SeqCst) {
            self.gate.entered.add_permits(1);
            self.gate
                .release
                .acquire()
                .await
                .map_err(|e| StateNodeError(format!("run gate closed: {e}")))?
                .forget();
        }
        tokio::time::sleep(self.delay).await;
        Ok(StateDelta::new().into())
    }
}

/// Like [`build_slow_chain_graph`], but node `n{gated_index}` is a
/// [`GatedSlowNode`] holding the run on `gate`; every other node is a
/// [`SlowNode`] with the same `delay`.
fn build_gated_slow_chain_graph(
    count: usize,
    delay: Duration,
    gated_index: usize,
    gate: Arc<RunGate>,
) -> Arc<WarGraph> {
    let mut graph = WarGraph::new(BattlefieldSchema::new(vec![]), EngineLimits::default());
    let ids: Vec<NodeId> = (0..count).map(|i| NodeId::new(format!("n{i}"))).collect();
    for (i, id) in ids.iter().enumerate() {
        let node: Arc<dyn StateNode> = if i == gated_index {
            Arc::new(GatedSlowNode {
                delay,
                gate: gate.clone(),
                first: std::sync::atomic::AtomicBool::new(true),
            })
        } else {
            Arc::new(SlowNode { delay })
        };
        graph.add_node(id.clone(), NodeSpec::Function(node));
    }
    for pair in ids.windows(2) {
        graph.add_edge(EdgeSpec {
            from: pair[0].clone(),
            to: pair[1].clone(),
            condition: None,
        });
    }
    graph.add_entry(ids[0].clone());
    Arc::new(graph)
}

/// Insert a fresh `Queued` run against `assistant_id` on a fresh thread and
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

/// A fresh on-disk SQLite URL under the system temp dir, cleaned up by the
/// caller (best-effort; `#[tokio::test]` leaves stray files on panic, but
/// never on a normal pass).
fn temp_sqlite_url(label: &str) -> (std::path::PathBuf, String) {
    let path = std::env::temp_dir().join(format!(
        "paladin_cancel_test_{label}_{}.sqlite",
        uuid::Uuid::new_v4()
    ));
    let url = format!("sqlite://{}", path.display());
    (path, url)
}

fn cleanup(path: &std::path::PathBuf) {
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(format!("{}-wal", path.display()));
    let _ = std::fs::remove_file(format!("{}-shm", path.display()));
}

/// Build a per-run engine factory over `waypoint_store` -- the base piece
/// `RunWorkerPool::with_engine_factory` needs. The pool itself attaches
/// `with_cancellation_probe` (when `with_cancellation_probing` was called)
/// on top of what this closure returns; the closure only needs to wire the
/// per-run `CancellationToken`.
fn engine_factory(
    waypoint_store: Arc<SqliteWaypointStore>,
) -> Arc<dyn Fn(CancellationToken) -> WarEngine<SqliteWaypointStore> + Send + Sync> {
    Arc::new(move |token| {
        WarEngine::new(Arc::new(UnusedPaladinPort), waypoint_store.clone())
            .with_cancellation_token(token)
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn cross_instance_cancel_probe() {
    // No wall-clock bound by design (D-16): the gate below, not a timer, is
    // the correctness mechanism -- the run cannot finish before `cancel()`
    // returns. A genuine hang is bounded by the CI job timeout.
    let (repo_path, repo_url) = temp_sqlite_url("repo");
    let (wp_path, wp_url) = temp_sqlite_url("waypoint");

    let repository: Arc<dyn RunRepositoryPort> =
        Arc::new(SqliteRunRepository::new(&repo_url).await.unwrap());
    let waypoint_store = Arc::new(SqliteWaypointStore::new(&wp_url).await.unwrap());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());

    // `n1` (dispatched in superstep 2) holds the run until the test
    // releases the gate after `cancel()` returned. Gating `n1` keeps the
    // old wait condition, "the first Waypoint durably exists (superstep 1
    // complete)", because superstep 1 checkpoints before superstep 2
    // dispatches.
    //
    // INVARIANT: every node's delay (including the gated one after
    // release) stays LARGER than `min_probe_interval` below. The probe
    // caches its answer, `false` included, for `min_probe_interval`, and
    // the engine consults it at each superstep boundary; the cached
    // `false` read at the top of superstep 2 must have expired by the
    // next boundary. Instant later nodes would let the run finish inside
    // the cache window and complete instead of cancelling (61-RESEARCH R6).
    let gate = RunGate::new();
    let graph = build_gated_slow_chain_graph(6, Duration::from_millis(200), 1, gate.clone());
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("slow-chain", graph));

    // D-15: a short debounce so A's own periodic boundary checks (one
    // per ~200ms superstep) always see a fresh read well past the
    // debounce window.
    let min_probe_interval = Duration::from_millis(50);

    let base_engine_a = Arc::new(WarEngine::new(
        Arc::new(UnusedPaladinPort),
        waypoint_store.clone(),
    ));
    let pool_a = Arc::new(
        RunWorkerPool::new(
            base_engine_a,
            waypoint_store.clone(),
            repository.clone(),
            queue.clone(),
            resolver.clone(),
            Duration::from_secs(30),
        )
        .with_engine_factory(engine_factory(waypoint_store.clone()))
        .with_cancellation_probing(min_probe_interval),
    );

    let base_engine_b = Arc::new(WarEngine::new(
        Arc::new(UnusedPaladinPort),
        waypoint_store.clone(),
    ));
    // B's pool is constructed but NEVER dequeues/dispatches anything --
    // its own `local_tokens()` stays empty for the whole test, which is
    // exactly what proves `was_local == false` below: B is a
    // logically separate instance that never locally touched this run.
    let pool_b = RunWorkerPool::new(
        base_engine_b,
        waypoint_store.clone(),
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    )
    .with_engine_factory(engine_factory(waypoint_store.clone()))
    .with_cancellation_probing(min_probe_interval);

    let service_b = RunSubmissionService::new(
        repository.clone(),
        queue.clone(),
        Arc::new(CodeWorkflowResolver::new()),
    )
    .with_local_tokens(pool_b.local_tokens());

    let (run_id, thread_id) = submit(&repository, &queue, "slow-chain").await;

    let pool_a_run = Arc::clone(&pool_a);
    let run_task = tokio::spawn(async move { pool_a_run.run_once().await });

    // The gated node is in flight: superstep 1 has durably checkpointed
    // and the run cannot reach a terminal state until released.
    gate.wait_entered().await;

    let cancel_outcome = service_b.cancel(&run_id, None).await.unwrap();
    assert!(
        !cancel_outcome.was_local,
        "instance B never dispatched this run locally -- was_local must be false"
    );
    assert_eq!(cancel_outcome.status, RunStatus::Running);
    gate.release();

    let processed = run_task
        .await
        .expect("pool A's run_once task must not panic")
        .unwrap();
    assert!(
        processed,
        "pool A must process the run to a terminal outcome"
    );

    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(
        run.status,
        RunStatus::Cancelled,
        "the run must be recorded Cancelled -- the caller explicitly asked for this (D-16)"
    );

    let latest = waypoint_store.latest(&thread_id).await.unwrap().unwrap();
    assert_eq!(
        latest.status,
        WaypointStatus::Halted,
        "the LATEST waypoint must be Halted -- the waypoint halted, the run was cancelled"
    );

    assert_eq!(
        queue.depth().await.unwrap(),
        0,
        "the queue message must be acked, not left in flight"
    );

    let history = waypoint_store
        .history(&thread_id, None, None)
        .await
        .unwrap();
    assert!(
        (history.len() as u64) < 6,
        "the cancel must stop the run before all 6 supersteps run, got {} waypoints",
        history.len()
    );

    cleanup(&repo_path);
    cleanup(&wp_path);
}

#[tokio::test(flavor = "multi_thread")]
async fn local_cancel_signals_token() {
    // No wall-clock bound by design (D-16): the gate below, not a timer, is
    // the correctness mechanism -- the run cannot finish before `cancel()`
    // returns. A genuine hang is bounded by the CI job timeout.
    let (repo_path, repo_url) = temp_sqlite_url("repo-local");
    let (wp_path, wp_url) = temp_sqlite_url("waypoint-local");

    let repository: Arc<dyn RunRepositoryPort> =
        Arc::new(SqliteRunRepository::new(&repo_url).await.unwrap());
    let waypoint_store = Arc::new(SqliteWaypointStore::new(&wp_url).await.unwrap());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());

    // `n0` holds the run in flight until the test releases the gate
    // after `cancel()` has returned.
    let gate = RunGate::new();
    let graph = build_gated_slow_chain_graph(6, Duration::from_millis(200), 0, gate.clone());
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("slow-chain", graph));

    // A long debounce -- if cancellation reached the run through the
    // probe's own repository read, the run would keep executing well
    // past this test's timeout. The token path must not wait for it.
    let base_engine = Arc::new(WarEngine::new(
        Arc::new(UnusedPaladinPort),
        waypoint_store.clone(),
    ));
    let pool = Arc::new(
        RunWorkerPool::new(
            base_engine,
            waypoint_store.clone(),
            repository.clone(),
            queue.clone(),
            resolver,
            Duration::from_secs(30),
        )
        .with_engine_factory(engine_factory(waypoint_store.clone()))
        .with_cancellation_probing(Duration::from_secs(60)),
    );

    let service = RunSubmissionService::new(
        repository.clone(),
        queue.clone(),
        Arc::new(CodeWorkflowResolver::new()),
    )
    .with_local_tokens(pool.local_tokens());

    let (run_id, thread_id) = submit(&repository, &queue, "slow-chain").await;

    let tokens = pool.local_tokens();
    let pool_run = Arc::clone(&pool);
    let run_task = tokio::spawn(async move { pool_run.run_once().await });

    // The gated node has been dispatched: the run is provably in flight
    // and, because the engine registers the token before dispatching the
    // first node, the local token is registered.
    gate.wait_entered().await;
    assert!(
        tokens.is_registered(&run_id).await,
        "the local token is registered before the first node is dispatched"
    );

    let cancel_outcome = service.cancel(&run_id, None).await.unwrap();
    assert!(
        cancel_outcome.was_local,
        "this instance IS the one dispatching the run -- was_local must be true"
    );
    // Only now may the run proceed: it cannot have reached a terminal
    // state before `cancel()` returned.
    gate.release();

    let processed = run_task
        .await
        .expect("pool's run_once task must not panic")
        .unwrap();
    assert!(processed);

    let run = repository.get(&run_id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Cancelled);

    let history = waypoint_store
        .history(&thread_id, None, None)
        .await
        .unwrap();
    assert!(
        (history.len() as u64) < 6,
        "the local token halt must stop the run well before all 6 supersteps run, got {} \
         waypoints",
        history.len()
    );

    cleanup(&repo_path);
    cleanup(&wp_path);
}

#[tokio::test]
async fn cancel_is_idempotent_on_a_non_terminal_run() {
    let repository: Arc<dyn RunRepositoryPort> =
        Arc::new(paladin_storage::run::in_memory::InMemoryRunRepository::new());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());
    let resolver: Arc<dyn AssistantResolver> = Arc::new(CodeWorkflowResolver::new());
    let service = RunSubmissionService::new(repository.clone(), queue.clone(), resolver);

    let (run_id, _thread_id) = submit(&repository, &queue, "unused").await;

    let first = service.cancel(&run_id, None).await.unwrap();
    assert!(!first.was_local, "no worker pool is wired -- always false");
    let second = service.cancel(&run_id, None).await.unwrap();
    assert_eq!(
        first.status, second.status,
        "calling cancel twice on a non-terminal run must be Ok both times with the same status"
    );
}

// --- The live `done` for a caller cancel (PLAT-09, D-14, G1a, G1b) ---------------------------

/// Which route a caller's cancel takes to the run.
#[derive(Clone, Copy)]
enum CancelRoute {
    /// Through the instance that dispatches the run: only its child token fires, and the pool has
    /// NO durable-flag probing wired -- the per-run probe alone must report a caller cancel.
    SameInstance,
    /// Through another instance: only the durable flag is written, and the debounced probe must
    /// observe it.
    CrossInstance,
}

/// Run a slow chain through a real pool wired to a live bus, cancel it once it is visibly going
/// by `route`, and return the live terminal event's payload with the run row's final status.
async fn cancel_and_capture_done(route: CancelRoute) -> (serde_json::Value, RunStatus) {
    let (repo_path, repo_url) = temp_sqlite_url("repo-live-done");
    let (wp_path, wp_url) = temp_sqlite_url("waypoint-live-done");

    let repository: Arc<dyn RunRepositoryPort> =
        Arc::new(SqliteRunRepository::new(&repo_url).await.unwrap());
    let waypoint_store = Arc::new(SqliteWaypointStore::new(&wp_url).await.unwrap());
    let queue: Arc<dyn RunQueuePort> = Arc::new(InMemoryRunQueue::new());

    let graph = build_slow_chain_graph(6, Duration::from_millis(100));
    let resolver: Arc<dyn AssistantResolver> =
        Arc::new(CodeWorkflowResolver::new().register("slow-chain", graph));

    let bus = Arc::new(RunEventBus::new());
    let base_engine = Arc::new(WarEngine::new(
        Arc::new(UnusedPaladinPort),
        waypoint_store.clone(),
    ));
    let mut pool = RunWorkerPool::new(
        base_engine,
        waypoint_store.clone(),
        repository.clone(),
        queue.clone(),
        resolver,
        Duration::from_secs(30),
    )
    .with_engine_factory(engine_factory(waypoint_store.clone()))
    .with_event_bus(bus.clone());
    if matches!(route, CancelRoute::CrossInstance) {
        pool = pool.with_cancellation_probing(Duration::from_millis(50));
    }

    let mut service = RunSubmissionService::new(
        repository.clone(),
        queue.clone(),
        Arc::new(CodeWorkflowResolver::new()),
    );
    if matches!(route, CancelRoute::SameInstance) {
        service = service.with_local_tokens(pool.local_tokens());
    }

    let (run_id, thread_id) = submit(&repository, &queue, "slow-chain").await;
    // Subscribe BEFORE dispatch: a broadcast never buffers for a late subscriber.
    bus.bind(thread_id, run_id.clone()).await;
    let mut rx = bus.subscribe(&run_id).await.expect("bus must be bound");
    let run_task = tokio::spawn(async move { pool.run_once().await });

    let mut cancelled = false;
    let mut terminal = None;
    loop {
        match rx.recv().await {
            Ok(event) => {
                if !cancelled && event.kind == RunStreamEventKind::Superstep {
                    cancelled = true;
                    let outcome = service.cancel(&run_id, None).await.unwrap();
                    assert_eq!(
                        outcome.was_local,
                        matches!(route, CancelRoute::SameInstance),
                        "was_local must follow the route"
                    );
                }
                if matches!(
                    event.kind,
                    RunStreamEventKind::Done | RunStreamEventKind::Error
                ) {
                    terminal = Some(event.payload);
                    break;
                }
            }
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
            Err(broadcast::error::RecvError::Closed) => break,
        }
    }
    assert!(run_task.await.unwrap().unwrap());
    let terminal = terminal.expect("the live stream must end with a terminal event");

    // The engine's `done` can precede the row's status write: poll the row to terminal.
    let status = loop {
        let run = repository.get(&run_id).await.unwrap().unwrap();
        if run.status.is_terminal() {
            break run.status;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    cleanup(&repo_path);
    cleanup(&wp_path);
    (terminal, status)
}

/// D-14, G1b: a caller cancel through the dispatching instance streams `done` with status
/// `cancelled` (it said `halted` before the per-run probe), names no halt reason, and the row is
/// `Cancelled` -- even with no durable-flag probing wired.
#[tokio::test(flavor = "multi_thread")]
async fn same_instance_cancel_streams_done_cancelled() {
    tokio::time::timeout(Duration::from_secs(30), async {
        let (done, status) = cancel_and_capture_done(CancelRoute::SameInstance).await;
        assert_eq!(done["status"], "cancelled", "live done: {done}");
        assert!(done.get("halt_reason").is_none(), "{done}");
        assert_eq!(status, RunStatus::Cancelled);
    })
    .await
    .expect("same_instance_cancel_streams_done_cancelled must finish within 30s");
}

/// D-14, G1a: a cancel written through another instance streams `done` with status `cancelled`
/// once the debounced probe observes the flag, and the row is `Cancelled`.
#[tokio::test(flavor = "multi_thread")]
async fn cross_instance_cancel_streams_done_cancelled() {
    tokio::time::timeout(Duration::from_secs(30), async {
        let (done, status) = cancel_and_capture_done(CancelRoute::CrossInstance).await;
        assert_eq!(done["status"], "cancelled", "live done: {done}");
        assert!(done.get("halt_reason").is_none(), "{done}");
        assert_eq!(status, RunStatus::Cancelled);
    })
    .await
    .expect("cross_instance_cancel_streams_done_cancelled must finish within 30s");
}
