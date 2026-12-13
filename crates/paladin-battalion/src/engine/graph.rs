//! The executable graph a [`crate::engine::WarEngine`] runs.
//!
//! [`WarGraph`] is deliberately NOT the acyclic, dependency-order-validated
//! graph `campaign_service.rs` builds: a `WarGraph` permits cycles,
//! including self-loops (ENG-FR-02). `WarGraph::validate` never calls a
//! graph-library cycle-rejection helper and never wraps the graph in an
//! adjacency-graph type whose convenience validators would reach it
//! indirectly — validation is built over the plain node map and edge vector
//! instead.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use paladin_core::platform::container::aegis::{
    Aegis, CacheKeySpec, ErrorHandlerSpec, RetryPredicate,
};
use paladin_core::platform::container::battalion::campaign::EdgeCondition;
use paladin_core::platform::container::battlefield::{
    BattlefieldSchema, CacheMarker, CustomDispatchResolver, DispatchRule, FieldName, FieldSpec,
};
use paladin_core::platform::container::battlefield_error::BattlefieldError;
use paladin_core::platform::container::paladin::Paladin;
use paladin_core::platform::container::parley::{OnExpire, ParleyKind};
use paladin_core::platform::container::structured::SchemaRef;
use paladin_core::platform::container::waypoint::{
    GraphFingerprint, NodeId, canonical_edge_condition,
};

use crate::edge_evaluator::EdgeEvaluatorRegistry;
use crate::engine::EngineError;
use crate::engine::directive_parser::DirectiveParser;
use crate::engine::input_mapping::InputMapping;
use crate::engine::node::StateNode;
use crate::engine::registries::EngineRegistries;

/// One node in a [`WarGraph`].
///
/// Declared `#[non_exhaustive]`: Doc 02 adds a `Battalion` (subgraph) variant
/// without this being a breaking change.
#[non_exhaustive]
pub enum NodeSpec {
    /// A node backed by an existing string-in/string-out `Paladin`, bridged
    /// into typed state via `input_template` and `output_field` (X-03).
    Paladin {
        /// The Paladin this node wraps. Boxed: `Paladin` is a large value
        /// type (an `Entity<PaladinData>`), and boxing it keeps `NodeSpec`
        /// itself small regardless of how many `Function` nodes a graph
        /// declares alongside it.
        paladin: Box<Paladin>,
        /// Renders the Paladin's string input from the Battlefield.
        input_template: InputMapping,
        /// The field the Paladin's output is written to as a delta.
        output_field: FieldName,
        /// How this node's raw string output is turned into a routing
        /// `Directive` (CF-02, D-11). Defaults to `DirectiveParser::PlainOutput`
        /// via [`NodeSpec::paladin`], reproducing pre-CF-02 behavior exactly.
        directive_parser: DirectiveParser,
        /// New in 0.10 (deliberate-zero note, not a §9.2 row -- the type is
        /// absent at the `v0.9.0` tag, D-29/D-37): when `Some`, this node
        /// dispatches through the engine's structured executor instead of
        /// the plain `PaladinPort` path, and the PARSED JSON value -- never
        /// the raw string -- is written to `output_field` (RT-05, RT-FR-19).
        /// `None` by default via [`NodeSpec::paladin`]; set with
        /// [`NodeSpec::with_output_schema`]. `WarGraph::validate` rejects,
        /// before any node runs: an engine with no structured executor
        /// wired (checked separately by
        /// [`WarGraph::validate_structured_executor_backend`], mirroring the
        /// node-cache-backend split), a `SchemaRef::Registered` name absent
        /// from the engine's schema registry, a non-`PlainOutput`
        /// `directive_parser` set alongside this field (combining the two
        /// is a Deferred Idea), and an `output_field` declared with a
        /// `DispatchRule` that cannot hold a JSON value.
        output_schema: Option<SchemaRef>,
    },
    /// A pure, deterministic state -> delta node.
    Function(Arc<dyn StateNode>),
    /// A child [`WarGraph`] embedded as a node (CF-FR-14, D-19): runs to
    /// completion within ONE parent superstep regardless of how many
    /// supersteps the child itself takes (CF-FR-16, D-21), seeded from and
    /// returning only its [`StateMap`]-mapped fields under the PARENT's
    /// dispatch rules, inheriting every parent engine resource -- the
    /// `PaladinPort`, `WaypointPort`, durability, parallelism, dispatch
    /// resolver, edge-evaluator registry, trace sink, interceptors and
    /// cancellation token -- while using its OWN graph's [`EngineLimits`].
    /// Pre-announced in this file's own rustdoc (line 31) on the
    /// already-open-ended [`NodeSpec`] enum, so this addition needs no
    /// X-10 register row.
    ///
    /// **Limit (HITL-01, D-04):** a child run that suspends awaiting a
    /// Parley (`RunOutcome::AwaitingInput`) is NOT supported this phase --
    /// the parent's own dispatch of this node fails with
    /// `EngineError::ParleyInChildUnsupported`, naming the node and the
    /// child thread. Raise the parley in the PARENT graph instead, today;
    /// propagating a child's parley to the parent is a deferred idea a
    /// later phase may promote.
    Battalion {
        /// The embedded child graph.
        graph: Arc<WarGraph>,
        /// The declared channel between the parent's and the child's
        /// state -- the ONLY fields that cross the boundary in either
        /// direction (CF-FR-14): everything else the child touches stays
        /// private, never copied into the parent's Battlefield, this
        /// node's own delta, or the parent thread's Waypoint payload.
        state_map: StateMap,
        /// Whether a resumed run restarts this node's child from scratch
        /// rather than continuing a partially-completed child thread.
        /// Declared here for Plan 23-09 (child thread identity /
        /// `checkpoint_ns` / resume-mid-child), which owns interpreting
        /// this flag -- this plan carries it and defaults it to `false`
        /// via [`NodeSpec::battalion`], but does not itself act on it.
        ///
        /// **A run entered from a branch (HITL-03, D-18) always starts this
        /// node's child fresh, regardless of this flag's value.** A fork's
        /// dispatch derives the child's thread id via
        /// [`ThreadId::child_on_branch`](paladin_core::platform::container::waypoint::ThreadId::child_on_branch)
        /// -- extended with the branch's own root -- rather than
        /// [`ThreadId::child`](paladin_core::platform::container::waypoint::ThreadId::child),
        /// so the derived id has no prior history for the resume-mid-child
        /// lookup to find. This follows BY CONSTRUCTION from the distinct
        /// derived id, not from a second flag: `restart_on_resume` and
        /// "is this run on a branch" are independent questions, and the
        /// branch case always wins because there is nothing to resume.
        restart_on_resume: bool,
    },
    /// A first-class human-input node (HITL-01, D-05): has **no `run` body
    /// of its own**. On its first visit (`engine::superstep`'s dispatch)
    /// it renders `request.prompt_template` and, if declared,
    /// `request.payload_template` from the Battlefield and raises a
    /// `ParleyRequest`, entering the same `NextStep::Parley` suspension
    /// path (plan 24-01) any other node's `Directive` can enter. On the
    /// post-resume visit it writes the delivered, normalised value to
    /// `output_field` -- or, for `ParleyKind::StateEdit`, returns the
    /// response's `StateDelta` as this node's own delta and writes no
    /// field -- then routes via its static outgoing edges exactly like a
    /// [`NodeSpec::Paladin`] node's `output_field` (D-06). An approval
    /// gate is therefore three lines of graph: one `Gate` node plus a
    /// `Contains("true")` and a `Contains("false")` edge.
    ///
    /// `output_field` is **required** for `ParleyKind::Approval`/`Choice`/
    /// `FreeText` and **must be `None`** for `ParleyKind::StateEdit` --
    /// [`WarGraph::validate`] rejects every other combination, and also
    /// rejects an `output_field` absent from the schema or declared with an
    /// incompatible type (D-05).
    ///
    /// **Limit (D-04):** a Gate raised inside a nested
    /// [`NodeSpec::Battalion`] child is not supported this phase -- the
    /// parent's dispatch of that Battalion node fails with the typed
    /// `EngineError::ParleyInChildUnsupported` (landed in plan 24-01).
    /// Raise the parley in the parent graph instead, today; propagating a
    /// child's parley to the parent is a deferred idea a later phase may
    /// promote.
    Gate {
        /// This Gate's declarative request template.
        request: GateRequestTemplate,
        /// The field the delivered value is written to, or `None` for
        /// `ParleyKind::StateEdit`.
        output_field: Option<FieldName>,
    },
}

/// The declared channel between a [`NodeSpec::Battalion`] node's parent
/// and child state (CF-FR-14, D-19) -- the COMPLETE contract for what
/// crosses the composition boundary in either direction; a child field NOT
/// named in `outputs` never leaves the child, and a parent field NOT named
/// in `inputs` is never visible to the child.
///
/// `inputs` pairs are `(parent, child)`: read from the parent's superstep
/// snapshot under the parent field name, written into the child's seeded
/// initial state under the child field name. `outputs` pairs are `(child,
/// parent)`: read from the child's final Battlefield under the child field
/// name, returned as the Battalion node's own delta under the parent field
/// name -- merged through the PARENT's dispatch rules like any other
/// node's delta, exactly as `NodeSpec::Paladin`'s `output_field` is.
///
/// Two shapes the sources leave open (23-RESEARCH.md's spec-less probe
/// returned one `unclassified` row for CF-04) are resolved here by
/// decision, each pinned by a named test: mapping one child field to two
/// DIFFERENT parent fields across two `outputs` pairs is ACCEPTED -- a
/// fan-out of one value through two parent dispatch rules, with no
/// ambiguity -- and an empty `inputs` list is ACCEPTED -- a child needing
/// no seeded state is legitimate (a generator subgraph).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StateMap {
    /// `(parent field, child field)` pairs seeding the child's initial
    /// state from the parent's superstep snapshot.
    pub inputs: Vec<(FieldName, FieldName)>,
    /// `(child field, parent field)` pairs returning the child's final
    /// state as this node's delta.
    pub outputs: Vec<(FieldName, FieldName)>,
}

impl StateMap {
    /// Construct an empty `StateMap` (no fields cross the boundary either
    /// way).
    pub fn new() -> Self {
        Self {
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }

    /// Add one `(parent, child)` input pair.
    pub fn with_input(mut self, parent: FieldName, child: FieldName) -> Self {
        self.inputs.push((parent, child));
        self
    }

    /// Add one `(child, parent)` output pair.
    pub fn with_output(mut self, child: FieldName, parent: FieldName) -> Self {
        self.outputs.push((child, parent));
        self
    }
}

impl Default for StateMap {
    fn default() -> Self {
        Self::new()
    }
}

impl NodeSpec {
    /// Construct a `NodeSpec::Paladin` with `DirectiveParser::PlainOutput`
    /// (D-11's default): the raw output is written to `output_field` and the
    /// node routes via its static outgoing edges, byte-identical to a
    /// pre-CF-02 Paladin node. The constructor every in-tree call site uses,
    /// so no call site needs to name the new `directive_parser` field.
    pub fn paladin(
        paladin: Paladin,
        input_template: InputMapping,
        output_field: FieldName,
    ) -> Self {
        NodeSpec::paladin_with_directive_parser(
            paladin,
            input_template,
            output_field,
            DirectiveParser::PlainOutput,
        )
    }

    /// Construct a `NodeSpec::Paladin` with an explicit `DirectiveParser`
    /// (D-11), for a node that opts into `DirectiveParser::StructuredDirective`.
    pub fn paladin_with_directive_parser(
        paladin: Paladin,
        input_template: InputMapping,
        output_field: FieldName,
        directive_parser: DirectiveParser,
    ) -> Self {
        NodeSpec::Paladin {
            paladin: Box::new(paladin),
            input_template,
            output_field,
            directive_parser,
            output_schema: None,
        }
    }

    /// Set this `NodeSpec::Paladin` node's `output_schema` (D-29, RT-FR-19),
    /// completing the construction chain the same way
    /// [`GateRequestTemplate`]'s own `with_*` methods complete
    /// [`GateRequestTemplate::new`]: `NodeSpec::paladin(..).with_output_schema(schema)`.
    ///
    /// A no-op on every other `NodeSpec` variant (`Function`/`Battalion`/
    /// `Gate`, and any future variant this `#[non_exhaustive]` enum may
    /// add): an `output_schema` is meaningful only for a Paladin node, and
    /// this method exists to chain immediately off `NodeSpec::paladin(..)`'s
    /// own return value -- never to be called on a variant it cannot
    /// affect.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_battalion::engine::graph::NodeSpec;
    /// use paladin_battalion::engine::InputMapping;
    /// use paladin_core::platform::container::battlefield::FieldName;
    /// use paladin_core::platform::container::paladin::{Paladin, PaladinData};
    /// use paladin_core::platform::container::structured::SchemaRef;
    /// use paladin_core::base::entity::Entity;
    ///
    /// let paladin: Paladin = Entity::new(PaladinData::default(), None);
    /// let node = NodeSpec::paladin(
    ///     paladin,
    ///     InputMapping::new("hi"),
    ///     FieldName::new("out").unwrap(),
    /// )
    /// .with_output_schema(SchemaRef::Inline(serde_json::json!({"type": "object"})));
    /// assert!(matches!(node, NodeSpec::Paladin { output_schema: Some(_), .. }));
    /// ```
    pub fn with_output_schema(mut self, schema: SchemaRef) -> Self {
        if let NodeSpec::Paladin { output_schema, .. } = &mut self {
            *output_schema = Some(schema);
        }
        self
    }

    /// Construct a `NodeSpec::Battalion` embedding `graph`, defaulting
    /// `restart_on_resume` to `false` (Claude's discretion, CONTEXT.md) --
    /// every in-tree call site not otherwise concerned with Plan 23-09's
    /// resume semantics uses this constructor.
    pub fn battalion(graph: Arc<WarGraph>, state_map: StateMap) -> Self {
        NodeSpec::Battalion {
            graph,
            state_map,
            restart_on_resume: false,
        }
    }

    /// Construct a `NodeSpec::Gate` (HITL-01, D-05): a first-class
    /// human-input node with no `run` body of its own. `WarGraph::validate`
    /// enforces `output_field`'s presence/absence and type against
    /// `request.kind` -- see [`NodeSpec::Gate`]'s own rustdoc for the exact
    /// rule.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_battalion::engine::graph::{GateRequestTemplate, NodeSpec};
    /// use paladin_battalion::engine::InputMapping;
    /// use paladin_core::platform::container::battlefield::FieldName;
    /// use paladin_core::platform::container::parley::ParleyKind;
    ///
    /// let gate = NodeSpec::gate(
    ///     GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("Proceed?")),
    ///     Some(FieldName::new("approved").unwrap()),
    /// );
    /// assert!(matches!(gate, NodeSpec::Gate { .. }));
    /// ```
    pub fn gate(request: GateRequestTemplate, output_field: Option<FieldName>) -> Self {
        NodeSpec::Gate {
            request,
            output_field,
        }
    }
}

/// A [`NodeSpec::Gate`] node's declarative request template (HITL-01,
/// D-05): rendered from the Battlefield through [`InputMapping`] on the
/// node's first visit, with `expires_at = now + expires_in` stamped at
/// raise time (`engine::superstep`).
///
/// Carries no `serde` derive, and needs none: `NodeSpec` itself is never
/// serialized -- it holds `Arc<dyn StateNode>` and `Box<Paladin>` (see this
/// file's own top, where [`NodeSpec`] is declared) -- so a
/// `GateRequestTemplate` is, like every other `NodeSpec` payload,
/// Rust-constructed graph-building code, never round-tripped through
/// serde. `expires_in` is therefore a plain [`std::time::Duration`] with no
/// seconds-based wire representation to design (RESEARCH.md Open Question
/// 2, settled).
#[derive(Debug, Clone)]
pub struct GateRequestTemplate {
    /// The shape of input this Gate awaits.
    pub kind: ParleyKind,
    /// Renders the raised `ParleyRequest.prompt` from the Battlefield.
    pub prompt_template: InputMapping,
    /// Renders the raised `ParleyRequest.payload` from the Battlefield, if
    /// declared. `None` raises with an empty object payload.
    pub payload_template: Option<InputMapping>,
    /// Valid choices, for [`ParleyKind::Choice`].
    pub choices: Option<Vec<String>>,
    /// How long after raising this request expires, if ever --
    /// `expires_at = now + expires_in`, stamped at raise time.
    pub expires_in: Option<Duration>,
    /// What happens if this request expires unanswered.
    pub on_expire: OnExpire,
}

impl GateRequestTemplate {
    /// Construct a `GateRequestTemplate` of `kind`, rendering `prompt_template`,
    /// with no payload template, no choices, no expiry, and
    /// [`OnExpire::FailRun`] (its `Default`) -- the fluent `with_*` methods
    /// below customize any of these.
    pub fn new(kind: ParleyKind, prompt_template: InputMapping) -> Self {
        Self {
            kind,
            prompt_template,
            payload_template: None,
            choices: None,
            expires_in: None,
            on_expire: OnExpire::default(),
        }
    }

    /// Render the raised `ParleyRequest.payload` from `payload_template`.
    pub fn with_payload_template(mut self, payload_template: InputMapping) -> Self {
        self.payload_template = Some(payload_template);
        self
    }

    /// Declare the valid choices for a [`ParleyKind::Choice`] gate.
    pub fn with_choices(mut self, choices: Vec<String>) -> Self {
        self.choices = Some(choices);
        self
    }

    /// Set how long after raising this request expires
    /// (`expires_at = now + expires_in`, stamped at raise time).
    pub fn with_expires_in(mut self, expires_in: Duration) -> Self {
        self.expires_in = Some(expires_in);
        self
    }

    /// Set what happens if this request expires unanswered.
    pub fn with_on_expire(mut self, on_expire: OnExpire) -> Self {
        self.on_expire = on_expire;
        self
    }
}

impl std::fmt::Debug for NodeSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NodeSpec::Paladin {
                output_field,
                directive_parser,
                ..
            } => f
                .debug_struct("NodeSpec::Paladin")
                .field("output_field", output_field)
                .field("directive_parser", directive_parser)
                .finish(),
            NodeSpec::Function(_) => f.debug_tuple("NodeSpec::Function").field(&"<fn>").finish(),
            NodeSpec::Battalion {
                graph,
                state_map,
                restart_on_resume,
            } => f
                .debug_struct("NodeSpec::Battalion")
                // Never the child's whole graph -- only its fingerprint and
                // the two map sizes (CF-FR-14's privacy boundary extends to
                // debug output, not just runtime data flow).
                .field("child_fingerprint", &graph.fingerprint().as_str())
                .field("inputs_len", &state_map.inputs.len())
                .field("outputs_len", &state_map.outputs.len())
                .field("restart_on_resume", restart_on_resume)
                .finish(),
            NodeSpec::Gate {
                request,
                output_field,
            } => f
                .debug_struct("NodeSpec::Gate")
                .field("kind", &request.kind)
                .field("output_field", output_field)
                .finish(),
        }
    }
}

/// A static edge between two nodes in a [`WarGraph`]. Dynamic routing (Doc
/// 02) is out of scope for this phase; edges here are declared up front.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EdgeSpec {
    /// The source node.
    pub from: NodeId,
    /// The target node.
    pub to: NodeId,
    /// An optional condition gating traversal, reusing the existing
    /// Campaign `EdgeCondition` vocabulary.
    pub condition: Option<EdgeCondition>,
}

/// Bounds on a `WarGraph` run, required so cyclic graphs (ENG-FR-02) always
/// terminate.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineLimits {
    /// Maximum number of supersteps before the run fails with
    /// `EngineError::RecursionLimitExceeded`. Must be `>= 1`.
    pub max_supersteps: u64,
    /// Maximum number of times any single node may execute within one run,
    /// before `EngineError::NodeVisitLimitExceeded`. Must be `>= 1`.
    pub max_node_visits: u32,
    /// Optional wall-clock budget for the WHOLE run (Doc 04 FT-FR-10, D-20;
    /// enforced from plan 25-09). Measured from the start of each
    /// `WarEngine::start`/`resume` call; exceeding it ends the run with
    /// `EngineError::RunTimeoutExceeded` through the same `Failed`-Waypoint
    /// path `RecursionLimitExceeded` and `NodeVisitLimitExceeded` take.
    /// Nests OUTSIDE every per-node `TimeoutPolicy`: an attempt's effective
    /// deadline is `min(its run_timeout, the remaining run budget)`, named
    /// by whichever is tightest, and an attempt this budget cuts records
    /// `Timeout(EngineRun)`. A Battalion child run measures its OWN budget
    /// against its OWN limits. Never hashed into [`WarGraph::fingerprint`]
    /// (Phase 23 D-18), like every other field here.
    ///
    /// Set ONLY from `EngineConfig::run_timeout_secs` (via
    /// `impl From<EngineConfig> for EngineLimits`) or by direct
    /// construction: the legacy-service bridges (`WarGraph::from_formation`
    /// / `from_phalanx` / `from_campaign`) build their limits from
    /// `EngineLimits::default()` and carry NO legacy Battalion timeout into
    /// this field, so PRD 04 FT-FR-10's "any legacy Battalion timeout"
    /// clause is satisfied vacuously (`bridges_carry_no_legacy_battalion_timeout`
    /// is the tripwire); the legacy Formation/Phalanx/Campaign services are
    /// untouched (X-03).
    pub run_timeout: Option<Duration>,
    /// Maximum number of tasks a single `NextStep::Muster` directive may
    /// request (CF-FR-13, D-16, T-23-18). Must be `>= 1`. Enforced at
    /// Directive-receipt time, before any task is dispatched
    /// (`engine::superstep`) — never inside the worker-dispatch loop.
    /// Deliberately excluded from [`WarGraph::fingerprint`] like every
    /// other `EngineLimits` field: raising this limit to let a resumed run
    /// continue is a legitimate operator action.
    pub max_muster_tasks: u32,
}

impl Default for EngineLimits {
    fn default() -> Self {
        Self {
            max_supersteps: 50,
            max_node_visits: 25,
            run_timeout: None,
            max_muster_tasks: 100,
        }
    }
}

/// The executable graph a [`crate::engine::WarEngine`] runs.
///
/// Deliberately does **not** reject cycles (ENG-FR-02): unlike Campaign's
/// cycle-rejecting graph-order validation, `WarGraph::validate` enforces
/// that both `EngineLimits` are non-zero, that every edge and entry
/// endpoint names a declared node, that every `DispatchRule::Custom` name
/// in the schema has a registered resolver, and — ENG-FR-02a / BUG-02, the
/// last clause checked — that every declared node is in the **eligible
/// set**: reachable from `entry` over static edges, or marked
/// [`WarGraph::mark_dynamic_target`]. Iterative workflows (retry-and-refine,
/// evaluate-optimize loops) can still be expressed here even though
/// Campaign cannot express them; what is rejected is a node that could
/// NEVER become ready, not a cycle.
pub struct WarGraph {
    nodes: HashMap<NodeId, NodeSpec>,
    /// Node ids in registration order (ENG-FR-04): a `HashMap`'s own
    /// iteration order is randomized per process, so any iteration over
    /// "all nodes" that must be deterministic (defer tie-breaking, the
    /// dead-frontier fixpoint) walks this `Vec` instead of `nodes` directly.
    node_order: Vec<NodeId>,
    /// Node ids registered via [`WarGraph::add_deferred_node`] (ENG-FR-06).
    defer_flags: HashSet<NodeId>,
    /// Node ids marked via [`WarGraph::mark_dynamic_target`] (ENG-FR-02a):
    /// the declared escape hatch for a node reachable only as a runtime
    /// jump target, seeded into `validate`'s eligible-set worklist
    /// alongside `entry` so such a node is not rejected as stranded.
    dynamic_targets: HashSet<NodeId>,
    /// Node ids registered via [`WarGraph::add_worker_template`] (CF-03,
    /// D-12): a node that runs only as a `NextStep::Muster` worker task,
    /// never on its own. Seeded into `validate`'s eligible-set worklist
    /// alongside `entry` and `dynamic_targets` (the unfilled seam
    /// `validate_eligible_set`'s own rustdoc names) so a worker template is
    /// not rejected as unreachable despite having no static incoming edge.
    worker_templates: HashSet<NodeId>,
    /// Per-node `Aegis` overrides, set via [`WarGraph::set_aegis`] (D-09,
    /// D-10): a node's own entry here wins WHOLESALE over `default_aegis`
    /// (never a field-level merge).
    aegis: HashMap<NodeId, Aegis>,
    /// The graph-wide fallback `Aegis`, set via
    /// [`WarGraph::with_default_aegis`] (D-10): applies to every node with
    /// no entry of its own in `aegis`.
    default_aegis: Option<Aegis>,
    edges: Vec<EdgeSpec>,
    schema: BattlefieldSchema,
    entry: Vec<NodeId>,
    limits: EngineLimits,
}

impl WarGraph {
    /// Construct an empty `WarGraph` with the given schema and limits.
    pub fn new(schema: BattlefieldSchema, limits: EngineLimits) -> Self {
        Self {
            nodes: HashMap::new(),
            node_order: Vec::new(),
            defer_flags: HashSet::new(),
            dynamic_targets: HashSet::new(),
            worker_templates: HashSet::new(),
            aegis: HashMap::new(),
            default_aegis: None,
            edges: Vec::new(),
            schema,
            entry: Vec::new(),
            limits,
        }
    }

    /// Register a node under `id`.
    pub fn add_node(&mut self, id: NodeId, spec: NodeSpec) -> &mut Self {
        if !self.nodes.contains_key(&id) {
            self.node_order.push(id.clone());
        }
        self.nodes.insert(id, spec);
        self
    }

    /// Register a node under `id`, marked `defer` (ENG-FR-06): an otherwise
    /// executable `defer` node is held back from the computed Vanguard
    /// until it contains no non-deferred executable node, giving
    /// aggregate-after-all-branches semantics. Multiple deferred nodes
    /// released in the same superstep are ordered by this graph's node
    /// registration order (`node_order`), never by `HashMap` order.
    pub fn add_deferred_node(&mut self, id: NodeId, spec: NodeSpec) -> &mut Self {
        self.add_node(id.clone(), spec);
        self.defer_flags.insert(id);
        self
    }

    /// Whether `id` was registered via [`WarGraph::add_deferred_node`].
    pub fn is_deferred(&self, id: &NodeId) -> bool {
        self.defer_flags.contains(id)
    }

    /// Mark `id` — an already-registered node — as a **dynamic target**
    /// (ENG-FR-02a / BUG-02): the declared escape hatch for a node
    /// reachable only as the target of a runtime jump (a Goto-style
    /// dynamic route CF-FR-07 will own in a later phase), never by any
    /// statically-declared [`EdgeSpec`]. `WarGraph::validate` seeds its
    /// eligible-set worklist from `entry` UNION every `dynamic_target`, so
    /// a marked node validates and can be scheduled without any edge
    /// pointing to it.
    ///
    /// Marking is a separate method rather than a second `add_*_node`
    /// constructor — the same shape [`WarGraph::add_deferred_node`]'s
    /// `defer` flag already established — so a node can be BOTH deferred
    /// AND a dynamic target; composing two `add_*_node` constructors could
    /// not express that.
    ///
    /// This marker shifts responsibility for checking that a runtime jump
    /// actually lands on a node marked here to CF-FR-07, the later phase
    /// that owns runtime jump validation — `WarGraph::validate` trusts the
    /// declaration and does not itself verify any jump ever targets it.
    ///
    /// Jump targets are deliberately **not** inferred from any directive
    /// parser's output: they are runtime values — computed from
    /// Battlefield state or an LLM's own routing decision — and a parser
    /// cannot know at graph-construction time which branch a live run will
    /// take, so inferring a static edge set from them would be unsound.
    /// This omission is a decision recorded here, not a gap:
    /// `mark_dynamic_target` is the intentional, explicit substitute.
    pub fn mark_dynamic_target(&mut self, id: NodeId) -> &mut Self {
        self.dynamic_targets.insert(id);
        self
    }

    /// Whether `id` was marked via [`WarGraph::mark_dynamic_target`].
    pub fn is_dynamic_target(&self, id: &NodeId) -> bool {
        self.dynamic_targets.contains(id)
    }

    /// Register a node under `id`, marked as a **worker template** (CF-03,
    /// D-12): mirrors [`WarGraph::add_deferred_node`]'s exact shape --
    /// insert the node, then insert the id into the marker set. A worker
    /// template runs only as a `NextStep::Muster` task dispatch, never on
    /// its own: `WarGraph::validate` rejects one declared as an entry point
    /// or as the `to` of any static edge (Task 2), and
    /// `validate_eligible_set` exempts it from the "unreachable from
    /// entry" rejection the same way a [`WarGraph::mark_dynamic_target`]
    /// node already is.
    ///
    /// An `Aegis.on_error` on a worker template is delta-only (D-22, plan
    /// 25-11): `Absorb` and `Custom` are permitted, `Route` is rejected by
    /// `WarGraph::validate` (`EngineError::HandlerNotAllowedOnWorkerTemplate`),
    /// and a `Custom` handler returning anything but `NextStep::Edges` from
    /// inside a mustered task fails the run with
    /// `EngineError::MusterHandlerMustBeDeltaOnly`. The permitted handler's
    /// delta becomes that task's contribution to the aggregation.
    pub fn add_worker_template(&mut self, id: NodeId, spec: NodeSpec) -> &mut Self {
        self.add_node(id.clone(), spec);
        self.worker_templates.insert(id);
        self
    }

    /// Whether `id` was registered via [`WarGraph::add_worker_template`].
    pub fn is_worker_template(&self, id: &NodeId) -> bool {
        self.worker_templates.contains(id)
    }

    /// Attach `aegis` to the already-registered node `id`, overriding
    /// [`WarGraph::with_default_aegis`] WHOLESALE for this node -- never a
    /// field-level merge (D-09, D-10). Mirrors
    /// [`WarGraph::mark_dynamic_target`]'s exact chainable shape.
    ///
    /// This method does not itself validate that `id` is a declared node,
    /// nor that `aegis`'s fields are compatible with `id`'s `NodeSpec` kind
    /// (e.g. `retry`/`cache` on a `Battalion` node) -- that "list every
    /// offender before any node executes" validation is
    /// [`WarGraph::validate`]'s (plan 25-03), following this file's own
    /// established fail-closed-at-`validate`-time convention.
    pub fn set_aegis(&mut self, id: NodeId, aegis: Aegis) -> &mut Self {
        self.aegis.insert(id, aegis);
        self
    }

    /// Set the graph-wide fallback `Aegis` applied to every node with no
    /// entry of its own in [`WarGraph::set_aegis`] (D-10).
    pub fn with_default_aegis(&mut self, aegis: Aegis) -> &mut Self {
        self.default_aegis = Some(aegis);
        self
    }

    /// Resolve `id`'s effective `Aegis`: its own [`WarGraph::set_aegis`]
    /// entry if present, else [`WarGraph::with_default_aegis`]'s value,
    /// else `None`. Never merges the two field-by-field -- a node's own
    /// entry wins WHOLESALE (D-09, D-10): a node whose own `Aegis` sets
    /// `retry: None` is NOT retried even under a graph-wide
    /// `default_aegis` that carries a retry policy.
    pub fn aegis_for(&self, id: &NodeId) -> Option<&Aegis> {
        self.aegis.get(id).or(self.default_aegis.as_ref())
    }

    /// This graph's node ids in registration order (ENG-FR-04).
    pub fn node_order(&self) -> &[NodeId] {
        &self.node_order
    }

    /// Add a static edge.
    pub fn add_edge(&mut self, edge: EdgeSpec) -> &mut Self {
        self.edges.push(edge);
        self
    }

    /// Mark `id` as an entry-point node (part of superstep 1's Vanguard).
    pub fn add_entry(&mut self, id: NodeId) -> &mut Self {
        self.entry.push(id);
        self
    }

    /// The graph's Battlefield schema.
    pub fn schema(&self) -> &BattlefieldSchema {
        &self.schema
    }

    /// The graph's entry-point nodes, in registration order.
    pub fn entry(&self) -> &[NodeId] {
        &self.entry
    }

    /// The graph's declared edges, in insertion order.
    pub fn edges(&self) -> &[EdgeSpec] {
        &self.edges
    }

    /// The graph's execution limits.
    pub fn limits(&self) -> &EngineLimits {
        &self.limits
    }

    /// Look up a node's declaration by id.
    pub fn node(&self, id: &NodeId) -> Option<&NodeSpec> {
        self.nodes.get(id)
    }

    /// Every model this graph can call, sorted and de-duplicated (MODEL-04, D-09).
    ///
    /// Takes each [`NodeSpec::Paladin`] node's `paladin.data.model`, and recurses into the
    /// child graph of each [`NodeSpec::Battalion`] node, so a model reachable only through a
    /// nested subgraph is listed. [`NodeSpec::Function`] and [`NodeSpec::Gate`] nodes call no
    /// model and contribute nothing, and neither does any variant added later to this
    /// `#[non_exhaustive]` enum. A graph with no Paladin node yields an empty set.
    ///
    /// The result is the list admission checks against the price table, so the sorted order
    /// is what makes "the first unpriced model" the same model on every run.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_battalion::engine::graph::{EngineLimits, NodeSpec, WarGraph};
    /// use paladin_battalion::engine::InputMapping;
    /// use paladin_core::base::entity::Entity;
    /// use paladin_core::platform::container::battlefield::{
    ///     BattlefieldSchema, DispatchRule, FieldName, FieldSpec,
    /// };
    /// use paladin_core::platform::container::paladin::PaladinData;
    /// use paladin_core::platform::container::waypoint::NodeId;
    ///
    /// let schema = BattlefieldSchema::new(vec![FieldSpec::new(
    ///     FieldName::new("result").unwrap(),
    ///     DispatchRule::LastWrite,
    ///     None,
    ///     false,
    /// )]);
    /// let mut graph = WarGraph::new(schema, EngineLimits::default());
    /// let data = PaladinData {
    ///     model: "gpt-4o-mini".to_string(),
    ///     ..Default::default()
    /// };
    /// graph.add_node(
    ///     NodeId::new("worker"),
    ///     NodeSpec::paladin(
    ///         Entity::new(data, None),
    ///         InputMapping::new("hi"),
    ///         FieldName::new("result").unwrap(),
    ///     ),
    /// );
    /// assert_eq!(graph.node_models().into_iter().collect::<Vec<_>>(), ["gpt-4o-mini"]);
    /// ```
    pub fn node_models(&self) -> BTreeSet<&str> {
        let mut models = BTreeSet::new();
        self.collect_node_models(&mut models);
        models
    }

    /// Adds this graph's models, and those of every nested subgraph, to `models`.
    fn collect_node_models<'a>(&'a self, models: &mut BTreeSet<&'a str>) {
        for id in &self.node_order {
            match self.nodes.get(id) {
                Some(NodeSpec::Paladin { paladin, .. }) => {
                    models.insert(paladin.data.model.as_str());
                }
                Some(NodeSpec::Battalion { graph, .. }) => graph.collect_node_models(models),
                _ => {}
            }
        }
    }

    /// Validate structural invariants. Does NOT reject cycles (ENG-FR-02):
    /// rejects a graph whose limits could never terminate, an edge or entry
    /// point naming an undeclared node, a schema `Custom` dispatch name
    /// with no resolver registered in `custom_dispatch` (ENG-FR-09), or —
    /// checked LAST, once every clause above has passed — a declared node
    /// outside the **eligible set** (ENG-FR-02a / BUG-02): the fixed point
    /// of nodes reachable from `entry` over static edges, unioned with
    /// nodes marked [`WarGraph::mark_dynamic_target`]. All of this runs
    /// before any node executes.
    ///
    /// The eligible-set check is last for two reasons: the more specific
    /// structural errors above stay the ones a caller sees first, and a
    /// graph that already failed one of them has not been shown to have
    /// meaningful reachability at all — reporting "node X is unreachable"
    /// on top of "edge Y names an undeclared node" would bury the actual
    /// mistake under a symptom of it.
    ///
    /// `RunOutcome::Completed` means "the Vanguard emptied"; before
    /// ENG-FR-02a that could be reported over a graph containing a node
    /// that could never have become ready (BUG-02, the silent stranded
    /// node). This check is what makes that claim truthful: every declared
    /// node was at least eligible to run. A self-loop remains legal on an
    /// entry node, or on any node reachable from entry by a normal edge —
    /// this check rejects strandedness, a node that could NEVER become
    /// ready, not cycles.
    ///
    /// A THIRD clause -- the crate-private `WarGraph::validate_schedulable`, D-03's
    /// unschedulable-cycle guard (BUG-03) -- runs after the eligible-set
    /// clause, for the same "more specific error stays first" reason: a
    /// component fed only from within itself IS statically reachable from
    /// `entry` (once any one of its members is), so the eligible-set clause
    /// never catches it, and it is checked last so it functions purely as
    /// defence-in-depth against a shape the ENG-FR-06a starvation release
    /// still cannot schedule, never masking a more fundamental structural
    /// error above it.
    pub fn validate(
        &self,
        custom_dispatch: &CustomDispatchResolver,
        registries: &EngineRegistries,
    ) -> Result<(), EngineError> {
        self.validate_non_recursive(custom_dispatch, registries)?;

        // --- CF-FR-16, D-19: checked LAST -- the deepest, most expensive
        // clause -- so every shallower structural error above is still
        // what a caller sees first for a graph that has one of those too.
        //
        // WR-01 (23-REVIEW.md): the sole recursive descent into a
        // `NodeSpec::Battalion` child's OWN Battalion children happens
        // inside `validate_battalion_children` below, which validates each
        // child's non-recursive structural rules via
        // `child.validate_non_recursive` (never `child.validate`, which
        // would re-enter this same `validate_battalion_children` walk a
        // second time with a truncated single-fingerprint ancestry that
        // can never itself detect anything the explicit, full-ancestry
        // call here does not already catch) -- avoiding the redundant,
        // compounding-per-level re-validation that made a deeply nested,
        // acyclic `Battalion` chain's `validate()` cost exponential in
        // nesting depth rather than linear.
        //
        // `registries` (plan 25-03, D-13) travels down this SAME recursive
        // call exactly like `custom_dispatch` always has: a child inherits
        // the parent's `EngineRegistries` bundle WHOLESALE (Phase 23 D-21),
        // so a `Custom` retry predicate or error handler registered once on
        // the parent `WarEngine` resolves inside every nested child graph
        // with no re-registration.
        self.validate_battalion_children(custom_dispatch, registries, &[self.fingerprint()])
    }

    /// Every structural check `validate` performs EXCEPT the recursive
    /// descent into `NodeSpec::Battalion` children's own children
    /// (`validate_battalion_children`'s job). Split out so
    /// `validate_battalion_children` can validate a child's own rules
    /// exactly once per child (via this method) while still driving the
    /// recursive-embedding walk itself with the correct, full-ancestry
    /// vector -- see `validate`'s own rustdoc note (WR-01, 23-REVIEW.md)
    /// for why calling `child.validate()` there instead would be
    /// redundant, compounding, exponential-in-depth work for a chain of
    /// nested `Battalion` nodes.
    fn validate_non_recursive(
        &self,
        custom_dispatch: &CustomDispatchResolver,
        registries: &EngineRegistries,
    ) -> Result<(), EngineError> {
        if self.limits.max_supersteps == 0 {
            return Err(EngineError::InvalidLimits {
                reason: "max_supersteps must be at least 1".to_string(),
            });
        }
        if self.limits.max_node_visits == 0 {
            return Err(EngineError::InvalidLimits {
                reason: "max_node_visits must be at least 1".to_string(),
            });
        }
        if self.limits.max_muster_tasks == 0 {
            return Err(EngineError::InvalidLimits {
                reason: "max_muster_tasks must be at least 1".to_string(),
            });
        }

        for edge in &self.edges {
            if !self.nodes.contains_key(&edge.from) {
                return Err(EngineError::UnknownNode(edge.from.clone()));
            }
            if !self.nodes.contains_key(&edge.to) {
                return Err(EngineError::UnknownNode(edge.to.clone()));
            }
        }

        for entry in &self.entry {
            if !self.nodes.contains_key(entry) {
                return Err(EngineError::UnknownNode(entry.clone()));
            }
        }

        for field in &self.schema.fields {
            if let DispatchRule::Custom(name) = &field.dispatch
                && !custom_dispatch.contains_key(name)
            {
                return Err(EngineError::Battlefield(
                    BattlefieldError::CustomDispatchNotRegistered { name: name.clone() },
                ));
            }
        }

        self.validate_muster_prefix_schema_fields()?;
        self.validate_parley_prefix_schema_fields()?;
        self.validate_gates()?;
        self.validate_edge_evaluators(&registries.edge_evaluators)?;
        self.validate_worker_templates()?;
        self.validate_battalion_state_maps()?;
        // --- plan 26-18, D-29: the three graph-local `output_schema`
        // checks (unregistered name, directive-parser conflict, field-type
        // incompatibility) -- structural like the checks above it, ahead of
        // the Aegis sidecar's own checks below. The fourth D-29 check (no
        // structured executor wired) is engine-config, not graph-local, and
        // is checked separately by
        // `WarGraph::validate_structured_executor_backend`, mirroring the
        // `validate_node_cache_backend` split.
        self.validate_output_schemas(registries)?;
        // --- plan 25-03, D-13: the Aegis sidecar's own well-formedness --
        // ordered shallowest-structural-error-first, matching this
        // function's existing discipline: an aegis on a node that does not
        // exist (structural, like `UnknownNode`) before a node-kind/policy
        // mismatch (more specific than plain existence) before a field-level
        // self-validation (retry/timeout) before an unregistered `Custom`
        // name (the deepest, most specific check -- mirrors
        // `validate_edge_evaluators`'s own position relative to the
        // structural checks above it).
        self.validate_aegis_undeclared_nodes()?;
        self.validate_aegis_node_kind_matrix()?;
        // --- plan 25-10, D-21: the `on_error` handler's graph/schema
        // wiring (a `Route` target that does not exist or is a worker
        // template, an `error_field`/`fallback_delta` field the schema does
        // not declare, a summed `error_field`) -- structural like the
        // undeclared-node and node-kind clauses above it, so it precedes
        // the per-policy value checks and the registry lookups below.
        self.validate_aegis_handler_wiring()?;
        // --- plan 25-13, D-29: the `cache` policy's schema wiring (a
        // Paladin `output_field` the schema marks `CacheMarker::Deny`, a
        // `CacheKeySpec::Fields` name the schema does not declare) --
        // structural like the handler wiring above it, so it sits in the
        // same position ahead of the per-policy value checks.
        self.validate_aegis_cache_fields()?;
        self.validate_aegis_policy_values()?;
        self.validate_aegis_custom_registrations(registries)?;

        self.validate_eligible_set()?;
        self.validate_schedulable()
    }

    /// CF-FR-14 / D-19's StateMap field-existence clause: for every
    /// `NodeSpec::Battalion` node, checks that each `inputs` pair's
    /// `parent` field exists in the PARENT schema and `child` field exists
    /// in the CHILD graph's schema, and that each `outputs` pair's `child`
    /// field exists in the CHILD schema and `parent` field exists in the
    /// PARENT schema. Collects EVERY offender across every Battalion node
    /// before returning, mirroring
    /// [`WarGraph::validate_edge_evaluators`]'s "report the whole problem
    /// at once" discipline -- never failing fast on the first.
    fn validate_battalion_state_maps(&self) -> Result<(), EngineError> {
        let mut offenders: Vec<String> = Vec::new();
        for id in &self.node_order {
            let Some(NodeSpec::Battalion {
                graph: child,
                state_map,
                ..
            }) = self.nodes.get(id)
            else {
                continue;
            };
            let child_schema = child.schema();
            for (parent_field, child_field) in &state_map.inputs {
                if self.schema.field_spec(parent_field).is_none() {
                    offenders.push(format!(
                        "{id}: input parent field '{}' not declared in the parent schema",
                        parent_field.as_str()
                    ));
                }
                if child_schema.field_spec(child_field).is_none() {
                    offenders.push(format!(
                        "{id}: input child field '{}' not declared in the child schema",
                        child_field.as_str()
                    ));
                }
            }
            for (child_field, parent_field) in &state_map.outputs {
                if child_schema.field_spec(child_field).is_none() {
                    offenders.push(format!(
                        "{id}: output child field '{}' not declared in the child schema",
                        child_field.as_str()
                    ));
                }
                if self.schema.field_spec(parent_field).is_none() {
                    offenders.push(format!(
                        "{id}: output parent field '{}' not declared in the parent schema",
                        parent_field.as_str()
                    ));
                }
            }
        }
        if offenders.is_empty() {
            return Ok(());
        }
        offenders.sort();
        Err(EngineError::BattalionStateMapUnknownField {
            fields: offenders,
            reason: "every StateMap-mapped field must exist in its declared schema (CF-FR-14) \
                     -- rename the field or add it to the missing schema"
                .to_string(),
        })
    }

    /// D-29's three graph-local (non-engine-config) `output_schema`
    /// fail-closed checks (RT-05, RT-FR-19, plan 26-18) -- everything
    /// checkable from the graph and `registries` alone, without knowing
    /// whether a structured executor is wired
    /// ([`WarGraph::validate_structured_executor_backend`] handles that one
    /// separately, mirroring the node-cache-backend split):
    ///
    /// 1. a `SchemaRef::Registered(name)` naming a schema not present in
    ///    `registries.output_schemas` (`EngineError::UnregisteredOutputSchema`);
    /// 2. a node with BOTH `output_schema` and a non-`PlainOutput`
    ///    `directive_parser` (`EngineError::OutputSchemaWithStructuredDirective`
    ///    -- combining them is a Deferred Idea, D-29);
    /// 3. a node's `output_field` declared with a `DispatchRule` that cannot
    ///    hold a JSON value written by a structured node
    ///    (`EngineError::OutputSchemaFieldNotJson` -- `DispatchRule::Sum`,
    ///    the only rule requiring the field to be strictly numeric, is the
    ///    one an arbitrary structured JSON object can never satisfy).
    ///
    /// Each collects EVERY offender across the whole graph before returning,
    /// mirroring [`WarGraph::validate_aegis_cache_fields`]'s "collect two
    /// distinct offender sets in one pass" discipline; checked in this
    /// order -- unregistered name first (an unresolved reference, the most
    /// basic structural defect), then the directive-parser conflict, then
    /// the field type -- so a graph tripping more than one at once reports
    /// the most fundamental problem first.
    fn validate_output_schemas(&self, registries: &EngineRegistries) -> Result<(), EngineError> {
        let mut unregistered: Vec<String> = Vec::new();
        for id in &self.node_order {
            let Some(NodeSpec::Paladin {
                output_schema: Some(SchemaRef::Registered(name)),
                ..
            }) = self.nodes.get(id)
            else {
                continue;
            };
            if !registries.output_schemas.contains_key(name) {
                unregistered.push(format!(
                    "{id}: output_schema names unregistered schema '{name}'"
                ));
            }
        }
        if !unregistered.is_empty() {
            unregistered.sort();
            return Err(EngineError::UnregisteredOutputSchema {
                reason: format!(
                    "every SchemaRef::Registered name must be registered via \
                     WarEngine::with_output_schema before validation: {} -- register the \
                     schema or fix the name",
                    unregistered.join("; ")
                ),
                offenders: unregistered,
            });
        }

        let mut directive_conflicts: Vec<String> = Vec::new();
        for id in &self.node_order {
            let Some(NodeSpec::Paladin {
                output_schema: Some(_),
                directive_parser,
                ..
            }) = self.nodes.get(id)
            else {
                continue;
            };
            if !matches!(directive_parser, DirectiveParser::PlainOutput) {
                directive_conflicts.push(format!(
                    "{id}: output_schema is set but directive_parser is not PlainOutput"
                ));
            }
        }
        if !directive_conflicts.is_empty() {
            directive_conflicts.sort();
            return Err(EngineError::OutputSchemaWithStructuredDirective {
                reason: format!(
                    "output_schema and a structured DirectiveParser are mutually exclusive \
                     (combining them is a Deferred Idea): {} -- set directive_parser to \
                     PlainOutput, or remove the output_schema",
                    directive_conflicts.join("; ")
                ),
                offenders: directive_conflicts,
            });
        }

        let mut incompatible_fields: Vec<String> = Vec::new();
        for id in &self.node_order {
            let Some(NodeSpec::Paladin {
                output_schema: Some(_),
                output_field,
                ..
            }) = self.nodes.get(id)
            else {
                continue;
            };
            if self
                .schema
                .field_spec(output_field)
                .is_some_and(|spec| matches!(spec.dispatch, DispatchRule::Sum))
            {
                incompatible_fields.push(format!(
                    "{id}: output_field '{}' is declared DispatchRule::Sum, which cannot hold \
                     a structured JSON value",
                    output_field.as_str()
                ));
            }
        }
        if !incompatible_fields.is_empty() {
            incompatible_fields.sort();
            return Err(EngineError::OutputSchemaFieldNotJson {
                reason: format!(
                    "a structured output_schema node's output_field must be able to hold a \
                     JSON value: {} -- declare the field with a JSON-compatible DispatchRule \
                     (LastWrite, Append or MergeObject)",
                    incompatible_fields.join("; ")
                ),
                offenders: incompatible_fields,
            });
        }

        Ok(())
    }

    /// Collects every node (in this graph and, recursively, in every
    /// embedded [`NodeSpec::Battalion`] child graph) whose `output_schema`
    /// is `Some`, for [`WarGraph::validate_structured_executor_backend`].
    /// Mirrors [`WarGraph::collect_cache_policy_nodes`] exactly: `path`
    /// prefixes a nested child's node ids as `{battalion node}/{child}`, and
    /// `ancestry` (the child `WarGraph`'s `Arc` pointer identity) bounds the
    /// recursion so a self-embedding graph -- already rejected by
    /// `WarGraph::validate` -- can never loop here.
    fn collect_output_schema_nodes(
        &self,
        path: &str,
        out: &mut Vec<NodeId>,
        ancestry: &mut Vec<*const WarGraph>,
    ) {
        for id in &self.node_order {
            if let Some(NodeSpec::Paladin {
                output_schema: Some(_),
                ..
            }) = self.nodes.get(id)
            {
                out.push(NodeId::new(format!("{path}{}", id.as_str())));
            }
            if let Some(NodeSpec::Battalion { graph: child, .. }) = self.nodes.get(id) {
                let child_ptr: *const WarGraph = Arc::as_ptr(child);
                if ancestry.contains(&child_ptr) || std::ptr::eq(child_ptr, self) {
                    continue;
                }
                ancestry.push(child_ptr);
                child.collect_output_schema_nodes(
                    &format!("{path}{}/", id.as_str()),
                    out,
                    ancestry,
                );
                ancestry.pop();
            }
        }
    }

    /// D-29's fail-closed backend clause for structured output (RT-05,
    /// RT-FR-19, plan 26-18): when the `WarEngine` running this graph has
    /// NO structured executor wired (`executor_configured == false`), every
    /// node -- in this graph and, recursively, in every embedded
    /// [`NodeSpec::Battalion`] child graph, which inherits the engine's
    /// structured executor wholesale -- whose `output_schema` is `Some` is
    /// an offender (`EngineError::StructuredExecutorMissing`). Mirrors
    /// [`WarGraph::validate_node_cache_backend`]'s discipline exactly: a
    /// graph author who declared an `output_schema` and silently got a
    /// plain string written instead would have no signal, so this is a
    /// typed error before any node runs, never a degradation to writing
    /// text.
    ///
    /// Called by the engine (`WarEngine::start`/`resume*`/`fork`)
    /// immediately after [`WarGraph::validate`], since only the engine
    /// knows whether a structured executor is configured; a child node is
    /// named `{battalion node}/{child node}`. Collects EVERY offender,
    /// sorted.
    pub fn validate_structured_executor_backend(
        &self,
        executor_configured: bool,
    ) -> Result<(), EngineError> {
        if executor_configured {
            return Ok(());
        }
        let mut offenders: Vec<NodeId> = Vec::new();
        self.collect_output_schema_nodes("", &mut offenders, &mut Vec::new());
        if offenders.is_empty() {
            return Ok(());
        }
        offenders.sort();
        let names = offenders
            .iter()
            .map(NodeId::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        Err(EngineError::StructuredExecutorMissing {
            reason: format!(
                "node(s) declare an output_schema but no structured executor is wired via \
                 WarEngine::with_structured_executor: {names} -- wire one, or remove the \
                 output_schema"
            ),
            nodes: offenders,
        })
    }

    /// D-10's aegis-sidecar existence clause (plan 25-03): every node id
    /// registered via [`WarGraph::set_aegis`] must be a DECLARED node --
    /// `set_aegis` itself does not check this (see its own rustdoc), so an
    /// annotation on a node that was never added, renamed, or removed
    /// surfaces here, before any node executes. Collects EVERY offender,
    /// mirroring [`WarGraph::validate_edge_evaluators`]'s "report the whole
    /// problem at once" discipline.
    fn validate_aegis_undeclared_nodes(&self) -> Result<(), EngineError> {
        let mut offenders: Vec<NodeId> = self
            .aegis
            .keys()
            .filter(|id| !self.nodes.contains_key(*id))
            .cloned()
            .collect();
        if offenders.is_empty() {
            return Ok(());
        }
        offenders.sort();
        let names = offenders
            .iter()
            .map(NodeId::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        Err(EngineError::AegisOnUndeclaredNode {
            nodes: offenders,
            reason: format!(
                "Aegis set via WarGraph::set_aegis on undeclared node(s): {names} -- the node \
                 was never added, or was renamed/removed after set_aegis was called"
            ),
        })
    }

    /// D-12's node-kind support matrix (plan 25-03): a [`NodeSpec::Paladin`]
    /// or [`NodeSpec::Function`] node accepts the full [`Aegis`]; a
    /// [`NodeSpec::Battalion`] node accepts only `timeout`/`on_error` --
    /// `retry` and `cache` are rejected, because a Battalion child's
    /// Waypoints are DURABLE state and attempt isolation / cache replay
    /// would need per-attempt child-thread namespacing this phase does not
    /// build (see the Deferred Ideas this checkpoint's `overturn-d12` option
    /// named); a [`NodeSpec::Gate`] node rejects ANY `Aegis` -- a Gate has no
    /// attempt to retry, time or cache, and its own expiry is `on_expire`'s
    /// job, not a second competing mechanism. Only nodes with a RESOLVED
    /// effective Aegis (`WarGraph::aegis_for`: own entry or `default_aegis`)
    /// are checked; an undeclared-node offender from
    /// [`WarGraph::validate_aegis_undeclared_nodes`] is skipped here rather
    /// than double-reported. Collects EVERY offender, mirroring
    /// [`WarGraph::validate_edge_evaluators`]'s discipline.
    fn validate_aegis_node_kind_matrix(&self) -> Result<(), EngineError> {
        let mut offenders: Vec<String> = Vec::new();
        for id in &self.node_order {
            let Some(aegis) = self.aegis_for(id) else {
                continue;
            };
            let Some(spec) = self.nodes.get(id) else {
                continue;
            };
            match spec {
                NodeSpec::Paladin { .. } | NodeSpec::Function(_) => {}
                NodeSpec::Battalion { .. } => {
                    if aegis.retry.is_some() {
                        offenders.push(format!(
                            "{id}: retry is not supported on a Battalion node -- its child's \
                             Waypoints are durable state, and attempt isolation would need \
                             per-attempt child-thread namespacing"
                        ));
                    }
                    if aegis.cache.is_some() {
                        offenders.push(format!(
                            "{id}: cache is not supported on a Battalion node -- its child's \
                             Waypoints are durable state, and cache replay would need \
                             per-attempt child-thread namespacing"
                        ));
                    }
                }
                NodeSpec::Gate { .. } => {
                    offenders.push(format!(
                        "{id}: no Aegis policy is supported on a Gate node -- a Gate has no \
                         attempt to retry, time or cache, and expiry is on_expire's job"
                    ));
                }
            }
        }
        if offenders.is_empty() {
            return Ok(());
        }
        offenders.sort();
        Err(EngineError::AegisUnsupportedForNodeKind {
            reason: format!(
                "Aegis polic(y/ies) unsupported for their node kind: {}",
                offenders.join("; ")
            ),
            offenders,
        })
    }

    /// D-29's cache/schema wiring clause (plan 25-13, FT-FR-20): for every
    /// node whose RESOLVED `Aegis` (own entry or `default_aegis`) carries a
    /// `cache` policy --
    ///
    /// - a [`NodeSpec::Paladin`] node whose `output_field` the schema marks
    ///   [`CacheMarker::Deny`] is rejected
    ///   (`EngineError::CachePolicyOnDeniedField`): a Paladin node's write
    ///   set is exactly its `output_field`, so the denial is knowable here.
    ///   A `Function` node's write set is NOT statically knowable (a
    ///   `StateNode` is opaque), so its denial is enforced at store time by
    ///   the engine instead -- a delta touching a `Deny` field is never
    ///   written to the cache. Any marker other than `Allow` is treated as a
    ///   denial (fail-closed under `#[non_exhaustive]`).
    /// - a `CacheKeySpec::Fields` naming a field the schema does not declare
    ///   is rejected (`EngineError::CacheKeyFieldUndeclared`): an undeclared
    ///   name would silently contribute an "absent" marker to every key, so
    ///   a typo would narrow the key below what the author intended and
    ///   serve stale hits.
    ///
    /// An `Append`-dispatch field left at the default `Allow` validates:
    /// `Deny` is the author's opt-in, and the fork replay hazard is
    /// documentation (FT-FR-20). Collects EVERY offender PER CATEGORY,
    /// mirroring [`WarGraph::validate_edge_evaluators`]'s discipline; the
    /// denied-field category (the shallower schema check) is reported first.
    fn validate_aegis_cache_fields(&self) -> Result<(), EngineError> {
        let mut denied: Vec<String> = Vec::new();
        let mut undeclared: Vec<String> = Vec::new();
        for id in &self.node_order {
            let Some(cache) = self.aegis_for(id).and_then(|a| a.cache.as_ref()) else {
                continue;
            };
            if let Some(NodeSpec::Paladin { output_field, .. }) = self.nodes.get(id)
                && self
                    .schema
                    .field_spec(output_field)
                    .is_some_and(|spec| !matches!(spec.cache, CacheMarker::Allow))
            {
                denied.push(format!(
                    "{id}: output_field '{}' is marked cache: Deny",
                    output_field.as_str()
                ));
            }
            match &cache.key {
                CacheKeySpec::Fields(fields) => {
                    for field in fields {
                        if self.schema.field_spec(field).is_none() {
                            undeclared.push(format!(
                                "{id}: CacheKeySpec::Fields names '{}'",
                                field.as_str()
                            ));
                        }
                    }
                }
                CacheKeySpec::Default => {}
                _ => {}
            }
        }
        if !denied.is_empty() {
            denied.sort();
            return Err(EngineError::CachePolicyOnDeniedField {
                reason: format!(
                    "a CachePolicy may not cache a field the schema marks CacheMarker::Deny: {} \
                     -- remove the policy, or mark the field cache: Allow",
                    denied.join("; ")
                ),
                offenders: denied,
            });
        }
        if !undeclared.is_empty() {
            undeclared.sort();
            return Err(EngineError::CacheKeyFieldUndeclared {
                reason: format!(
                    "every CacheKeySpec::Fields name must be a declared schema field: {} -- \
                     fix the name or declare the field",
                    undeclared.join("; ")
                ),
                offenders: undeclared,
            });
        }
        Ok(())
    }

    /// D-29's fail-closed backend clause (plan 25-13, FT-FR-18): when the
    /// `WarEngine` running this graph has NO node cache wired
    /// (`cache_configured == false`), every node -- in this graph and,
    /// recursively, in every embedded [`NodeSpec::Battalion`] child graph,
    /// which inherits the engine's cache wholesale -- whose RESOLVED `Aegis`
    /// carries a `cache` policy is an offender
    /// (`EngineError::CachePolicyWithoutCacheBackend`). A graph author who
    /// asked for caching and silently got none would have no signal, so
    /// this is a typed error before any node runs, never a degradation to
    /// "no caching". With a backend wired there is nothing to check.
    ///
    /// Called by the engine (`WarEngine::start`/`resume*`/`fork`/`replay`)
    /// immediately after [`WarGraph::validate`], since only the engine knows
    /// whether a backend is configured; a child node is named
    /// `{battalion node}/{child node}`. Collects EVERY offender, sorted,
    /// mirroring the crate-private `WarGraph::validate_aegis_undeclared_nodes`'s discipline.
    /// Recursion is bounded by the `Arc` identity of each child graph, so a
    /// self-embedding graph (which [`WarGraph::validate`] rejects anyway) can
    /// never loop here.
    pub fn validate_node_cache_backend(&self, cache_configured: bool) -> Result<(), EngineError> {
        if cache_configured {
            return Ok(());
        }
        let mut offenders: Vec<NodeId> = Vec::new();
        self.collect_cache_policy_nodes("", &mut offenders, &mut Vec::new());
        if offenders.is_empty() {
            return Ok(());
        }
        offenders.sort();
        let names = offenders
            .iter()
            .map(NodeId::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        Err(EngineError::CachePolicyWithoutCacheBackend {
            nodes: offenders,
            reason: format!(
                "CachePolicy set on node(s) {names} but the WarEngine has no node cache -- wire \
                 one via WarEngine::with_node_cache, or remove the policy"
            ),
        })
    }

    /// [`WarGraph::validate_node_cache_backend`]'s walk: every node with a
    /// resolved `cache` policy in this graph (prefixed by `path`), then each
    /// [`NodeSpec::Battalion`] child not already on the `ancestry` stack.
    fn collect_cache_policy_nodes(
        &self,
        path: &str,
        out: &mut Vec<NodeId>,
        ancestry: &mut Vec<*const WarGraph>,
    ) {
        for id in &self.node_order {
            if self
                .aegis_for(id)
                .is_some_and(|aegis| aegis.cache.is_some())
            {
                out.push(NodeId::new(format!("{path}{}", id.as_str())));
            }
            if let Some(NodeSpec::Battalion { graph: child, .. }) = self.nodes.get(id) {
                let child_ptr: *const WarGraph = Arc::as_ptr(child);
                if ancestry.contains(&child_ptr) || std::ptr::eq(child_ptr, self) {
                    continue;
                }
                ancestry.push(child_ptr);
                child.collect_cache_policy_nodes(&format!("{path}{}/", id.as_str()), out, ancestry);
                ancestry.pop();
            }
        }
    }

    /// D-09's Aegis self-validation clause (plan 25-03): `RetryPolicy.
    /// max_attempts == 0`, and a `TimeoutPolicy` with `Some(Duration::ZERO)`
    /// on either `run_timeout` or `idle_timeout`, are typed validation
    /// errors before any node executes -- never interpreted as unlimited
    /// retries or an immediate-kill timeout. A `TimeoutPolicy` with BOTH
    /// fields `None` is a valid no-op.
    ///
    /// Checked one node at a time, returning the FIRST violation found --
    /// like [`WarGraph::validate_gates`], several distinct per-node rules
    /// here produce distinctly-shaped errors that do not collapse into one
    /// `Vec<String>`.
    fn validate_aegis_policy_values(&self) -> Result<(), EngineError> {
        for id in &self.node_order {
            let Some(aegis) = self.aegis_for(id) else {
                continue;
            };
            if let Some(retry) = &aegis.retry
                && retry.max_attempts == 0
            {
                return Err(EngineError::RetryPolicyInvalid {
                    node: id.clone(),
                    reason: "RetryPolicy.max_attempts must be at least 1, got 0".to_string(),
                });
            }
            if let Some(timeout) = &aegis.timeout {
                if timeout.run_timeout == Some(Duration::ZERO) {
                    return Err(EngineError::TimeoutPolicyInvalid {
                        node: id.clone(),
                        reason: "TimeoutPolicy.run_timeout must not be Duration::ZERO".to_string(),
                    });
                }
                if timeout.idle_timeout == Some(Duration::ZERO) {
                    return Err(EngineError::TimeoutPolicyInvalid {
                        node: id.clone(),
                        reason: "TimeoutPolicy.idle_timeout must not be Duration::ZERO".to_string(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Every `ErrorHandlerSpec::Route { to }` target reachable from any
    /// declared node's RESOLVED `Aegis` (own entry or `default_aegis`),
    /// deduplicated -- the set [`WarGraph::validate_eligible_set`] seeds
    /// into its reachability worklist and
    /// [`WarGraph::unschedulable_unfed_nodes`] exempts from its unfed-cycle
    /// survivors (D-21): a node named only by a Route is a declared runtime
    /// entry, exactly like a [`WarGraph::mark_dynamic_target`] node.
    fn route_targets(&self) -> HashSet<NodeId> {
        self.node_order
            .iter()
            .filter_map(|id| self.route_target_of(id))
            .cloned()
            .collect()
    }

    /// The `Route { to }` target of `id`'s RESOLVED `Aegis`, if its
    /// `on_error` is a `Route`.
    fn route_target_of(&self, id: &NodeId) -> Option<&NodeId> {
        match self.aegis_for(id).and_then(|a| a.on_error.as_ref()) {
            Some(ErrorHandlerSpec::Route { to, .. }) => Some(to),
            _ => None,
        }
    }

    /// D-21's handler-wiring clause (plan 25-10, FT-FR-11/12, T-25-46,
    /// T-25-49): for every node's RESOLVED `Aegis` (own entry or
    /// `default_aegis`) carrying an `on_error` handler --
    ///
    /// - `Route { to, .. }`: `to` must be a declared node
    ///   ([`EngineError::RouteTargetUnknown`]) and must not be a worker
    ///   template ([`EngineError::RouteTargetIsWorkerTemplate`] -- a worker
    ///   template runs only as a Muster task dispatch, so the message names
    ///   the alternative: handle it at the aggregator);
    /// - `Route { error_field, .. }`: `error_field` must be declared in the
    ///   schema ([`EngineError::RouteErrorFieldUndeclared`]) with a
    ///   dispatch other than `Sum`
    ///   ([`EngineError::RouteErrorFieldDispatchInvalid`] -- a serialized
    ///   `NodeError` object is not summable);
    /// - `Absorb { fallback_delta }`: every field the delta writes must be
    ///   declared ([`EngineError::AbsorbDeltaSchemaInvalid`]); an EMPTY
    ///   delta is legal and passes.
    ///
    /// Each class collects EVERY offender (in `node_order`, ENG-FR-04, so
    /// the message is deterministic) rather than failing on the first,
    /// matching the CF-01 discipline every sibling clause follows; the
    /// classes are checked shallowest-first (an undeclared target is
    /// structural, like `UnknownNode`; a field-level fault is more
    /// specific), so a graph with several fault classes sees one error
    /// naming the shallowest class's full offender list. A `Custom(name)`
    /// handler has no wiring of its own here -- its registration is
    /// [`WarGraph::validate_aegis_custom_registrations`]'s job, and its
    /// returned `Directive` is validated at runtime exactly as a node's own
    /// is.
    ///
    /// The shallowest class of all (D-22, plan 25-11): a `Route` sitting ON
    /// a worker template ([`WarGraph::add_worker_template`]). A mustered
    /// task's result is exactly one contribution to its Muster's
    /// aggregation, and routing out of a single task would leave that
    /// aggregation undefined -- so only `Absorb` and a delta-only `Custom`
    /// handler (enforced at dispatch, since delta-only is a runtime
    /// property) are permitted there, and the message names the
    /// alternative: handle the failure at the aggregator node.
    fn validate_aegis_handler_wiring(&self) -> Result<(), EngineError> {
        let mut template_handlers: Vec<String> = Vec::new();
        let mut unknown_targets: Vec<String> = Vec::new();
        let mut template_targets: Vec<String> = Vec::new();
        let mut undeclared_fields: Vec<String> = Vec::new();
        let mut summed_fields: Vec<String> = Vec::new();
        let mut absorb_fields: Vec<String> = Vec::new();
        for id in &self.node_order {
            let Some(on_error) = self.aegis_for(id).and_then(|a| a.on_error.as_ref()) else {
                continue;
            };
            if self.is_worker_template(id) && matches!(on_error, ErrorHandlerSpec::Route { .. }) {
                template_handlers.push(format!("{id}: Route on a worker template"));
            }
            match on_error {
                ErrorHandlerSpec::Route { to, error_field } => {
                    if !self.nodes.contains_key(to) {
                        unknown_targets.push(format!("{id}: Route target `{to}` is not declared"));
                    } else if self.is_worker_template(to) {
                        template_targets
                            .push(format!("{id}: Route target `{to}` is a worker template"));
                    }
                    match self.schema.field_spec(error_field) {
                        None => undeclared_fields.push(format!(
                            "{id}: error_field `{error_field}` is not declared in the schema"
                        )),
                        Some(spec) if matches!(spec.dispatch, DispatchRule::Sum) => summed_fields
                            .push(format!(
                                "{id}: error_field `{error_field}` is declared with \
                                 DispatchRule::Sum"
                            )),
                        Some(_) => {}
                    }
                }
                ErrorHandlerSpec::Absorb { fallback_delta } => {
                    let mut fields: Vec<&FieldName> = fallback_delta
                        .values
                        .keys()
                        .filter(|field| self.schema.field_spec(field).is_none())
                        .collect();
                    // `StateDelta.values` is a `HashMap`: sort so the
                    // offender list is deterministic (ENG-FR-04).
                    fields.sort();
                    for field in fields {
                        absorb_fields.push(format!(
                            "{id}: fallback_delta writes undeclared field `{field}`"
                        ));
                    }
                }
                // A `Custom` handler resolves through the registry clause;
                // `#[non_exhaustive]` on the spec enum requires the arm.
                _ => {}
            }
        }

        if !template_handlers.is_empty() {
            return Err(EngineError::HandlerNotAllowedOnWorkerTemplate {
                reason: format!(
                    "only Absorb and a delta-only Custom handler are allowed on a worker \
                     template: {} -- a mustered task's result is exactly one contribution to \
                     its Muster's aggregation, and aggregation semantics for a task that \
                     routes out of it are undefined today (routing out of a single mustered \
                     task is a deferred idea); handle the failure at the aggregator node \
                     instead, or Absorb it on the template so its fallback delta becomes that \
                     task's contribution",
                    template_handlers.join("; ")
                ),
                offenders: template_handlers,
            });
        }
        if !unknown_targets.is_empty() {
            return Err(EngineError::RouteTargetUnknown {
                reason: format!(
                    "Route {{ to }} must name a declared node: {} -- add the recovery node with \
                     WarGraph::add_node, or fix the target name",
                    unknown_targets.join("; ")
                ),
                offenders: unknown_targets,
            });
        }
        if !template_targets.is_empty() {
            return Err(EngineError::RouteTargetIsWorkerTemplate {
                reason: format!(
                    "Route {{ to }} must not name a worker template: {} -- a worker template runs \
                     only as a NextStep::Muster task dispatch, never as a routing target; handle \
                     the failure at the aggregator node instead (or Absorb it on the template so \
                     its fallback delta becomes that task's contribution)",
                    template_targets.join("; ")
                ),
                offenders: template_targets,
            });
        }
        if !undeclared_fields.is_empty() {
            return Err(EngineError::RouteErrorFieldUndeclared {
                reason: format!(
                    "Route {{ error_field }} must name a field declared in the BattlefieldSchema: \
                     {} -- the serialized NodeError is written there as an ordinary delta, which \
                     the merge would otherwise reject as an unknown field",
                    undeclared_fields.join("; ")
                ),
                offenders: undeclared_fields,
            });
        }
        if !summed_fields.is_empty() {
            return Err(EngineError::RouteErrorFieldDispatchInvalid {
                reason: format!(
                    "Route {{ error_field }} must not name a DispatchRule::Sum field: {} -- the \
                     value written there is a serialized NodeError JSON object, and an object \
                     cannot be summed; declare the field with LastWrite (or any non-Sum dispatch)",
                    summed_fields.join("; ")
                ),
                offenders: summed_fields,
            });
        }
        if !absorb_fields.is_empty() {
            return Err(EngineError::AbsorbDeltaSchemaInvalid {
                reason: format!(
                    "Absorb {{ fallback_delta }} must write only fields declared in the \
                     BattlefieldSchema: {} -- an empty fallback_delta is legal and merges nothing",
                    absorb_fields.join("; ")
                ),
                offenders: absorb_fields,
            });
        }
        Ok(())
    }

    /// D-13's fail-closed clause for `RetryPredicate::Custom`/
    /// `ErrorHandlerSpec::Custom` names (CF-01 precedent, FT-FR-13): every
    /// name reachable from any node's RESOLVED Aegis (own entry or
    /// `default_aegis`) must resolve in the corresponding `registries`
    /// registry, checked before any node executes -- an unregistered name
    /// never degrades to a default at runtime. Collects EVERY offender
    /// PER CATEGORY, mirroring [`WarGraph::validate_edge_evaluators`]'s
    /// discipline; the retry-predicate category is checked first (shallower
    /// section of the same `Aegis`, matching `retry` preceding `on_error` in
    /// declaration order).
    fn validate_aegis_custom_registrations(
        &self,
        registries: &EngineRegistries,
    ) -> Result<(), EngineError> {
        let mut retry_names: Vec<String> = Vec::new();
        let mut handler_names: Vec<String> = Vec::new();
        for id in &self.node_order {
            let Some(aegis) = self.aegis_for(id) else {
                continue;
            };
            if let Some(retry) = &aegis.retry
                && let RetryPredicate::Custom(name) = &retry.retry_on
                && !registries.retry_predicates.contains(name)
            {
                retry_names.push(name.clone());
            }
            if let Some(ErrorHandlerSpec::Custom(name)) = &aegis.on_error
                && !registries.error_handlers.contains(name)
            {
                handler_names.push(name.clone());
            }
        }
        retry_names.sort_unstable();
        retry_names.dedup();
        if !retry_names.is_empty() {
            return Err(EngineError::UnregisteredRetryPredicate { names: retry_names });
        }
        handler_names.sort_unstable();
        handler_names.dedup();
        if !handler_names.is_empty() {
            return Err(EngineError::UnregisteredErrorHandler {
                names: handler_names,
            });
        }
        Ok(())
    }

    /// CF-FR-16 / D-19's recursive-embedding + child-validation clause: for
    /// every `NodeSpec::Battalion` node, walks a path-set of CHILD
    /// FINGERPRINTS (never pointer identity -- an immutable `Arc<WarGraph>`
    /// cannot literally self-contain, so this check is defensive against
    /// two structurally identical graphs embedded in a cycle, and it
    /// bounds nesting depth by construction) and rejects a repeated
    /// fingerprint with `EngineError::RecursiveEmbedding`, naming the full
    /// descent path. Otherwise validates the child recursively with the
    /// SAME `custom_dispatch`/`edge_evaluators` registries the parent was
    /// given (D-19) -- extending CF-01's fail-closed contract into
    /// subgraphs, so a `Custom` dispatch rule or edge condition inside a
    /// child fails closed exactly as it does in the parent -- before
    /// descending into that child's OWN Battalion children.
    fn validate_battalion_children(
        &self,
        custom_dispatch: &CustomDispatchResolver,
        registries: &EngineRegistries,
        ancestry: &[GraphFingerprint],
    ) -> Result<(), EngineError> {
        for id in &self.node_order {
            let Some(NodeSpec::Battalion { graph: child, .. }) = self.nodes.get(id) else {
                continue;
            };
            let child_fp = child.fingerprint();
            if ancestry.contains(&child_fp) {
                let mut path = ancestry.to_vec();
                path.push(child_fp);
                let rendered = path
                    .iter()
                    .map(GraphFingerprint::as_str)
                    .collect::<Vec<_>>()
                    .join(" -> ");
                return Err(EngineError::RecursiveEmbedding {
                    path,
                    reason: format!(
                        "battalion node {id} embeds a child whose fingerprint already appears \
                         on its own descent path: {rendered}"
                    ),
                });
            }
            // D-19: the child is validated with the SAME registries, so an
            // unregistered Custom dispatch/edge name inside it fails
            // validation exactly as it would in the parent -- this is what
            // extends CF-01's fail-closed contract into subgraphs, and it
            // also runs the child's own eligible-set/schedulable checks, so
            // a structurally broken child fails the PARENT's validate too.
            //
            // WR-01 (23-REVIEW.md): calls `validate_non_recursive`, NOT
            // `validate` -- `validate` would re-enter this same
            // `validate_battalion_children` walk a second time, seeded with
            // a freshly-truncated single-fingerprint ancestry that can
            // never itself detect a cycle spanning more than the immediate
            // child, making that inner traversal pure redundant work. Only
            // the explicit call below, carrying the correct full-depth
            // `next_ancestry`, can ever find a recursive embedding. Doing
            // both (the old behavior) compounded level over level into
            // O(2^N) total validate() calls for a chain of N nested
            // Battalion nodes rather than O(N).
            child.validate_non_recursive(custom_dispatch, registries)?;
            let mut next_ancestry = ancestry.to_vec();
            next_ancestry.push(child_fp);
            child.validate_battalion_children(custom_dispatch, registries, &next_ancestry)?;
        }
        Ok(())
    }

    /// CF-03 / D-15's namespace-reservation clause: a Battlefield schema
    /// field whose name starts with the `muster.` prefix is rejected, so
    /// `{muster.payload}`/`{muster.task_key}` in an `InputMapping` template
    /// are unambiguously `NodeContext.muster` references and can never be
    /// shadowed by a same-named schema field the Battlefield would
    /// otherwise resolve them from. Collects every offending field name,
    /// mirroring [`WarGraph::validate_edge_evaluators`]'s "report the whole
    /// problem at once" discipline.
    fn validate_muster_prefix_schema_fields(&self) -> Result<(), EngineError> {
        let mut fields: Vec<String> = self
            .schema
            .fields
            .iter()
            .filter(|f| f.name.as_str().starts_with("muster."))
            .map(|f| f.name.as_str().to_string())
            .collect();
        if fields.is_empty() {
            return Ok(());
        }
        fields.sort_unstable();
        Err(EngineError::MusterPrefixSchemaField {
            fields,
            reason: "the muster. prefix is reserved for {muster.payload}/{muster.task_key} \
                     InputMapping placeholders, resolved from a Muster worker's NodeContext, \
                     never from the Battlefield -- rename the schema field"
                .to_string(),
        })
    }

    /// HITL-01 / D-07's namespace-reservation clause (23 D-15's precedent,
    /// extended): a Battlefield schema field whose name starts with the
    /// `parley.` prefix is rejected, so `{parley.value}`/`{parley.prompt}`/
    /// `{parley.kind}`/`{parley.responded_by}` in an `InputMapping` template
    /// are unambiguously a parleying node's own `ParleyResponse` references
    /// and can never be shadowed by a same-named schema field the
    /// Battlefield would otherwise resolve them from (T-24-09). Collects
    /// every offending field name, mirroring
    /// [`WarGraph::validate_muster_prefix_schema_fields`]'s "report the
    /// whole problem at once" discipline.
    fn validate_parley_prefix_schema_fields(&self) -> Result<(), EngineError> {
        let mut fields: Vec<String> = self
            .schema
            .fields
            .iter()
            .filter(|f| f.name.as_str().starts_with("parley."))
            .map(|f| f.name.as_str().to_string())
            .collect();
        if fields.is_empty() {
            return Ok(());
        }
        fields.sort_unstable();
        Err(EngineError::ParleyPrefixSchemaField {
            fields,
            reason: "the parley. prefix is reserved for {parley.value}/{parley.prompt}/\
                     {parley.kind}/{parley.responded_by} InputMapping placeholders, resolved \
                     from a parleying node's own NodeContext ParleyResponse, never from the \
                     Battlefield -- rename the schema field"
                .to_string(),
        })
    }

    /// HITL-01, D-05's Gate well-formedness clause: for every
    /// [`NodeSpec::Gate`] node, `output_field` is required for
    /// `ParleyKind::Approval`/`Choice`/`FreeText` and must be `None` for
    /// `ParleyKind::StateEdit`; when present, the field must exist in the
    /// graph's schema with a type compatible with the Gate's `kind`
    /// (`Approval` -> `Bool` or `String`; `Choice`/`FreeText` -> `String`,
    /// per [`gate_output_field_is_type_compatible`]). An
    /// `on_expire: OnExpire::ResumeWithDefault` value is checked against its
    /// own `kind` through [`validate_parley_value_for_kind`] -- the SAME
    /// per-kind validator `WarEngine::resume_with` applies to a real
    /// submitted response (D-12, T-24-06) -- never a second, weaker check.
    ///
    /// Checked one Gate at a time, in `node_order`, returning the FIRST
    /// violation found -- unlike
    /// [`WarGraph::validate_muster_prefix_schema_fields`]'s "report every
    /// offender" discipline, a single Gate's several distinct rules produce
    /// distinctly-shaped, differently-typed errors that do not collapse
    /// into one `Vec<String>`.
    fn validate_gates(&self) -> Result<(), EngineError> {
        for id in &self.node_order {
            let Some(NodeSpec::Gate {
                request,
                output_field,
            }) = self.nodes.get(id)
            else {
                continue;
            };

            let requires_output_field = !matches!(request.kind, ParleyKind::StateEdit);
            match (requires_output_field, output_field) {
                (true, None) => {
                    return Err(EngineError::GateOutputFieldRequired {
                        node: id.clone(),
                        kind: request.kind.clone(),
                    });
                }
                (false, Some(field)) => {
                    return Err(EngineError::GateOutputFieldMustBeAbsent {
                        node: id.clone(),
                        field: field.clone(),
                    });
                }
                _ => {}
            }

            if let Some(field) = output_field {
                let spec = self.schema.field_spec(field).ok_or_else(|| {
                    EngineError::GateOutputFieldUnknown {
                        node: id.clone(),
                        field: field.clone(),
                    }
                })?;
                if let Err(reason) = gate_output_field_is_type_compatible(&request.kind, spec) {
                    return Err(EngineError::GateOutputFieldTypeIncompatible {
                        node: id.clone(),
                        field: field.clone(),
                        kind: request.kind.clone(),
                        reason,
                    });
                }
            }

            if let OnExpire::ResumeWithDefault(value) = &request.on_expire
                && let Err(reason) =
                    validate_parley_value_for_kind(&request.kind, request.choices.as_deref(), value)
            {
                return Err(EngineError::GateResumeWithDefaultInvalid {
                    node: id.clone(),
                    kind: request.kind.clone(),
                    reason,
                });
            }
        }
        Ok(())
    }

    /// CF-03 / D-12's worker-template well-formedness clause: a node marked
    /// [`WarGraph::add_worker_template`] runs only when mustered (CF-FR-10),
    /// so it may not double as an entry point, and no static edge may
    /// target it (only `NextStep::Muster` ever dispatches it). A worker
    /// template MAY have static outgoing edges (e.g. to a `defer`-marked
    /// aggregator, D-17) -- only its INCOMING side is restricted. Collects
    /// every offender of each clause, mirroring
    /// [`WarGraph::validate_edge_evaluators`]'s discipline.
    fn validate_worker_templates(&self) -> Result<(), EngineError> {
        let mut entry_offenders: Vec<NodeId> = self
            .worker_templates
            .iter()
            .filter(|id| self.entry.contains(id))
            .cloned()
            .collect();
        if !entry_offenders.is_empty() {
            entry_offenders.sort();
            let names = entry_offenders
                .iter()
                .map(NodeId::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(EngineError::WorkerTemplateIsEntry {
                nodes: entry_offenders,
                reason: format!(
                    "worker template(s) declared as entry point(s): {names} -- a worker \
                     template runs only when mustered, never on its own"
                ),
            });
        }

        let mut incoming_offenders: Vec<NodeId> = self
            .worker_templates
            .iter()
            .filter(|id| self.edges.iter().any(|e| &e.to == *id))
            .cloned()
            .collect();
        if !incoming_offenders.is_empty() {
            incoming_offenders.sort();
            let names = incoming_offenders
                .iter()
                .map(NodeId::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(EngineError::WorkerTemplateHasStaticIncomingEdge {
                nodes: incoming_offenders,
                reason: format!(
                    "worker template(s) with a static incoming edge: {names} -- a worker \
                     template runs only as a NextStep::Muster task dispatch, so no static edge \
                     may target it"
                ),
            });
        }

        Ok(())
    }

    /// BUG-01 / CF-FR-02's fail-closed clause: every declared edge carrying
    /// `EdgeCondition::Custom(name)` must resolve to a registered evaluator
    /// in `edge_evaluators`, checked here -- before any node executes --
    /// so an unregistered custom condition never silently defaults to
    /// always-true (the defect this clause replaces, `BUG-01`). Collects
    /// EVERY offending name, sorted and deduplicated, rather than failing
    /// on the first, matching [`WarGraph::validate_eligible_set`]'s
    /// "report the whole problem at once" discipline. Checked before the
    /// eligible-set clause since an unregistered custom condition is a
    /// more specific, more actionable problem than a reachability failure
    /// the same graph might also have.
    fn validate_edge_evaluators(
        &self,
        edge_evaluators: &EdgeEvaluatorRegistry,
    ) -> Result<(), EngineError> {
        let mut names: Vec<String> = self
            .edges
            .iter()
            .filter_map(|edge| match &edge.condition {
                Some(EdgeCondition::Custom(name)) if !edge_evaluators.contains(name) => {
                    Some(name.clone())
                }
                _ => None,
            })
            .collect();
        names.sort_unstable();
        names.dedup();
        if names.is_empty() {
            return Ok(());
        }
        Err(EngineError::UnregisteredEdgeCondition { names })
    }

    /// ENG-FR-02a / BUG-02's eligible-set reachability check, factored out
    /// of [`WarGraph::validate`] only for readability -- always called last
    /// from there, never on its own.
    fn validate_eligible_set(&self) -> Result<(), EngineError> {
        // A graph that declares nodes but never calls `add_entry` at all:
        // every node is trivially unreachable regardless of edges or
        // dynamic-target markers, since nothing seeds the worklist below
        // and a dynamic target only ever fires from a LIVE run that has to
        // start somewhere. Naming the absent entry point as the cause
        // avoids listing every node in the graph with a generic
        // reachability message that would bury the actual mistake.
        if self.entry.is_empty() && !self.nodes.is_empty() {
            return Err(EngineError::UnreachableNode {
                nodes: self.node_order.clone(),
                reason: format!(
                    "no entry point declared: {} node(s) registered but WarGraph::add_entry \
                     was never called, so every node is unreachable regardless of edges or \
                     dynamic_target markers -- declare at least one entry node",
                    self.node_order.len()
                ),
            });
        }

        // The eligible set: entry nodes, dynamic-target-marked nodes and
        // worker-template-marked nodes, expanded by following declared
        // edges to a fixed point (edge CONDITIONS are ignored here -- they
        // are runtime values, and a statically-declared edge is what
        // proves intent for this static check). Worker templates (CF-03,
        // D-12) are reachable only via dynamic fan-out (`NextStep::Muster`),
        // never a static edge, so they are seeded exactly like a
        // `dynamic_target` -- the SAME worklist this function's rustdoc
        // already named as the unfilled seam for exactly this concept. The
        // fourth source of eligibility (plan 25-10, D-21) plugs into this
        // same worklist at its documented insertion point: a node named as
        // the `Route { to }` target of an ELIGIBLE node's resolved Aegis
        // `on_error` policy becomes eligible the moment that node does --
        // which is why this is a fixed point rather than a single pass: a
        // route target discovered late can itself carry outgoing edges
        // that need re-expanding. No `mark_dynamic_target` call is needed
        // for a recovery node reachable only by routing.
        let mut eligible: HashSet<NodeId> = HashSet::new();
        let mut worklist: Vec<NodeId> = Vec::new();
        for id in self
            .entry
            .iter()
            .chain(self.dynamic_targets.iter())
            .chain(self.worker_templates.iter())
        {
            if eligible.insert(id.clone()) {
                worklist.push(id.clone());
            }
        }
        while let Some(current) = worklist.pop() {
            for edge in &self.edges {
                if edge.from == current && eligible.insert(edge.to.clone()) {
                    worklist.push(edge.to.clone());
                }
            }
            // --- plan 25-10, D-21: the eligible node's own Route target
            // (aegis sidecar, resolved through `aegis_for`) joins the
            // worklist exactly like a static successor would.
            if let Some(target) = self.route_target_of(&current)
                && eligible.insert(target.clone())
            {
                worklist.push(target.clone());
            }
        }

        // Every declared node outside the eligible set is an offender,
        // collected in `node_order` (registration order, ENG-FR-04) so the
        // message is deterministic across runs, never `HashMap` order.
        let offenders: Vec<NodeId> = self
            .node_order
            .iter()
            .filter(|id| !eligible.contains(*id))
            .cloned()
            .collect();
        if offenders.is_empty() {
            return Ok(());
        }

        let names = offenders
            .iter()
            .map(NodeId::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        Err(EngineError::UnreachableNode {
            nodes: offenders,
            reason: format!(
                "unreachable from entry and not marked dynamic_target: {names} -- make \
                 reachable via a static edge from an entry node, or mark with \
                 WarGraph::mark_dynamic_target if it is a runtime jump target"
            ),
        })
    }

    /// D-03's fixpoint: every declared node that can NEVER receive a fired
    /// edge from outside its own component, and therefore can never be
    /// bootstrapped by ENG-FR-06a's starvation-release pass
    /// (`superstep::starved_release`) -- that pass only ever releases a node
    /// already holding at least one fresh fired incoming edge, and a
    /// component fed only by its own members can never produce one.
    ///
    /// Seeds `unfed` with every declared node that is NOT an entry point and
    /// has at least one incoming edge (a node with zero incoming edges is
    /// the eligible-set clause's problem, not this one's), then repeatedly
    /// removes any node that has an incoming edge whose source is NOT
    /// itself still in `unfed` -- such a node can receive a fired edge from
    /// outside the shrinking set, and is therefore reachable by the
    /// starvation release once that outside source runs. What survives to a
    /// fixpoint is exactly the node set of one or more components with no
    /// edge crossing in from anywhere else.
    ///
    /// Nodes marked [`WarGraph::mark_dynamic_target`] are removed from the
    /// survivors after the fixpoint converges: a dynamic target is the
    /// declared runtime-entry escape hatch (ENG-FR-02a / BUG-02) and is
    /// exempt from this check for the same reason it is exempt from the
    /// eligible-set check. A `Route { to }` target of any node's resolved
    /// Aegis (plan 25-10, D-21) is on the same exclusion list for the same
    /// reason: the failed node's handler admits it directly into the next
    /// Vanguard. (A worker template never has an incoming edge at all --
    /// `validate_worker_templates` rejects one -- so it never enters
    /// `unfed` and needs no exemption here.)
    ///
    /// Returns the survivors in `self.node_order` order (ENG-FR-04,
    /// deterministic, never `HashMap`/`HashSet` order).
    fn unschedulable_unfed_nodes(&self) -> Vec<NodeId> {
        let entry_set: HashSet<&NodeId> = self.entry.iter().collect();
        let mut incoming: HashMap<&NodeId, Vec<&NodeId>> = HashMap::new();
        for edge in &self.edges {
            incoming.entry(&edge.to).or_default().push(&edge.from);
        }

        let mut unfed: HashSet<NodeId> = self
            .node_order
            .iter()
            .filter(|id| !entry_set.contains(id) && incoming.contains_key(id))
            .cloned()
            .collect();

        loop {
            let to_remove: Vec<NodeId> = unfed
                .iter()
                .filter(|node| {
                    let sources = incoming.get(*node).cloned().unwrap_or_default();
                    sources.iter().any(|source| !unfed.contains(*source))
                })
                .cloned()
                .collect();
            if to_remove.is_empty() {
                break;
            }
            for node in to_remove {
                unfed.remove(&node);
            }
        }

        // --- plan 25-10, D-21: a `Route { to }` target joins the same
        // exclusion list a `dynamic_target` is on -- it is a declared
        // runtime entry the failed node's handler admits directly into the
        // next Vanguard, so a component fed only through it is schedulable.
        let route_targets = self.route_targets();
        self.node_order
            .iter()
            .filter(|id| {
                unfed.contains(*id)
                    && !self.dynamic_targets.contains(*id)
                    && !route_targets.contains(*id)
            })
            .cloned()
            .collect()
    }

    /// D-03's `validate()` clause consuming
    /// [`WarGraph::unschedulable_unfed_nodes`] -- see that method for the
    /// fixpoint rule, and [`EngineError::UnschedulableCycle`] for why this
    /// check exists and why it is checked last. Factored out only for
    /// readability, exactly as [`WarGraph::validate_eligible_set`] is --
    /// always called last from [`WarGraph::validate`], never on its own.
    fn validate_schedulable(&self) -> Result<(), EngineError> {
        let offenders = self.unschedulable_unfed_nodes();
        if offenders.is_empty() {
            return Ok(());
        }

        let names = offenders
            .iter()
            .map(NodeId::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        Err(EngineError::UnschedulableCycle {
            nodes: offenders,
            reason: format!(
                "no edge from outside the component reaches: {names} -- ENG-FR-06a's \
                 starvation release can only bootstrap a cycle already holding a fresh fired \
                 edge from an external source, so this component can never take its first \
                 turn -- feed it from an entry-reachable node outside the component, or mark \
                 its entry point with WarGraph::mark_dynamic_target if it is a runtime jump \
                 target"
            ),
        })
    }

    /// Compute this graph's stable content fingerprint (ENG-FR-14 / CR-01,
    /// D-15): a hash over every scheduling- and merge-relevant graph
    /// property --
    ///
    /// - node ids, plus each `NodeSpec::Paladin`'s `output_field` (a
    ///   `Function` node writes an unambiguous "no output field" marker
    ///   instead, so a node named `x` with no output field can never
    ///   produce the same bytes as one with an empty one);
    /// - edges, by `from`/`to` plus the edge's serde-canonical
    ///   `EdgeCondition`;
    /// - schema field names, plus each field's serde-canonical
    ///   `DispatchRule`;
    /// - the declared entry set (`self.entry`);
    /// - `self.defer_flags`;
    /// - `self.dynamic_targets`.
    ///
    /// Deliberately NOT covered (ENG-FR-14): Paladin prompts, model names,
    /// `InputMapping` templates, or `EngineLimits` -- raising a limit or
    /// tuning a prompt to let a resumed run continue is a legitimate
    /// operator action and must not trip `EngineError::GraphMismatch`.
    ///
    /// **`v3` (Phase 23, D-18)** adds three more sections, hashed for the
    /// same reason as everything above: each changes scheduling or merge
    /// semantics, so a resumed run over a graph that changed one of them
    /// without a fingerprint move would silently execute a materially
    /// different graph than the one that was checkpointed.
    ///
    /// - `self.worker_templates` (CF-03): the sorted worker-template node
    ///   id set.
    /// - Per `NodeSpec::Battalion` node, walked in `node_order` (not
    ///   sorted -- `node_order` is already `HashMap`-independent): the node
    ///   id, the child graph's own [`WarGraph::fingerprint`] string (hashing
    ///   the child's fingerprint rather than walking its structure inline
    ///   keeps this compositional and bounded), the `StateMap`'s `inputs`
    ///   and `outputs` pairs in their declared order (semantic, not sorted
    ///   -- a `StateMap` is a list of mappings), and `restart_on_resume`.
    /// - Per `NodeSpec::Paladin` node, also walked in `node_order`: its
    ///   `DirectiveParser` (hashed through its serde-canonical
    ///   representation, matching the existing `EdgeCondition`/
    ///   `DispatchRule` precedent below -- this captures both the parser
    ///   kind and, where `StructuredDirective` carries one, its
    ///   `on_parse_error` in a single field).
    ///
    /// Still deliberately NOT covered: every `EngineLimits` field including
    /// `max_muster_tasks` (RESEARCH.md Pitfall 5) -- raising an operator
    /// limit to let a resumed run continue must not trip `GraphMismatch`
    /// any more under `v3` than it did under `v2`.
    ///
    /// **`v4` (Phase 24, D-09)** adds one more section for the new
    /// [`NodeSpec::Gate`] node (HITL-01): everything about a Gate that
    /// changes scheduling or merge -- `kind`, `output_field`, `choices`
    /// and the `on_expire` DISCRIMINANT kind (never its `ResumeWithDefault`
    /// payload value, which does not change routing) -- sorted by node id,
    /// walked in `node_order` and written through the crate-private
    /// `push_field` helper, the same
    /// discipline as every prior section. Deliberately NOT covered:
    /// `prompt_template`, `payload_template` and `expires_in` -- matching
    /// how a Paladin's prompt and `InputMapping` templates are already
    /// excluded above, hot-swapping a Gate's rendered text or expiry window
    /// is a legitimate operator action and must not trip `GraphMismatch`.
    ///
    /// **A Gate's own `on_expire` payload deserves the same fixed-width
    /// discipline `restart_on_resume`'s tag byte follows.** Only the
    /// discriminant (`"FailRun"` / `"ResumeWithDefault"`, a fixed short
    /// string through `push_field`) is hashed, never
    /// `serde_json::to_string(&on_expire)` -- that would embed the
    /// `ResumeWithDefault` payload value ENG-FR-14 excludes.
    ///
    /// The edge condition and dispatch rule are hashed through their serde
    /// representation (`serde_json::to_string`), never through `Debug`: a
    /// `#[derive(Debug)]` change on either type would otherwise silently
    /// move every stored fingerprint with no compiler warning, while the
    /// serde representation is a stable, versioned contract (D-16). A
    /// serialization failure degrades to stable empty bytes rather than a
    /// panic, matching `evaluate_edge_condition`'s existing
    /// `unwrap_or_default()` convention.
    ///
    /// Every collection above is sorted before hashing (node ids, edges,
    /// schema fields, entry set, defer flags, dynamic targets), so the
    /// result never depends on `HashMap`/`HashSet` iteration order
    /// (RESEARCH.md Pitfall 5).
    ///
    /// **Length-prefixed encoding (Phase 22.1 CR-01, D-17, `v2`).** Every
    /// variable-length field (through the crate-private `push_field` helper)
    /// is preceded by its byte length
    /// as a fixed-width 8-byte little-endian integer before its bytes are
    /// written, so no byte sequence can be reinterpreted as a different
    /// split across a field or node/edge boundary. The prior `v1` encoding
    /// joined fields with unescaped ASCII delimiters (`|`, `-`, `:`) that
    /// were themselves legal characters inside a `NodeId`/`FieldName`
    /// (neither type restricts its character set beyond non-emptiness), so
    /// two structurally different graphs could be crafted to fingerprint
    /// identically -- e.g. two Function nodes `"a"` and `"b"` versus a
    /// single Function node named `"a|nf|b"`. `GRAPH_FINGERPRINT_VERSION`
    /// was bumped to `"v2"` alongside this fix (`paladin-core`'s
    /// `waypoint.rs`) so every fingerprint stored under the old encoding is
    /// recognized as a version-tag mismatch on `resume` rather than
    /// silently reinterpreted under the new one.
    ///
    /// The three `v3` sections above follow the exact same discipline: every
    /// variable-length field goes through the crate-private `push_field`
    /// helper, and the two
    /// variable-length `StateMap` lists are each preceded by their own
    /// element COUNT as a fixed-width 8-byte little-endian integer (written
    /// directly, matching the "has output field" tag byte's existing
    /// fixed-width-marker precedent) before their length-prefixed pairs --
    /// without an explicit count, a pair could be shifted from `outputs`
    /// into `inputs` (or vice versa) without changing the concatenated
    /// bytes, reintroducing exactly the split-ambiguity class CR-01 fixed.
    /// `restart_on_resume` is written as a single fixed-width tag byte for
    /// the same reason the "has output field" marker is.
    ///
    /// A golden hex test pins the exact output of a fixture exercising
    /// every hashed property (`engine::graph::tests::
    /// fingerprint_golden_hex_v5`); changing this
    /// function's byte layout invalidates every stored Waypoint's
    /// fingerprint and must not be done without a deliberate format-version
    /// bump (D-17).
    ///
    /// **`v5` (Phase 25, D-11) adds one more section for each node's
    /// resolved [`Aegis`] (plan 25-03) -- and the split it draws is a RULE,
    /// not a list, so the next phase adding a policy field knows which side
    /// it belongs on without re-deriving the rationale:** a field is hashed
    /// here if and only if changing it changes ROUTING or MERGE semantics --
    /// which node runs next, or what a node's own delta looks like once
    /// applied. `on_error` picks a different node/delta/routing outcome on
    /// failure, so it is hashed; `cache` decides whether a node's delta is
    /// served from a prior result rather than recomputed, so it is hashed
    /// too. `retry` and `timeout` are pure TUNING -- how many times an
    /// attempt is retried and how long it is allowed to run before either
    /// still converges on THE SAME delta and THE SAME routing outcome -- so
    /// neither contributes one byte, exactly like every [`EngineLimits`]
    /// field (Phase 23 D-18). Both `on_error` and `cache` are read from each
    /// node's OWN [`WarGraph::set_aegis`] sidecar entry ONLY -- never the
    /// [`WarGraph::aegis_for`]-RESOLVED value -- sorted by node id and
    /// written through the crate-private `push_field` helper exactly like
    /// every other section; the
    /// graph's own `default_aegis` is hashed SEPARATELY, as its own
    /// length-prefixed sub-section. Reading the raw sidecar rather than the
    /// resolved value is deliberate: it is what makes a graph that sets a
    /// `default_aegis` policy distinguishable from a graph that sets the
    /// IDENTICAL policy on every node individually via `set_aegis` -- the
    /// two would hash identically under the resolved value, silently
    /// erasing a real authoring difference the fingerprint exists to
    /// capture.
    ///
    /// **`v6` (Phase 26, D-29) adds one more section for each
    /// `NodeSpec::Paladin` node's `output_schema` (RT-FR-19, plan 26-18):**
    /// a node's `output_schema` genuinely changes what it produces --
    /// writing a parsed JSON object rather than a plain string -- and
    /// therefore what downstream state contains, so it is hashed by the
    /// same rule `v5` states for `on_error`/`cache` (changes ROUTING or
    /// MERGE semantics), unlike `EngineLimits`, which stays pure tuning
    /// (Phase 23 D-18). Encoded exactly like the `directive_parsers`
    /// section above it: a "has output_schema" tag byte, then, when
    /// present, the canonical serde JSON of the `SchemaRef` itself -- the
    /// schema value for `Inline`, the registered name for `Registered` --
    /// length-prefixed through the crate-private `push_field` helper, sorted
    /// by node id via
    /// `node_order` (already `HashMap`-independent).
    pub fn fingerprint(&self) -> GraphFingerprint {
        let mut node_ids: Vec<&NodeId> = self.nodes.keys().collect();
        node_ids.sort();

        let mut edges: Vec<&EdgeSpec> = self.edges.iter().collect();
        edges.sort_by(|a, b| {
            (a.from.as_str(), a.to.as_str()).cmp(&(b.from.as_str(), b.to.as_str()))
        });

        let mut fields: Vec<_> = self.schema.fields.iter().collect();
        fields.sort_by(|a, b| a.name.as_str().cmp(b.name.as_str()));

        let mut entry_ids: Vec<&NodeId> = self.entry.iter().collect();
        entry_ids.sort();

        let mut defer_ids: Vec<&NodeId> = self.defer_flags.iter().collect();
        defer_ids.sort();

        let mut dynamic_target_ids: Vec<&NodeId> = self.dynamic_targets.iter().collect();
        dynamic_target_ids.sort();

        let mut worker_template_ids: Vec<&NodeId> = self.worker_templates.iter().collect();
        worker_template_ids.sort();

        let mut buf = Vec::new();
        buf.extend_from_slice(b"nodes:");
        for id in &node_ids {
            push_field(&mut buf, id.as_str().as_bytes());
            match self.nodes.get(*id) {
                Some(NodeSpec::Paladin { output_field, .. }) => {
                    buf.push(1); // "has output field" tag
                    push_field(&mut buf, output_field.as_str().as_bytes());
                }
                _ => {
                    buf.push(0); // "no output field" tag
                }
            }
        }
        buf.extend_from_slice(b";edges:");
        for edge in &edges {
            push_field(&mut buf, edge.from.as_str().as_bytes());
            push_field(&mut buf, edge.to.as_str().as_bytes());
            let condition_json = canonical_edge_condition(&edge.condition);
            push_field(&mut buf, condition_json.as_bytes());
        }
        buf.extend_from_slice(b";schema:");
        for field in &fields {
            push_field(&mut buf, field.name.as_str().as_bytes());
            let dispatch_json = serde_json::to_string(&field.dispatch).unwrap_or_default();
            push_field(&mut buf, dispatch_json.as_bytes());
        }
        buf.extend_from_slice(b";entry:");
        for id in &entry_ids {
            push_field(&mut buf, id.as_str().as_bytes());
        }
        buf.extend_from_slice(b";defer_flags:");
        for id in &defer_ids {
            push_field(&mut buf, id.as_str().as_bytes());
        }
        buf.extend_from_slice(b";dynamic_targets:");
        for id in &dynamic_target_ids {
            push_field(&mut buf, id.as_str().as_bytes());
        }
        // --- v3 (Phase 23, D-18): three new scheduling/merge-relevant
        // sections, see `fingerprint`'s rustdoc above for the collision
        // analysis behind the StateMap element-count prefixes.
        buf.extend_from_slice(b";worker_templates:");
        for id in &worker_template_ids {
            push_field(&mut buf, id.as_str().as_bytes());
        }
        buf.extend_from_slice(b";battalion:");
        for id in &self.node_order {
            let Some(NodeSpec::Battalion {
                graph: child,
                state_map,
                restart_on_resume,
            }) = self.nodes.get(id)
            else {
                continue;
            };
            push_field(&mut buf, id.as_str().as_bytes());
            push_field(&mut buf, child.fingerprint().as_str().as_bytes());
            buf.extend_from_slice(&(state_map.inputs.len() as u64).to_le_bytes());
            for (parent_field, child_field) in &state_map.inputs {
                push_field(&mut buf, parent_field.as_str().as_bytes());
                push_field(&mut buf, child_field.as_str().as_bytes());
            }
            buf.extend_from_slice(&(state_map.outputs.len() as u64).to_le_bytes());
            for (child_field, parent_field) in &state_map.outputs {
                push_field(&mut buf, child_field.as_str().as_bytes());
                push_field(&mut buf, parent_field.as_str().as_bytes());
            }
            buf.push(if *restart_on_resume { 1 } else { 0 });
        }
        buf.extend_from_slice(b";directive_parsers:");
        for id in &self.node_order {
            let Some(NodeSpec::Paladin {
                directive_parser, ..
            }) = self.nodes.get(id)
            else {
                continue;
            };
            push_field(&mut buf, id.as_str().as_bytes());
            let parser_json = serde_json::to_string(directive_parser).unwrap_or_default();
            push_field(&mut buf, parser_json.as_bytes());
        }
        // --- v6 (Phase 26, D-29): one more scheduling/merge-relevant
        // section for each `NodeSpec::Paladin` node's `output_schema` --
        // canonical JSON of the `SchemaRef` (the inline schema value, or the
        // registered name), preceded by a "has output_schema" tag byte
        // exactly like the "has output field" marker above. A node's
        // `output_schema` changes what it produces (and therefore what
        // downstream state contains), so it is hashed here -- unlike
        // `EngineLimits`, which stays excluded as tuning (Phase 23 D-18).
        buf.extend_from_slice(b";output_schemas:");
        for id in &self.node_order {
            let Some(NodeSpec::Paladin { output_schema, .. }) = self.nodes.get(id) else {
                continue;
            };
            push_field(&mut buf, id.as_str().as_bytes());
            match output_schema {
                Some(schema_ref) => {
                    buf.push(1); // "has output_schema" tag
                    let schema_json = serde_json::to_string(schema_ref).unwrap_or_default();
                    push_field(&mut buf, schema_json.as_bytes());
                }
                None => buf.push(0), // "no output_schema" tag
            }
        }
        // --- v4 (Phase 24, D-09): one more scheduling/merge-relevant
        // section for NodeSpec::Gate, see `fingerprint`'s rustdoc above for
        // the exact fields hashed and excluded.
        buf.extend_from_slice(b";gates:");
        for id in &self.node_order {
            let Some(NodeSpec::Gate {
                request,
                output_field,
            }) = self.nodes.get(id)
            else {
                continue;
            };
            push_field(&mut buf, id.as_str().as_bytes());
            let kind_json = serde_json::to_string(&request.kind).unwrap_or_default();
            push_field(&mut buf, kind_json.as_bytes());
            match output_field {
                Some(field) => {
                    buf.push(1); // "has output field" tag
                    push_field(&mut buf, field.as_str().as_bytes());
                }
                None => buf.push(0), // "no output field" tag
            }
            match &request.choices {
                Some(choices) => {
                    buf.push(1); // "has choices" tag
                    buf.extend_from_slice(&(choices.len() as u64).to_le_bytes());
                    for choice in choices {
                        push_field(&mut buf, choice.as_bytes());
                    }
                }
                None => buf.push(0), // "no choices" tag
            }
            push_field(&mut buf, on_expire_kind_tag(&request.on_expire).as_bytes());
        }
        // --- v5 (Phase 25, D-11): one more scheduling/merge-relevant
        // section for each node's OWN `set_aegis` sidecar entry -- see
        // `fingerprint`'s rustdoc above for the hash/exclude rule. ONLY
        // `on_error` and `cache` contribute; `retry` and `timeout` never
        // write a single byte. Walks `self.aegis` (the raw sidecar), NEVER
        // `aegis_for`'s resolved value -- see the rustdoc note on why.
        buf.extend_from_slice(b";aegis:");
        let mut aegis_ids: Vec<&NodeId> = self.aegis.keys().collect();
        aegis_ids.sort();
        for id in &aegis_ids {
            let Some(aegis) = self.aegis.get(*id) else {
                continue;
            };
            push_field(&mut buf, id.as_str().as_bytes());
            push_aegis_hashed_fields(&mut buf, aegis);
        }
        // The graph-wide `default_aegis` fallback, hashed as its OWN
        // length-prefixed sub-section -- distinct from the per-node
        // `;aegis:` section above, so a graph that sets a default policy
        // never collides with one that sets the identical policy on every
        // node individually via `set_aegis`.
        buf.extend_from_slice(b";default_aegis:");
        match &self.default_aegis {
            Some(default_aegis) => {
                buf.push(1); // "has default_aegis" tag
                push_aegis_hashed_fields(&mut buf, default_aegis);
            }
            None => buf.push(0), // "no default_aegis" tag
        }

        GraphFingerprint::from_canonical_bytes(&buf)
    }
}

/// Write ONLY `aegis`'s routing- and merge-affecting fields -- `on_error`
/// and `cache` -- to `buf`, length-prefixed through [`push_field`] exactly
/// like every other [`WarGraph::fingerprint`] section (Phase 25, D-11).
/// `retry` and `timeout` are deliberately never read here: they are tuning,
/// like every [`EngineLimits`] field (Phase 23 D-18), and must never
/// contribute a byte. Used by both the per-node `;aegis:` section and the
/// `;default_aegis:` sub-section so the two encode their `Aegis` payload
/// identically.
fn push_aegis_hashed_fields(buf: &mut Vec<u8>, aegis: &Aegis) {
    match &aegis.on_error {
        Some(on_error) => {
            buf.push(1); // "has on_error" tag
            let json = serde_json::to_string(on_error).unwrap_or_default();
            push_field(buf, json.as_bytes());
        }
        None => buf.push(0), // "no on_error" tag
    }
    match &aegis.cache {
        Some(cache) => {
            buf.push(1); // "has cache" tag
            let json = serde_json::to_string(cache).unwrap_or_default();
            push_field(buf, json.as_bytes());
        }
        None => buf.push(0), // "no cache" tag
    }
}

/// Write `bytes` to `buf` preceded by its length as a fixed-width 8-byte
/// little-endian integer (Phase 22.1 CR-01, D-17). Used exclusively by
/// [`WarGraph::fingerprint`] -- and, since plan 25-13, by
/// `engine::cache_key`'s node-cache key composition, which follows the same
/// discipline -- to build a canonical byte stream in which no
/// field's bytes can be reinterpreted as a different split across a
/// node/edge boundary -- the defect a delimiter-only encoding (`v1`) was
/// vulnerable to whenever a `NodeId`/`FieldName` legally contained one of
/// the delimiter bytes.
pub(crate) fn push_field(buf: &mut Vec<u8>, bytes: &[u8]) {
    buf.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    buf.extend_from_slice(bytes);
}

/// The stable, hashed-into-the-fingerprint DISCRIMINANT tag for an
/// [`OnExpire`] value (D-09, `v4`), used exclusively by
/// [`WarGraph::fingerprint`]'s `;gates:` section: never the value's own
/// serde representation, which would embed a `ResumeWithDefault` payload
/// value ENG-FR-14 deliberately excludes (only the KIND of expiry policy
/// changes routing; the substituted value does not).
/// `#[non_exhaustive]`-safe: a future `OnExpire` variant reaching here gets
/// a distinct fixed tag rather than silently colliding with an existing
/// one.
fn on_expire_kind_tag(on_expire: &OnExpire) -> &'static str {
    match on_expire {
        OnExpire::FailRun => "FailRun",
        OnExpire::ResumeWithDefault(_) => "ResumeWithDefault",
        _ => "Unknown",
    }
}

/// Whether `spec`'s declared type is compatible with a Gate of `kind`
/// (HITL-01, D-05): `ParleyKind::Approval` accepts a `Bool` or `String`
/// field; `Choice`/`FreeText` accept only a `String` field.
///
/// `FieldSpec` carries no separate type declaration -- a field's "type" is
/// inferred here from its schema `default` value, the only per-field type
/// signal `BattlefieldSchema` carries. A field declared with **no**
/// default cannot be type-checked and is therefore rejected: an
/// `output_field` intended for a Gate must declare a default of the
/// intended type (a Bool or empty-string default for a fresh field is a
/// normal, cheap way to satisfy this).
fn gate_output_field_is_type_compatible(kind: &ParleyKind, spec: &FieldSpec) -> Result<(), String> {
    let Some(default) = spec.default.as_ref() else {
        return Err(
            "the field declares no schema default, so its type cannot be inferred -- declare a \
             default value of the Gate's intended output type"
                .to_string(),
        );
    };
    match kind {
        ParleyKind::Approval => match default {
            serde_json::Value::Bool(_) | serde_json::Value::String(_) => Ok(()),
            other => Err(format!(
                "Approval requires a Bool or String output_field (inferred from its schema \
                 default); found default {other}"
            )),
        },
        ParleyKind::Choice | ParleyKind::FreeText => match default {
            serde_json::Value::String(_) => Ok(()),
            other => Err(format!(
                "{kind:?} requires a String output_field (inferred from its schema default); \
                 found default {other}"
            )),
        },
        // `ParleyKind::StateEdit` never reaches here (`validate_gates`
        // requires `output_field: None` for it, checked before this call
        // is ever made) -- `ParleyKind` is `#[non_exhaustive]`, so a match
        // in this crate still needs a catch-all for a future kind. Fails
        // CLOSED (mirrors `EngineError::UnregisteredEdgeCondition`'s
        // fail-closed stance): a Gate output_field type check for a kind
        // this function does not yet know how to check is rejected, not
        // silently passed.
        other => Err(format!(
            "no output_field type-compatibility rule is registered for ParleyKind {other:?} -- \
             add one alongside the kind"
        )),
    }
}

/// Normalise an Approval [`ParleyResponse::value`](paladin_core::platform::container::parley::ParleyResponse)
/// (or a Gate's `on_expire: OnExpire::ResumeWithDefault` value, checked at
/// graph-validate time) to a canonical `bool` (HITL-FR-05, D-06): a JSON
/// `Bool` passes through; a JSON `String` matches case-insensitively
/// against `true`/`false`/`yes`/`no`/`approve`/`deny`. Every other shape,
/// and every other string, is `None`.
pub(crate) fn normalize_approval_value(value: &serde_json::Value) -> Option<bool> {
    match value {
        serde_json::Value::Bool(b) => Some(*b),
        serde_json::Value::String(s) => match s.to_ascii_lowercase().as_str() {
            "true" | "yes" | "approve" => Some(true),
            "false" | "no" | "deny" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// Validate a submitted or defaulted value against its own [`ParleyKind`]
/// (D-12, T-24-06): the SAME validator [`WarGraph::validate`] applies to a
/// Gate's `on_expire: OnExpire::ResumeWithDefault` value at graph-validate
/// time, and the one a later plan's `WarEngine::resume_with` applies to a
/// real submitted [`ParleyResponse::value`](paladin_core::platform::container::parley::ParleyResponse) --
/// never a second, weaker check for either caller.
///
/// - `Approval`: accepted per [`normalize_approval_value`].
/// - `Choice`: must be a JSON string; if `choices` is `Some`, the string
///   must be a member of it.
/// - `FreeText`: must be a JSON string (any content).
/// - `StateEdit`: must deserialize as a
///   [`StateDelta`](paladin_core::platform::container::battlefield::StateDelta)
///   (its own schema-field compatibility is a later plan's concern, once a
///   graph schema is in scope for the check).
pub(crate) fn validate_parley_value_for_kind(
    kind: &ParleyKind,
    choices: Option<&[String]>,
    value: &serde_json::Value,
) -> Result<(), String> {
    match kind {
        ParleyKind::Approval => normalize_approval_value(value).map(|_| ()).ok_or_else(|| {
            format!(
                "Approval value must be a bool or one of true/false/yes/no/approve/deny \
                 (case-insensitive); found {value}"
            )
        }),
        ParleyKind::Choice => {
            let Some(s) = value.as_str() else {
                return Err(format!("Choice value must be a string; found {value}"));
            };
            if let Some(choices) = choices
                && !choices.iter().any(|c| c == s)
            {
                return Err(format!(
                    "Choice value '{s}' is not one of the declared choices: {choices:?}"
                ));
            }
            Ok(())
        }
        ParleyKind::FreeText => {
            if value.is_string() {
                Ok(())
            } else {
                Err(format!("FreeText value must be a string; found {value}"))
            }
        }
        ParleyKind::StateEdit => serde_json::from_value::<
            paladin_core::platform::container::battlefield::StateDelta,
        >(value.clone())
        .map(|_| ())
        .map_err(|e| format!("StateEdit value must deserialize as a StateDelta: {e}")),
        // `ParleyKind` is `#[non_exhaustive]`: a future kind reaching here
        // fails CLOSED rather than being accepted sight-unseen (T-24-06 --
        // an unchecked `ResumeWithDefault` value is an elevation-of-
        // privilege risk) -- a later plan adding the kind also adds its
        // own arm here.
        other => Err(format!(
            "no value validator is registered for ParleyKind {other:?} -- add one alongside \
             the kind"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::directive_parser::OnParseError;
    use paladin_core::platform::container::aegis::{
        CacheKeySpec, CachePolicy, RetryPolicy, TimeoutPolicy,
    };
    use paladin_core::platform::container::battlefield::{Battlefield, FieldSpec};
    use std::sync::Arc as StdArc;

    use crate::engine::RunOutcome;

    fn one_field_schema() -> BattlefieldSchema {
        BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("result").unwrap(),
            DispatchRule::LastWrite,
            None,
            false,
        )])
    }

    struct NoopNode;

    #[async_trait::async_trait]
    impl StateNode for NoopNode {
        async fn run(
            &self,
            _state: &paladin_core::platform::container::battlefield::Battlefield,
            _ctx: &crate::engine::node::NodeContext,
        ) -> Result<
            paladin_core::platform::container::directive::Directive,
            crate::engine::node::StateNodeError,
        > {
            Ok(paladin_core::platform::container::battlefield::StateDelta::new().into())
        }
    }

    #[test]
    fn validate_accepts_two_node_cycle() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("b"),
            condition: None,
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("b"),
            to: NodeId::new("a"),
            condition: None,
        });
        graph.add_entry(NodeId::new("a"));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
    }

    #[test]
    fn validate_accepts_self_loop() {
        // `a` is declared entry here for a reason unrelated to strandedness
        // (this is a `validate`-only test; nothing runs). `a` is this
        // graph's only node, so its self-loop is its ONLY possible incoming
        // edge; a single-node self-loop graph needs an entry to ever start
        // at all -- that is why `a` is entry, not because the readiness
        // rule (`Frontier::is_ready`, `engine::superstep`) requires it.
        // `a` was never at risk of BUG-02's rejection either, since entry
        // nodes are always eligible. This shape has no feed from outside
        // itself at all, so BUG-03's starvation-release fix
        // (`Frontier::starved_release`, `engine::superstep`) does not apply
        // here either -- a non-entry `a` genuinely could never take a first
        // turn in this exact shape, unlike the fed-from-outside shapes
        // BUG-03 fixed. This is the readiness-dodge classification audited
        // in Phase 22 Plan 16 (`22-deferred-items.md`).
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("a"),
            condition: None,
        });
        graph.add_entry(NodeId::new("a"));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
    }

    #[test]
    fn validate_rejects_zero_max_supersteps() {
        let graph = WarGraph::new(
            one_field_schema(),
            EngineLimits {
                max_supersteps: 0,
                ..EngineLimits::default()
            },
        );
        assert!(matches!(
            graph.validate(&CustomDispatchResolver::new(), &EngineRegistries::default()),
            Err(EngineError::InvalidLimits { .. })
        ));
    }

    #[test]
    fn validate_rejects_zero_max_node_visits() {
        let graph = WarGraph::new(
            one_field_schema(),
            EngineLimits {
                max_node_visits: 0,
                ..EngineLimits::default()
            },
        );
        assert!(matches!(
            graph.validate(&CustomDispatchResolver::new(), &EngineRegistries::default()),
            Err(EngineError::InvalidLimits { .. })
        ));
    }

    #[test]
    fn validate_accepts_max_supersteps_of_one() {
        let graph = WarGraph::new(
            one_field_schema(),
            EngineLimits {
                max_supersteps: 1,
                ..EngineLimits::default()
            },
        );
        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
    }

    #[test]
    fn validate_rejects_edge_with_unknown_from() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("ghost"),
            to: NodeId::new("b"),
            condition: None,
        });
        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(err, EngineError::UnknownNode(id) if id == NodeId::new("ghost")));
    }

    #[test]
    fn validate_rejects_edge_with_unknown_to() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("ghost"),
            condition: None,
        });
        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(err, EngineError::UnknownNode(id) if id == NodeId::new("ghost")));
    }

    #[test]
    fn validate_rejects_unknown_entry() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("ghost"));
        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(err, EngineError::UnknownNode(id) if id == NodeId::new("ghost")));
    }

    #[test]
    fn validate_rejects_unregistered_custom_dispatch() {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("special").unwrap(),
            DispatchRule::Custom("merge_scores".to_string()),
            None,
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::Battlefield(BattlefieldError::CustomDispatchNotRegistered { name }) => {
                assert_eq!(name, "merge_scores");
            }
            other => panic!("expected CustomDispatchNotRegistered, got {other:?}"),
        }
    }

    #[test]
    fn validate_accepts_registered_custom_dispatch() {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("special").unwrap(),
            DispatchRule::Custom("merge_scores".to_string()),
            None,
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));

        let mut registry = CustomDispatchResolver::new();
        registry.insert(
            "merge_scores".to_string(),
            StdArc::new(|_c: &serde_json::Value, d: &serde_json::Value| Ok(d.clone())),
        );

        assert!(
            graph
                .validate(&registry, &EngineRegistries::default())
                .is_ok()
        );
    }

    fn field_with_default(name: &str, default: serde_json::Value) -> FieldSpec {
        FieldSpec::new(
            FieldName::new(name).unwrap(),
            DispatchRule::LastWrite,
            Some(default),
            false,
        )
    }

    #[test]
    fn gate_requires_output_field_for_approval_choice_freetext() {
        for kind in [
            ParleyKind::Approval,
            ParleyKind::Choice,
            ParleyKind::FreeText,
        ] {
            let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
            graph.add_node(
                NodeId::new("gate"),
                NodeSpec::gate(
                    GateRequestTemplate::new(kind.clone(), InputMapping::new("go?")),
                    None,
                ),
            );
            graph.add_entry(NodeId::new("gate"));

            let err = graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .unwrap_err();
            assert!(
                matches!(
                    &err,
                    EngineError::GateOutputFieldRequired { node, kind: k }
                        if *node == NodeId::new("gate") && *k == kind
                ),
                "expected GateOutputFieldRequired for kind {kind:?}, got {err:?}"
            );
        }
    }

    #[test]
    fn gate_rejects_output_field_for_state_edit() {
        let schema = BattlefieldSchema::new(vec![field_with_default(
            "approved",
            serde_json::json!(false),
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::StateEdit, InputMapping::new("edit?")),
                Some(FieldName::new("approved").unwrap()),
            ),
        );
        graph.add_entry(NodeId::new("gate"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(
            err,
            EngineError::GateOutputFieldMustBeAbsent { node, field }
                if node == NodeId::new("gate") && field == FieldName::new("approved").unwrap()
        ));
    }

    #[test]
    fn gate_output_field_must_exist_in_schema() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("go?")),
                Some(FieldName::new("missing").unwrap()),
            ),
        );
        graph.add_entry(NodeId::new("gate"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(
            err,
            EngineError::GateOutputFieldUnknown { node, field }
                if node == NodeId::new("gate") && field == FieldName::new("missing").unwrap()
        ));
    }

    #[test]
    fn gate_output_field_type_must_be_compatible() {
        let schema = BattlefieldSchema::new(vec![
            field_with_default("b", serde_json::json!(false)),
            field_with_default("s", serde_json::json!("")),
            field_with_default("n", serde_json::json!(0)),
        ]);

        let cases: &[(ParleyKind, &str, bool)] = &[
            (ParleyKind::Approval, "b", true),
            (ParleyKind::Approval, "s", true),
            (ParleyKind::Approval, "n", false),
            (ParleyKind::Choice, "s", true),
            (ParleyKind::Choice, "n", false),
            (ParleyKind::Choice, "b", false),
            (ParleyKind::FreeText, "s", true),
            (ParleyKind::FreeText, "b", false),
        ];

        for (kind, field, expect_ok) in cases {
            let mut graph = WarGraph::new(schema.clone(), EngineLimits::default());
            graph.add_node(
                NodeId::new("gate"),
                NodeSpec::gate(
                    GateRequestTemplate::new(kind.clone(), InputMapping::new("go?")),
                    Some(FieldName::new(*field).unwrap()),
                ),
            );
            graph.add_entry(NodeId::new("gate"));

            let result =
                graph.validate(&CustomDispatchResolver::new(), &EngineRegistries::default());
            if *expect_ok {
                assert!(
                    result.is_ok(),
                    "expected {kind:?} + field '{field}' to validate, got {result:?}"
                );
            } else {
                assert!(
                    matches!(
                        result,
                        Err(EngineError::GateOutputFieldTypeIncompatible { .. })
                    ),
                    "expected {kind:?} + field '{field}' to be rejected as type-incompatible, \
                     got {result:?}"
                );
            }
        }
    }

    #[test]
    fn gate_resume_with_default_value_is_validated_at_graph_validate_time() {
        let schema = BattlefieldSchema::new(vec![field_with_default(
            "approved",
            serde_json::json!(false),
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        let bad_request = GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("go?"))
            .with_on_expire(OnExpire::ResumeWithDefault(serde_json::json!(42)));
        graph.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(bad_request, Some(FieldName::new("approved").unwrap())),
        );
        graph.add_entry(NodeId::new("gate"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(
            err,
            EngineError::GateResumeWithDefaultInvalid {
                node,
                kind: ParleyKind::Approval,
                ..
            } if node == NodeId::new("gate")
        ));
    }

    #[test]
    fn gate_with_valid_wiring_passes_validation() {
        // The E2E-2 shape: one Approval Gate node plus two conditional
        // edges is a complete approval gate.
        let schema = BattlefieldSchema::new(vec![field_with_default(
            "approved",
            serde_json::json!(false),
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(
            NodeId::new("approve"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("Proceed?")),
                Some(FieldName::new("approved").unwrap()),
            ),
        );
        graph.add_node(
            NodeId::new("act"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("cancel"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_edge(EdgeSpec {
            from: NodeId::new("approve"),
            to: NodeId::new("act"),
            condition: Some(EdgeCondition::Contains("true".to_string())),
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("approve"),
            to: NodeId::new("cancel"),
            condition: Some(EdgeCondition::Contains("false".to_string())),
        });
        graph.add_entry(NodeId::new("approve"));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
    }

    #[test]
    fn fingerprint_is_deterministic_across_calls() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("solo"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_entry(NodeId::new("solo"));

        let a = graph.fingerprint();
        let b = graph.fingerprint();
        assert_eq!(a, b);
        // Recomputed for Phase 22.1 CR-01 (D-15, D-17): this fixture
        // declares "solo" as entry, and the entry set is now part of the
        // hashed bytes; the length-prefixed `v2` re-encoding (CR-01 fix)
        // also changes the literal independently of any property change.
        // Re-pinned again for Phase 23 D-18's `v3` bump (Plan 23-10): the
        // version tag alone moves the literal even though this fixture has
        // no worker templates, Battalion nodes, or Paladin nodes.
        // Re-pinned again for Phase 24 D-09's `v4` bump (Plan 24-02): same
        // reason -- the version tag alone moves the literal even though
        // this fixture has no Gate nodes either.
        // Re-pinned again for Phase 25 D-11's `v5` bump (plan 25-03): same
        // reason -- the version tag alone moves the literal even though
        // this fixture has no Aegis sidecar entries either.
        // Re-pinned again for Phase 26 D-29's `v6` bump (plan 26-18): same
        // reason -- the version tag alone moves the literal even though
        // this fixture has no `output_schema` set on its Paladin node
        // either.
        // `fingerprint_golden_hex_v6` (originally `fingerprint_golden_hex_pins_canonical_bytes`, Task 2 of Plan 22-01) is the
        // dedicated golden test guarding future canonicalization changes;
        // this assertion only re-confirms same-input determinism.
        assert_eq!(
            a.as_str(),
            "v6:6f9111b00aeae4b81cb01436888ab92ad2b0c89aec4ece8c6dbcfdc7bc2e7cc1"
        );
    }

    #[test]
    fn fingerprint_is_unchanged_by_insertion_order() {
        let mut graph_a = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph_a.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph_a.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph_a.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("b"),
            condition: None,
        });
        graph_a.add_entry(NodeId::new("a"));

        let mut graph_b = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph_b.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph_b.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph_b.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("b"),
            condition: None,
        });
        graph_b.add_entry(NodeId::new("a"));

        assert_eq!(graph_a.fingerprint(), graph_b.fingerprint());
    }

    // --- CR-01 / D-15 / D-17: golden hex plus per-property difference
    // tests pinning WarGraph::fingerprint()'s extended canonical bytes.
    // `golden_fingerprint_fixture` builds one graph exercising every
    // hashed property (a Paladin node with an output_field, two edges
    // with different conditions, two schema fields with different
    // DispatchRules, a declared entry set, one defer-marked node and one
    // dynamic_target-marked node) so a single spec, varied one field at a
    // time, can build both the golden fixture and each difference test's
    // one-property variant.

    fn make_fixture_paladin(name: &str, prompt: &str, model: &str) -> Paladin {
        let data = paladin_core::platform::container::paladin::PaladinData {
            name: name.to_string(),
            system_prompt: prompt.to_string(),
            model: model.to_string(),
            ..Default::default()
        };
        paladin_core::base::entity::Entity::new(data, Some(name.to_string()))
    }

    /// The one-property-at-a-time knobs `golden_fingerprint_fixture`
    /// builds a graph from. `Default` matches the golden fixture exactly;
    /// each difference test clones the default and overrides exactly one
    /// field.
    struct FingerprintFixtureSpec {
        entry: Vec<&'static str>,
        defer_aggregator: bool,
        dynamic_target_jump: bool,
        worker_to_aggregator_condition: EdgeCondition,
        notes_dispatch: DispatchRule,
        worker_output_field: &'static str,
        worker_prompt: &'static str,
        worker_model: &'static str,
        worker_input_template: &'static str,
        limits: EngineLimits,
    }

    impl Default for FingerprintFixtureSpec {
        fn default() -> Self {
            Self {
                entry: vec!["entry"],
                defer_aggregator: true,
                dynamic_target_jump: true,
                worker_to_aggregator_condition: EdgeCondition::Contains("done".to_string()),
                notes_dispatch: DispatchRule::Append,
                worker_output_field: "notes",
                worker_prompt: "process {status}",
                worker_model: "gpt-4o-mini",
                worker_input_template: "process {status}",
                limits: EngineLimits::default(),
            }
        }
    }

    fn golden_fingerprint_fixture(spec: &FingerprintFixtureSpec) -> WarGraph {
        let schema = BattlefieldSchema::new(vec![
            FieldSpec::new(
                FieldName::new("status").unwrap(),
                DispatchRule::LastWrite,
                None,
                false,
            ),
            FieldSpec::new(
                FieldName::new("notes").unwrap(),
                spec.notes_dispatch.clone(),
                None,
                false,
            ),
        ]);
        let mut graph = WarGraph::new(schema, spec.limits.clone());

        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("worker"),
            NodeSpec::paladin(
                make_fixture_paladin("worker", spec.worker_prompt, spec.worker_model),
                InputMapping::new(spec.worker_input_template),
                FieldName::new(spec.worker_output_field).unwrap(),
            ),
        );
        if spec.defer_aggregator {
            graph.add_deferred_node(
                NodeId::new("aggregator"),
                NodeSpec::Function(StdArc::new(NoopNode)),
            );
        } else {
            graph.add_node(
                NodeId::new("aggregator"),
                NodeSpec::Function(StdArc::new(NoopNode)),
            );
        }
        graph.add_node(
            NodeId::new("jump_target"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        if spec.dynamic_target_jump {
            graph.mark_dynamic_target(NodeId::new("jump_target"));
        }

        graph.add_edge(EdgeSpec {
            from: NodeId::new("entry"),
            to: NodeId::new("worker"),
            condition: Some(EdgeCondition::Always),
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("worker"),
            to: NodeId::new("aggregator"),
            condition: Some(spec.worker_to_aggregator_condition.clone()),
        });

        for id in &spec.entry {
            graph.add_entry(NodeId::new(*id));
        }

        graph
    }

    /// Pins the exact canonical-bytes output of the golden fixture. Phase
    /// 22's D-04 rated the canonical byte layout one-way after release
    /// (changing it invalidates every stored Waypoint's fingerprint); this
    /// test is what makes that hazard observable in CI rather than in a
    /// released user's silently-broken `resume` (D-17). The pinned literal
    /// may only be updated together with a deliberate format-version bump.
    ///
    /// Re-pinned for Phase 22.1 CR-01/D-17's length-prefixed `v2` encoding
    /// (see `fingerprint_distinguishes_length_prefix_collision_*` below for
    /// the collision the prior `v1` delimiter-based encoding was vulnerable
    /// to).
    ///
    /// Re-pinned again for Phase 23 D-18's `v3` bump (Plan 23-10): the
    /// reference graph's construction (`golden_fingerprint_fixture`,
    /// `FingerprintFixtureSpec::default()`) is UNCHANGED -- no worker
    /// templates or Battalion nodes are added to it -- only the version tag
    /// and the (empty) new section markers move the literal, plus the
    /// fixture's existing "worker" Paladin node now contributes a
    /// `directive_parsers:` record for its default `DirectiveParser::PlainOutput`.
    ///
    /// Re-pinned again for Phase 24 D-09's `v4` bump (Plan 24-02): same
    /// reason again -- the reference graph has no Gate nodes, so only the
    /// version tag and the (empty) new `;gates:` section marker move the
    /// literal. Renamed from `fingerprint_golden_hex_pins_canonical_bytes`
    /// to the version-tagged name that plan's own Task 4 established --
    /// same test, same one-way-after-release hazard it has guarded since
    /// Phase 22.
    ///
    /// Re-pinned again for Phase 25 D-11's `v5` bump (plan 25-03): same
    /// reason again -- the reference graph has no `Aegis` sidecar entries,
    /// so only the version tag and the (empty) new `;aegis:`/
    /// `;default_aegis:` section markers move the literal. Renamed to
    /// `fingerprint_golden_hex_v5`.
    ///
    /// Re-pinned again for Phase 26 D-29's `v6` bump (plan 26-18): same
    /// reason again -- the reference graph's "worker" Paladin node has no
    /// `output_schema` set, so only the version tag and the (empty) new
    /// `;output_schemas:` section marker move the literal. Renamed to
    /// `fingerprint_golden_hex_v6`.
    #[test]
    fn fingerprint_golden_hex_v6() {
        let graph = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        assert_eq!(
            graph.fingerprint().as_str(),
            "v6:f1140cceded9a81929934207d608a54c494c8e9eafe6e85ce05bfcabc81dbd51",
            "canonicalization changed -- this invalidates every stored Waypoint's \
             fingerprint; only update this literal together with a deliberate \
             format-version bump"
        );
    }

    // --- CR-01 (Phase 22.1) regression tests: the two collisions the prior
    // delimiter-based `v1` encoding was vulnerable to must now fingerprint
    // differently under the length-prefixed `v2` encoding.

    #[test]
    fn fingerprint_distinguishes_length_prefix_collision_two_nodes_vs_one() {
        // Two independent Function nodes "a" and "b" vs. a single Function
        // node named "a|nf|b". Under the old delimiter encoding both
        // produced the same bytes ("a|nf|b|nf|"); under the length-prefixed
        // encoding the byte length of each field is unambiguous.
        let schema = one_field_schema();

        let mut two_nodes = WarGraph::new(schema.clone(), EngineLimits::default());
        two_nodes.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        two_nodes.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        two_nodes.add_entry(NodeId::new("a"));

        let mut one_node = WarGraph::new(schema, EngineLimits::default());
        one_node.add_node(
            NodeId::new("a|nf|b"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        one_node.add_entry(NodeId::new("a|nf|b"));

        assert_ne!(two_nodes.fingerprint(), one_node.fingerprint());
    }

    #[test]
    fn fingerprint_distinguishes_length_prefix_collision_edge_split() {
        // Edge "a" -> "b-c" vs. edge "a-b" -> "c". Under the old delimiter
        // encoding both produced the same bytes ("a-b-c:null|"); under the
        // length-prefixed encoding the split point is unambiguous.
        let schema = one_field_schema();

        let mut split_at_a = WarGraph::new(schema.clone(), EngineLimits::default());
        split_at_a.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        split_at_a.add_node(
            NodeId::new("b-c"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        split_at_a.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("b-c"),
            condition: None,
        });
        split_at_a.add_entry(NodeId::new("a"));

        let mut split_at_b = WarGraph::new(schema, EngineLimits::default());
        split_at_b.add_node(
            NodeId::new("a-b"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        split_at_b.add_node(NodeId::new("c"), NodeSpec::Function(StdArc::new(NoopNode)));
        split_at_b.add_edge(EdgeSpec {
            from: NodeId::new("a-b"),
            to: NodeId::new("c"),
            condition: None,
        });
        split_at_b.add_entry(NodeId::new("a-b"));

        assert_ne!(split_at_a.fingerprint(), split_at_b.fingerprint());
    }

    #[test]
    fn fingerprint_changes_when_entry_set_changes() {
        let base = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        let variant = golden_fingerprint_fixture(&FingerprintFixtureSpec {
            entry: vec!["entry", "jump_target"],
            ..FingerprintFixtureSpec::default()
        });
        assert_ne!(base.fingerprint(), variant.fingerprint());
    }

    #[test]
    fn fingerprint_changes_when_a_node_is_deferred() {
        let base = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        let variant = golden_fingerprint_fixture(&FingerprintFixtureSpec {
            defer_aggregator: false,
            ..FingerprintFixtureSpec::default()
        });
        assert_ne!(base.fingerprint(), variant.fingerprint());
    }

    #[test]
    fn fingerprint_changes_when_a_node_is_marked_dynamic_target() {
        let base = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        let variant = golden_fingerprint_fixture(&FingerprintFixtureSpec {
            dynamic_target_jump: false,
            ..FingerprintFixtureSpec::default()
        });
        assert_ne!(base.fingerprint(), variant.fingerprint());
    }

    #[test]
    fn fingerprint_changes_when_an_edge_condition_changes() {
        let base = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        let variant = golden_fingerprint_fixture(&FingerprintFixtureSpec {
            worker_to_aggregator_condition: EdgeCondition::Contains("finished".to_string()),
            ..FingerprintFixtureSpec::default()
        });
        assert_ne!(base.fingerprint(), variant.fingerprint());
    }

    #[test]
    fn fingerprint_changes_when_a_field_dispatch_rule_changes() {
        let base = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        let variant = golden_fingerprint_fixture(&FingerprintFixtureSpec {
            notes_dispatch: DispatchRule::LastWrite,
            ..FingerprintFixtureSpec::default()
        });
        assert_ne!(base.fingerprint(), variant.fingerprint());
    }

    #[test]
    fn fingerprint_changes_when_a_paladin_output_field_changes() {
        let base = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        let variant = golden_fingerprint_fixture(&FingerprintFixtureSpec {
            worker_output_field: "other_notes",
            ..FingerprintFixtureSpec::default()
        });
        assert_ne!(base.fingerprint(), variant.fingerprint());
    }

    /// ENG-FR-14 exclusions: a Paladin prompt, a model name, an
    /// `InputMapping` template and `EngineLimits` (including CF-03's
    /// `max_muster_tasks`, RESEARCH Pitfall 5) must NOT move the
    /// fingerprint -- raising a limit or tuning a prompt to let a resumed
    /// run continue is a legitimate operator action. Extended in place
    /// (not a new sibling test) per Plan 23-05's Task 2.
    #[test]
    fn fingerprint_is_unchanged_by_prompt_model_input_mapping_and_limits() {
        let base = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        let variant = golden_fingerprint_fixture(&FingerprintFixtureSpec {
            worker_prompt: "a completely different prompt asking for something else entirely",
            worker_model: "claude-opus-4",
            worker_input_template: "a totally different template referencing {notes}",
            limits: EngineLimits {
                max_supersteps: 999,
                max_node_visits: 999,
                run_timeout: None,
                max_muster_tasks: 999,
            },
            ..FingerprintFixtureSpec::default()
        });
        assert_eq!(base.fingerprint(), variant.fingerprint());
    }

    // --- D-18 (Plan 23-10): `v3` hashes three new scheduling-relevant
    // sections -- the worker-template set, each Battalion node's child
    // fingerprint/StateMap/restart_on_resume, and each Paladin node's
    // DirectiveParser kind/on_parse_error -- each written through the
    // existing `push_field` helper, never a delimiter join (22.1 CR-01).

    /// A minimal one-node, one-entry child graph for `NodeSpec::Battalion`
    /// fixtures below, parameterized only by its Function node's id so two
    /// children can be made to differ structurally.
    fn simple_child_graph(node_name: &str) -> Arc<WarGraph> {
        let mut child = WarGraph::new(one_field_schema(), EngineLimits::default());
        child.add_node(
            NodeId::new(node_name),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        child.add_entry(NodeId::new(node_name));
        StdArc::new(child)
    }

    /// Historical (plan 25-03): the version tag `v5` used to be checked
    /// here; superseded by `fingerprint_version_is_v6_and_the_golden_is_repinned`
    /// below (Task 2, Test 8, plan 26-18, D-29).
    ///
    /// Test 8 (plan 26-18): the version tag is `v6`, every fingerprint
    /// string starts with `v6:`, and the golden fixture
    /// (`fingerprint_golden_hex_v6`) matches -- i.e. this test and the
    /// golden test agree on both halves of "the bump landed and the
    /// re-pinning happened in the same change" (D-29).
    #[test]
    fn fingerprint_version_is_v6_and_the_golden_is_repinned() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("solo"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_entry(NodeId::new("solo"));

        assert!(graph.fingerprint().as_str().starts_with("v6:"));
        assert_eq!(
            paladin_core::platform::container::waypoint::GRAPH_FINGERPRINT_VERSION,
            "v6"
        );

        let golden = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        assert!(golden.fingerprint().as_str().starts_with("v6:"));
    }

    /// Test 9 (plan 26-18, D-29): the Phase 23 D-18 `EngineLimits` exclusion
    /// still holds under `v6` -- changing `EngineLimits` (including
    /// `max_muster_tasks`, RESEARCH.md Pitfall 5) must not move the
    /// fingerprint any more than it did before this plan's `output_schema`
    /// section was added.
    #[test]
    fn engine_limits_are_still_excluded_from_the_hash() {
        let base = golden_fingerprint_fixture(&FingerprintFixtureSpec::default());
        let variant = golden_fingerprint_fixture(&FingerprintFixtureSpec {
            limits: EngineLimits {
                max_supersteps: 999,
                max_node_visits: 999,
                run_timeout: None,
                max_muster_tasks: 999,
            },
            ..FingerprintFixtureSpec::default()
        });
        assert_eq!(base.fingerprint(), variant.fingerprint());
    }

    /// Test 7 (plan 26-18, D-29): two graphs identical except for one
    /// node's `output_schema` produce different fingerprints; two graphs
    /// with the SAME schema produce the same fingerprint.
    #[test]
    fn fingerprint_changes_when_output_schema_changes() {
        use paladin_core::platform::container::structured::SchemaRef;

        fn graph_with_schema(schema: Option<SchemaRef>) -> WarGraph {
            let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
            let mut spec = NodeSpec::paladin(
                make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("result").unwrap(),
            );
            if let Some(schema) = schema {
                spec = spec.with_output_schema(schema);
            }
            graph.add_node(NodeId::new("worker"), spec);
            graph.add_entry(NodeId::new("worker"));
            graph
        }

        let none = graph_with_schema(None);
        let inline_a = graph_with_schema(Some(SchemaRef::Inline(
            serde_json::json!({"type": "object", "properties": {"a": {"type": "string"}}}),
        )));
        let inline_a_again = graph_with_schema(Some(SchemaRef::Inline(
            serde_json::json!({"type": "object", "properties": {"a": {"type": "string"}}}),
        )));
        let inline_b = graph_with_schema(Some(SchemaRef::Inline(
            serde_json::json!({"type": "object", "properties": {"b": {"type": "string"}}}),
        )));
        let registered = graph_with_schema(Some(SchemaRef::Registered("weather".to_string())));

        assert_ne!(none.fingerprint(), inline_a.fingerprint());
        assert_ne!(inline_a.fingerprint(), inline_b.fingerprint());
        assert_ne!(inline_a.fingerprint(), registered.fingerprint());
        assert_eq!(
            inline_a.fingerprint(),
            inline_a_again.fingerprint(),
            "two graphs with the identical output_schema must fingerprint identically"
        );
    }

    // --- Plan 26-18, D-29: `output_schema` construction, the fail-closed
    // validation matrix, and `TypedSchema`'s full-deserialization
    // validation.

    /// Test 1: `NodeSpec::paladin(..)` still constructs without an output
    /// schema, and `with_output_schema` adds one -- no existing
    /// construction site breaks.
    #[test]
    fn node_spec_paladin_constructor_is_preserved() {
        let plain = NodeSpec::paladin(
            make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
            InputMapping::new("prompt"),
            FieldName::new("out").unwrap(),
        );
        assert!(matches!(
            plain,
            NodeSpec::Paladin {
                output_schema: None,
                ..
            }
        ));

        let with_schema = NodeSpec::paladin(
            make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
            InputMapping::new("prompt"),
            FieldName::new("out").unwrap(),
        )
        .with_output_schema(SchemaRef::Inline(serde_json::json!({"type": "object"})));
        assert!(matches!(
            with_schema,
            NodeSpec::Paladin {
                output_schema: Some(_),
                ..
            }
        ));
    }

    /// Test 2: a graph with an `output_schema` node on an engine with no
    /// structured executor fails validation with a typed `EngineError`
    /// naming the node -- BEFORE any node runs.
    ///
    /// Tested directly against `WarGraph::validate_structured_executor_backend`
    /// (the method a real `WarEngine::start`/`resume`/`fork` calls
    /// immediately after `WarGraph::validate`), mirroring how
    /// `validate_node_cache_backend`'s own analogous check is a `WarGraph`
    /// method rather than requiring a full `WarEngine` + `PaladinPort`
    /// double to exercise.
    #[test]
    fn output_schema_without_a_structured_executor_fails_validation() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("worker"),
            NodeSpec::paladin(
                make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("status").unwrap(),
            )
            .with_output_schema(SchemaRef::Inline(serde_json::json!({"type": "object"}))),
        );
        graph.add_entry(NodeId::new("worker"));

        let err = graph
            .validate_structured_executor_backend(false)
            .unwrap_err();
        match err {
            EngineError::StructuredExecutorMissing { nodes, reason } => {
                assert_eq!(nodes, vec![NodeId::new("worker")]);
                assert!(reason.contains("worker"));
            }
            other => panic!("expected StructuredExecutorMissing, got {other:?}"),
        }

        // With an executor configured, the same graph passes.
        assert!(graph.validate_structured_executor_backend(true).is_ok());
    }

    /// Test 3: two nodes referencing two unregistered `SchemaRef::Registered`
    /// names produce ONE error listing BOTH names.
    #[test]
    fn unregistered_schema_name_fails_validation_listing_every_offender() {
        let schema = BattlefieldSchema::new(vec![
            FieldSpec::new(
                FieldName::new("out_a").unwrap(),
                DispatchRule::LastWrite,
                None,
                false,
            ),
            FieldSpec::new(
                FieldName::new("out_b").unwrap(),
                DispatchRule::LastWrite,
                None,
                false,
            ),
        ]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(
            NodeId::new("node_a"),
            NodeSpec::paladin(
                make_fixture_paladin("node_a", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("out_a").unwrap(),
            )
            .with_output_schema(SchemaRef::Registered("missing_one".to_string())),
        );
        graph.add_node(
            NodeId::new("node_b"),
            NodeSpec::paladin(
                make_fixture_paladin("node_b", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("out_b").unwrap(),
            )
            .with_output_schema(SchemaRef::Registered("missing_two".to_string())),
        );
        graph.add_entry(NodeId::new("node_a"));
        graph.add_entry(NodeId::new("node_b"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::UnregisteredOutputSchema { reason, offenders } => {
                assert_eq!(offenders.len(), 2);
                assert!(reason.contains("missing_one"));
                assert!(reason.contains("missing_two"));
            }
            other => panic!("expected UnregisteredOutputSchema, got {other:?}"),
        }
    }

    /// Test 4: a node with both `output_schema` and a non-`PlainOutput`
    /// `directive_parser` fails with the dedicated
    /// `OutputSchemaWithStructuredDirective` variant.
    #[test]
    fn output_schema_with_a_structured_directive_parser_fails_validation() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("worker"),
            NodeSpec::paladin_with_directive_parser(
                make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("status").unwrap(),
                DirectiveParser::StructuredDirective {
                    on_parse_error: OnParseError::FailRun,
                },
            )
            .with_output_schema(SchemaRef::Inline(serde_json::json!({"type": "object"}))),
        );
        graph.add_entry(NodeId::new("worker"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(
            err,
            EngineError::OutputSchemaWithStructuredDirective { .. }
        ));
    }

    /// Test 5: a node whose `output_field` is declared with a
    /// `DispatchRule` that cannot hold a JSON value (`Sum`, strictly
    /// numeric) fails validation with a dedicated variant naming the field.
    #[test]
    fn output_field_must_accept_json() {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("total").unwrap(),
            DispatchRule::Sum,
            Some(serde_json::json!(0)),
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(
            NodeId::new("worker"),
            NodeSpec::paladin(
                make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("total").unwrap(),
            )
            .with_output_schema(SchemaRef::Inline(serde_json::json!({"type": "object"}))),
        );
        graph.add_entry(NodeId::new("worker"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::OutputSchemaFieldNotJson { reason, offenders } => {
                assert_eq!(offenders.len(), 1);
                assert!(reason.contains("total"));
            }
            other => panic!("expected OutputSchemaFieldNotJson, got {other:?}"),
        }
    }

    /// Test 6: `TypedSchema::<Weather>::new(..)` accepts a conforming value
    /// and rejects one that fails `serde_json::from_value::<Weather>` --
    /// full typed validation, not the partial shape check (D-29, D-30).
    #[test]
    fn typed_schema_validates_by_deserialization() {
        use crate::engine::{StructuredSchema, TypedSchema};

        #[derive(serde::Deserialize)]
        struct Weather {
            #[allow(dead_code)]
            city: String,
            #[allow(dead_code)]
            temp_c: f64,
        }

        let schema = TypedSchema::<Weather>::new(serde_json::json!({
            "type": "object",
            "required": ["city", "temp_c"],
            "properties": {
                "city": {"type": "string"},
                "temp_c": {"type": "number"}
            }
        }));

        assert!(
            schema
                .validate(&serde_json::json!({"city": "Oslo", "temp_c": 4.5}))
                .is_ok()
        );
        // Passes the object-safe port's shape_check (a string is a string)
        // but fails serde deserialization into `f64` -- this is exactly
        // the "full typed validation, not the partial shape check"
        // distinction Test 6 exists to pin.
        assert!(
            schema
                .validate(&serde_json::json!({"city": "Oslo", "temp_c": "not a number"}))
                .is_err()
        );
        assert!(
            schema
                .validate(&serde_json::json!({"city": "Oslo"}))
                .is_err()
        );

        assert_eq!(
            schema.to_json_schema(),
            serde_json::json!({
                "type": "object",
                "required": ["city", "temp_c"],
                "properties": {
                    "city": {"type": "string"},
                    "temp_c": {"type": "number"}
                }
            })
        );
    }

    #[test]
    fn fingerprint_differs_when_a_node_is_marked_a_worker_template() {
        let schema = one_field_schema();

        let mut plain = WarGraph::new(schema.clone(), EngineLimits::default());
        plain.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        plain.add_node(
            NodeId::new("worker"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        plain.add_entry(NodeId::new("entry"));

        let mut templated = WarGraph::new(schema, EngineLimits::default());
        templated.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        templated.add_worker_template(
            NodeId::new("worker"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        templated.add_entry(NodeId::new("entry"));

        assert_ne!(plain.fingerprint(), templated.fingerprint());
    }

    #[test]
    fn worker_template_section_is_order_independent() {
        let schema = one_field_schema();

        let mut order_ab = WarGraph::new(schema.clone(), EngineLimits::default());
        order_ab.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        order_ab.add_entry(NodeId::new("entry"));
        order_ab.add_worker_template(
            NodeId::new("worker_a"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        order_ab.add_worker_template(
            NodeId::new("worker_b"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );

        let mut order_ba = WarGraph::new(schema, EngineLimits::default());
        order_ba.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        order_ba.add_entry(NodeId::new("entry"));
        order_ba.add_worker_template(
            NodeId::new("worker_b"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        order_ba.add_worker_template(
            NodeId::new("worker_a"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );

        assert_eq!(order_ab.fingerprint(), order_ba.fingerprint());
    }

    #[test]
    fn fingerprint_differs_when_an_embedded_child_graph_differs() {
        let schema = one_field_schema();

        let mut parent_a = WarGraph::new(schema.clone(), EngineLimits::default());
        parent_a.add_node(
            NodeId::new("sub"),
            NodeSpec::battalion(simple_child_graph("child_a"), StateMap::new()),
        );
        parent_a.add_entry(NodeId::new("sub"));

        let mut parent_b = WarGraph::new(schema, EngineLimits::default());
        parent_b.add_node(
            NodeId::new("sub"),
            NodeSpec::battalion(simple_child_graph("child_b"), StateMap::new()),
        );
        parent_b.add_entry(NodeId::new("sub"));

        assert_ne!(parent_a.fingerprint(), parent_b.fingerprint());
    }

    #[test]
    fn fingerprint_differs_when_a_state_map_differs() {
        let schema = one_field_schema();
        let child = simple_child_graph("child");

        let mut with_empty_map = WarGraph::new(schema.clone(), EngineLimits::default());
        with_empty_map.add_node(
            NodeId::new("sub"),
            NodeSpec::battalion(StdArc::clone(&child), StateMap::new()),
        );
        with_empty_map.add_entry(NodeId::new("sub"));

        let mut with_mapped = WarGraph::new(schema, EngineLimits::default());
        with_mapped.add_node(
            NodeId::new("sub"),
            NodeSpec::battalion(
                StdArc::clone(&child),
                StateMap::new().with_input(
                    FieldName::new("result").unwrap(),
                    FieldName::new("result").unwrap(),
                ),
            ),
        );
        with_mapped.add_entry(NodeId::new("sub"));

        assert_ne!(with_empty_map.fingerprint(), with_mapped.fingerprint());
    }

    #[test]
    fn fingerprint_differs_when_restart_on_resume_differs() {
        let schema = one_field_schema();
        let child = simple_child_graph("child");

        let mut no_restart = WarGraph::new(schema.clone(), EngineLimits::default());
        no_restart.add_node(
            NodeId::new("sub"),
            NodeSpec::Battalion {
                graph: StdArc::clone(&child),
                state_map: StateMap::new(),
                restart_on_resume: false,
            },
        );
        no_restart.add_entry(NodeId::new("sub"));

        let mut restart = WarGraph::new(schema, EngineLimits::default());
        restart.add_node(
            NodeId::new("sub"),
            NodeSpec::Battalion {
                graph: child,
                state_map: StateMap::new(),
                restart_on_resume: true,
            },
        );
        restart.add_entry(NodeId::new("sub"));

        assert_ne!(no_restart.fingerprint(), restart.fingerprint());
    }

    #[test]
    fn fingerprint_differs_when_a_directive_parser_kind_differs() {
        let schema = one_field_schema();

        let mut plain = WarGraph::new(schema.clone(), EngineLimits::default());
        plain.add_node(
            NodeId::new("worker"),
            NodeSpec::paladin(
                make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("result").unwrap(),
            ),
        );
        plain.add_entry(NodeId::new("worker"));

        let mut structured = WarGraph::new(schema, EngineLimits::default());
        structured.add_node(
            NodeId::new("worker"),
            NodeSpec::paladin_with_directive_parser(
                make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("result").unwrap(),
                DirectiveParser::StructuredDirective {
                    on_parse_error: OnParseError::FailRun,
                },
            ),
        );
        structured.add_entry(NodeId::new("worker"));

        assert_ne!(plain.fingerprint(), structured.fingerprint());
    }

    #[test]
    fn fingerprint_differs_when_on_parse_error_differs() {
        let schema = one_field_schema();

        let mut fail_run = WarGraph::new(schema.clone(), EngineLimits::default());
        fail_run.add_node(
            NodeId::new("worker"),
            NodeSpec::paladin_with_directive_parser(
                make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("result").unwrap(),
                DirectiveParser::StructuredDirective {
                    on_parse_error: OnParseError::FailRun,
                },
            ),
        );
        fail_run.add_entry(NodeId::new("worker"));

        let mut fallback = WarGraph::new(schema, EngineLimits::default());
        fallback.add_node(
            NodeId::new("worker"),
            NodeSpec::paladin_with_directive_parser(
                make_fixture_paladin("worker", "prompt", "gpt-4o-mini"),
                InputMapping::new("prompt"),
                FieldName::new("result").unwrap(),
                DirectiveParser::StructuredDirective {
                    on_parse_error: OnParseError::FallbackPlain,
                },
            ),
        );
        fallback.add_entry(NodeId::new("worker"));

        assert_ne!(fail_run.fingerprint(), fallback.fingerprint());
    }

    // --- D-09 (Plan 24-02): `v4` hashes one new `;gates:` section for
    // NodeSpec::Gate -- kind, output_field, choices and the on_expire
    // DISCRIMINANT kind -- each written through the existing `push_field`
    // helper, never a delimiter join (22.1 CR-01); prompt_template,
    // payload_template and expires_in are excluded.

    fn approval_gate_graph(field: &str, default: serde_json::Value) -> WarGraph {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new(field).unwrap(),
            DispatchRule::LastWrite,
            Some(default),
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("go?")),
                Some(FieldName::new(field).unwrap()),
            ),
        );
        graph.add_entry(NodeId::new("gate"));
        graph
    }

    /// Test 3a (Task 4): changing a Gate's `kind` alone changes the digest.
    #[test]
    fn fingerprint_differs_on_gate_kind() {
        let approval = approval_gate_graph("approved", serde_json::json!(false));

        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("approved").unwrap(),
            DispatchRule::LastWrite,
            Some(serde_json::json!("")),
            false,
        )]);
        let mut free_text = WarGraph::new(schema, EngineLimits::default());
        free_text.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::FreeText, InputMapping::new("go?")),
                Some(FieldName::new("approved").unwrap()),
            ),
        );
        free_text.add_entry(NodeId::new("gate"));

        assert_ne!(approval.fingerprint(), free_text.fingerprint());
    }

    /// Test 3b (Task 4): changing a Gate's `output_field` alone changes the
    /// digest.
    #[test]
    fn fingerprint_differs_on_output_field() {
        let schema = BattlefieldSchema::new(vec![
            FieldSpec::new(
                FieldName::new("approved_a").unwrap(),
                DispatchRule::LastWrite,
                Some(serde_json::json!(false)),
                false,
            ),
            FieldSpec::new(
                FieldName::new("approved_b").unwrap(),
                DispatchRule::LastWrite,
                Some(serde_json::json!(false)),
                false,
            ),
        ]);

        let mut field_a = WarGraph::new(schema.clone(), EngineLimits::default());
        field_a.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("go?")),
                Some(FieldName::new("approved_a").unwrap()),
            ),
        );
        field_a.add_entry(NodeId::new("gate"));

        let mut field_b = WarGraph::new(schema, EngineLimits::default());
        field_b.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("go?")),
                Some(FieldName::new("approved_b").unwrap()),
            ),
        );
        field_b.add_entry(NodeId::new("gate"));

        assert_ne!(field_a.fingerprint(), field_b.fingerprint());
    }

    /// Test 3c (Task 4): changing a Gate's `choices` alone changes the
    /// digest.
    #[test]
    fn fingerprint_differs_on_choices() {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("choice").unwrap(),
            DispatchRule::LastWrite,
            Some(serde_json::json!("")),
            false,
        )]);

        let mut no_choices = WarGraph::new(schema.clone(), EngineLimits::default());
        no_choices.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Choice, InputMapping::new("go?")),
                Some(FieldName::new("choice").unwrap()),
            ),
        );
        no_choices.add_entry(NodeId::new("gate"));

        let mut with_choices = WarGraph::new(schema, EngineLimits::default());
        with_choices.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Choice, InputMapping::new("go?"))
                    .with_choices(vec!["yes".to_string(), "no".to_string()]),
                Some(FieldName::new("choice").unwrap()),
            ),
        );
        with_choices.add_entry(NodeId::new("gate"));

        assert_ne!(no_choices.fingerprint(), with_choices.fingerprint());
    }

    /// Test 3d (Task 4): changing a Gate's `on_expire` DISCRIMINANT kind
    /// alone changes the digest.
    #[test]
    fn fingerprint_differs_on_on_expire_kind() {
        let fail_run = approval_gate_graph("approved", serde_json::json!(false));

        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("approved").unwrap(),
            DispatchRule::LastWrite,
            Some(serde_json::json!(false)),
            false,
        )]);
        let mut resume_with_default = WarGraph::new(schema, EngineLimits::default());
        resume_with_default.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("go?"))
                    .with_on_expire(OnExpire::ResumeWithDefault(serde_json::json!(true))),
                Some(FieldName::new("approved").unwrap()),
            ),
        );
        resume_with_default.add_entry(NodeId::new("gate"));

        assert_ne!(fail_run.fingerprint(), resume_with_default.fingerprint());
    }

    /// Test 4 (Task 4): changing `prompt_template`, `payload_template` or
    /// `expires_in` alone leaves the digest unchanged (ENG-FR-14).
    #[test]
    fn fingerprint_ignores_gate_templates_and_expiry() {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("approved").unwrap(),
            DispatchRule::LastWrite,
            Some(serde_json::json!(false)),
            false,
        )]);

        let mut base = WarGraph::new(schema.clone(), EngineLimits::default());
        base.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("go?")),
                Some(FieldName::new("approved").unwrap()),
            ),
        );
        base.add_entry(NodeId::new("gate"));

        let mut variant = WarGraph::new(schema, EngineLimits::default());
        variant.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(
                    ParleyKind::Approval,
                    InputMapping::new("a completely different prompt entirely"),
                )
                .with_payload_template(InputMapping::new("{approved}"))
                .with_expires_in(std::time::Duration::from_secs(999)),
                Some(FieldName::new("approved").unwrap()),
            ),
        );
        variant.add_entry(NodeId::new("gate"));

        assert_eq!(base.fingerprint(), variant.fingerprint());
    }

    // --- Plan 25-03, Task 3: fingerprint v5 -- on_error/cache are hashed,
    // retry/timeout are excluded -------------------------------------------

    #[test]
    fn changing_on_error_changes_the_fingerprint() {
        let mut base = WarGraph::new(one_field_schema(), EngineLimits::default());
        base.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        base.add_entry(NodeId::new("a"));
        base.set_aegis(
            NodeId::new("a"),
            Aegis {
                on_error: Some(ErrorHandlerSpec::Custom("handler-a".to_string())),
                ..Aegis::default()
            },
        );

        let mut variant = WarGraph::new(one_field_schema(), EngineLimits::default());
        variant.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        variant.add_entry(NodeId::new("a"));
        variant.set_aegis(
            NodeId::new("a"),
            Aegis {
                on_error: Some(ErrorHandlerSpec::Custom("handler-b".to_string())),
                ..Aegis::default()
            },
        );

        assert_ne!(
            base.fingerprint(),
            variant.fingerprint(),
            "changing a node's on_error must change the fingerprint (D-11)"
        );
    }

    #[test]
    fn changing_cache_policy_changes_the_fingerprint() {
        let mut base = WarGraph::new(one_field_schema(), EngineLimits::default());
        base.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        base.add_entry(NodeId::new("a"));
        base.set_aegis(
            NodeId::new("a"),
            Aegis {
                cache: Some(CachePolicy {
                    ttl: Duration::from_secs(30),
                    key: CacheKeySpec::Default,
                }),
                ..Aegis::default()
            },
        );

        let mut variant = WarGraph::new(one_field_schema(), EngineLimits::default());
        variant.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        variant.add_entry(NodeId::new("a"));
        variant.set_aegis(
            NodeId::new("a"),
            Aegis {
                cache: Some(CachePolicy {
                    ttl: Duration::from_secs(60),
                    key: CacheKeySpec::Default,
                }),
                ..Aegis::default()
            },
        );

        assert_ne!(
            base.fingerprint(),
            variant.fingerprint(),
            "changing a node's cache policy must change the fingerprint (D-11)"
        );
    }

    #[test]
    fn tuning_retry_does_not_change_the_fingerprint() {
        let base_aegis = Aegis {
            retry: Some(RetryPolicy::default()),
            ..Aegis::default()
        };
        let base = {
            let mut g = WarGraph::new(one_field_schema(), EngineLimits::default());
            g.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
            g.add_entry(NodeId::new("a"));
            g.set_aegis(NodeId::new("a"), base_aegis.clone());
            g
        };

        // Every RetryPolicy field, tuned one at a time.
        let variants = vec![
            RetryPolicy {
                max_attempts: 99,
                ..RetryPolicy::default()
            },
            RetryPolicy {
                initial_interval: Duration::from_millis(1),
                ..RetryPolicy::default()
            },
            RetryPolicy {
                backoff_factor: 9.9,
                ..RetryPolicy::default()
            },
            RetryPolicy {
                max_interval: Duration::from_secs(1),
                ..RetryPolicy::default()
            },
            RetryPolicy {
                jitter: false,
                ..RetryPolicy::default()
            },
        ];
        for retry in variants {
            let mut variant = WarGraph::new(one_field_schema(), EngineLimits::default());
            variant.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
            variant.add_entry(NodeId::new("a"));
            variant.set_aegis(
                NodeId::new("a"),
                Aegis {
                    retry: Some(retry.clone()),
                    ..Aegis::default()
                },
            );
            assert_eq!(
                base.fingerprint(),
                variant.fingerprint(),
                "tuning a RetryPolicy field must never change the fingerprint (D-11, Phase 23 \
                 D-18); offending retry: {retry:?}"
            );
        }
    }

    #[test]
    fn tuning_timeout_does_not_change_the_fingerprint() {
        let base = {
            let mut g = WarGraph::new(one_field_schema(), EngineLimits::default());
            g.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
            g.add_entry(NodeId::new("a"));
            g.set_aegis(
                NodeId::new("a"),
                Aegis {
                    timeout: Some(TimeoutPolicy {
                        run_timeout: Some(Duration::from_secs(30)),
                        idle_timeout: Some(Duration::from_secs(5)),
                    }),
                    ..Aegis::default()
                },
            );
            g
        };

        let mut variant = WarGraph::new(one_field_schema(), EngineLimits::default());
        variant.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        variant.add_entry(NodeId::new("a"));
        variant.set_aegis(
            NodeId::new("a"),
            Aegis {
                timeout: Some(TimeoutPolicy {
                    run_timeout: Some(Duration::from_secs(1)),
                    idle_timeout: Some(Duration::from_millis(1)),
                }),
                ..Aegis::default()
            },
        );

        assert_eq!(
            base.fingerprint(),
            variant.fingerprint(),
            "tuning run_timeout/idle_timeout must never change the fingerprint (D-11, Phase 23 \
             D-18)"
        );
    }

    #[test]
    fn aegis_hashing_is_sorted_by_node_id() {
        let handler = || Aegis {
            on_error: Some(ErrorHandlerSpec::Custom("h".to_string())),
            ..Aegis::default()
        };

        let mut registered_a_then_b = WarGraph::new(one_field_schema(), EngineLimits::default());
        registered_a_then_b.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        registered_a_then_b.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        registered_a_then_b.set_aegis(NodeId::new("a"), handler());
        registered_a_then_b.set_aegis(NodeId::new("b"), handler());
        registered_a_then_b.add_entry(NodeId::new("a"));

        let mut registered_b_then_a = WarGraph::new(one_field_schema(), EngineLimits::default());
        registered_b_then_a.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        registered_b_then_a.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        registered_b_then_a.set_aegis(NodeId::new("b"), handler());
        registered_b_then_a.set_aegis(NodeId::new("a"), handler());
        registered_b_then_a.add_entry(NodeId::new("a"));

        assert_eq!(
            registered_a_then_b.fingerprint(),
            registered_b_then_a.fingerprint(),
            "aegis registration order must never affect the fingerprint -- the section is \
             sorted by node id"
        );
    }

    #[tokio::test]
    async fn resume_still_matches_after_a_retry_tuning_edit() {
        let mut graph1 = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph1.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph1.add_entry(NodeId::new("a"));
        graph1.set_aegis(
            NodeId::new("a"),
            Aegis {
                retry: Some(RetryPolicy {
                    max_attempts: 3,
                    ..RetryPolicy::default()
                }),
                ..Aegis::default()
            },
        );

        let store = StdArc::new(crate::engine::test_support::RecordingWaypointStore::new());
        let engine = crate::engine::WarEngine::new(
            StdArc::new(crate::engine::test_support::RecordingPaladinPort::new()),
            StdArc::clone(&store),
        );
        let thread =
            paladin_core::platform::container::waypoint::ThreadId::new("retry-tuning-resume")
                .unwrap();
        let outcome = engine
            .start(
                &graph1,
                thread.clone(),
                paladin_core::platform::container::battlefield::StateDelta::new(),
            )
            .await
            .unwrap();
        assert!(matches!(outcome, RunOutcome::Completed { .. }));

        // Tighten the retry policy -- the exact field the fingerprint must
        // exclude -- on an otherwise byte-identical graph.
        let mut graph2 = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph2.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph2.add_entry(NodeId::new("a"));
        graph2.set_aegis(
            NodeId::new("a"),
            Aegis {
                retry: Some(RetryPolicy {
                    max_attempts: 10,
                    ..RetryPolicy::default()
                }),
                ..Aegis::default()
            },
        );

        let outcome2 = engine.resume(&graph2, thread).await;
        assert!(
            matches!(outcome2, Ok(RunOutcome::Completed { .. })),
            "a retry-tuning edit must never trip GraphMismatch on resume; got {outcome2:?}"
        );
    }

    /// Test 5 (Task 4): two Gate configurations whose concatenated field
    /// bytes would collide under delimiter joining produce different
    /// digests -- the length-prefixed `push_field` discipline (22.1 CR-01)
    /// applied to the `;gates:` section's `choices` list.
    #[test]
    fn fingerprint_gate_section_is_length_prefixed() {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("choice").unwrap(),
            DispatchRule::LastWrite,
            Some(serde_json::json!("")),
            false,
        )]);

        // Two choices "a" and "bc" vs. one choice "ab" plus "c": under an
        // unprefixed concatenation both produce the same joined bytes
        // ("abc"); the length prefix on each `push_field`-written choice
        // makes the split point unambiguous.
        let mut two_three = WarGraph::new(schema.clone(), EngineLimits::default());
        two_three.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Choice, InputMapping::new("go?"))
                    .with_choices(vec!["a".to_string(), "bc".to_string()]),
                Some(FieldName::new("choice").unwrap()),
            ),
        );
        two_three.add_entry(NodeId::new("gate"));

        let mut three_two = WarGraph::new(schema, EngineLimits::default());
        three_two.add_node(
            NodeId::new("gate"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Choice, InputMapping::new("go?"))
                    .with_choices(vec!["ab".to_string(), "c".to_string()]),
                Some(FieldName::new("choice").unwrap()),
            ),
        );
        three_two.add_entry(NodeId::new("gate"));

        assert_ne!(two_three.fingerprint(), three_two.fingerprint());
    }

    #[test]
    fn engine_limits_default_is_50_and_25() {
        let limits = EngineLimits::default();
        assert_eq!(limits.max_supersteps, 50);
        assert_eq!(limits.max_node_visits, 25);
    }

    #[test]
    fn engine_limits_default_max_muster_tasks_is_100() {
        assert_eq!(EngineLimits::default().max_muster_tasks, 100);
    }

    #[test]
    fn validate_rejects_zero_max_muster_tasks() {
        let graph = WarGraph::new(
            one_field_schema(),
            EngineLimits {
                max_muster_tasks: 0,
                ..EngineLimits::default()
            },
        );
        assert!(matches!(
            graph.validate(&CustomDispatchResolver::new(), &EngineRegistries::default()),
            Err(EngineError::InvalidLimits { .. })
        ));
    }

    // --- CF-03, D-12: worker-template well-formedness (Plan 23-05).

    #[test]
    fn worker_template_is_exempt_from_the_unreachable_rejection() {
        // A worker template with no static incoming edges -- reachable only
        // via runtime NextStep::Muster dispatch -- must still validate,
        // exactly like a WarGraph::mark_dynamic_target node.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("planner"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_worker_template(
            NodeId::new("worker"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_entry(NodeId::new("planner"));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
        assert!(graph.is_worker_template(&NodeId::new("worker")));
    }

    #[test]
    fn worker_template_may_not_be_an_entry_node() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_worker_template(
            NodeId::new("worker"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_entry(NodeId::new("worker"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(err, EngineError::WorkerTemplateIsEntry { .. }));
    }

    #[test]
    fn worker_template_may_not_have_static_incoming_edges() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("planner"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_worker_template(
            NodeId::new("worker"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_edge(EdgeSpec {
            from: NodeId::new("planner"),
            to: NodeId::new("worker"),
            condition: None,
        });
        graph.add_entry(NodeId::new("planner"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(
            err,
            EngineError::WorkerTemplateHasStaticIncomingEdge { .. }
        ));
    }

    #[test]
    fn worker_template_may_have_static_outgoing_edges() {
        // A worker template MAY route to a defer-marked aggregator (D-17) --
        // only its INCOMING side is restricted.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("planner"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_worker_template(
            NodeId::new("worker"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_deferred_node(
            NodeId::new("aggregator"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_edge(EdgeSpec {
            from: NodeId::new("worker"),
            to: NodeId::new("aggregator"),
            condition: None,
        });
        graph.add_entry(NodeId::new("planner"));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
    }

    #[test]
    fn schema_field_named_with_the_muster_prefix_is_rejected() {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("muster.payload").unwrap(),
            DispatchRule::LastWrite,
            None,
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::MusterPrefixSchemaField { fields, .. } => {
                assert_eq!(fields, vec!["muster.payload".to_string()]);
            }
            other => panic!("expected MusterPrefixSchemaField, got {other:?}"),
        }
    }

    #[test]
    fn schema_field_with_parley_prefix_is_rejected_by_validate() {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("parley.value").unwrap(),
            DispatchRule::LastWrite,
            None,
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::ParleyPrefixSchemaField { fields, .. } => {
                assert_eq!(fields, vec!["parley.value".to_string()]);
            }
            other => panic!("expected ParleyPrefixSchemaField, got {other:?}"),
        }
    }

    // --- BUG-02 / ENG-FR-02a: eligible-set reachability regression tests
    // (Phase 22 Plan 15, gap G-22-3). These fail before the fix lands in
    // Task 2 -- see 22-15-SUMMARY.md for the pre-fix evidence capture that
    // proves the defect (validate() accepts a stranded self-loop-only node,
    // and a run over it reports `Completed` with that node's run_count() at
    // 0).

    use crate::engine::WaypointDurability;
    use crate::engine::hooks::TraceDispatcher;
    use crate::engine::test_support::{
        CountingFunctionNode, RecordingPaladinPort, RecordingWaypointStore,
    };
    use paladin_core::platform::container::battlefield::StateDelta;
    use paladin_core::platform::container::waypoint::ThreadId;

    /// Run `graph` to completion through the real superstep loop (Function
    /// nodes only -- no `PaladinPort` calls are configured), the same way
    /// `engine::superstep::tests::run_default` does, so a "reachable
    /// variant runs" assertion exercises the real engine rather than only
    /// `validate`.
    async fn run_to_completion(graph: &WarGraph) -> RunOutcome {
        let store = RecordingWaypointStore::new();
        let paladin_port: StdArc<dyn paladin_ports::output::paladin_port::PaladinPort> =
            StdArc::new(RecordingPaladinPort::new());
        let trace = StdArc::new(TraceDispatcher::new(
            ThreadId::new("reachability-regression").unwrap(),
            None,
            None,
        ));
        let interceptors: Vec<StdArc<dyn crate::engine::hooks::NodeInterceptor>> = Vec::new();

        crate::engine::superstep::run(
            &store,
            WaypointDurability::Strict,
            None,
            &CustomDispatchResolver::new(),
            &EngineRegistries::default(),
            graph,
            ThreadId::new("reachability-regression").unwrap(),
            Battlefield::initialize(graph.schema().clone(), &StateDelta::new()).unwrap(),
            graph.entry().to_vec(),
            std::collections::BTreeMap::new(),
            None,
            None,
            None,
            1,
            &paladin_port,
            &trace,
            &interceptors,
            &None,
            &None,
            &None,
            None,
            std::time::Duration::from_secs(30),
            None,
            None,
            None,
            None,
        )
        .await
        .unwrap()
    }

    #[test]
    fn validate_rejects_self_loop_only_stranded_node_naming_it() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("stranded"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_edge(EdgeSpec {
            from: NodeId::new("stranded"),
            to: NodeId::new("stranded"),
            condition: None,
        });
        graph.add_entry(NodeId::new("entry"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::UnreachableNode { nodes, reason } => {
                assert_eq!(nodes, vec![NodeId::new("stranded")]);
                assert!(
                    reason.contains("stranded"),
                    "reason should name the offending node: {reason}"
                );
            }
            other => panic!("expected UnreachableNode, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_multiple_stranded_nodes_in_one_error_registration_order() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("c"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("d"), NodeSpec::Function(StdArc::new(NoopNode)));
        for id in ["b", "c", "d"] {
            graph.add_edge(EdgeSpec {
                from: NodeId::new(id),
                to: NodeId::new(id),
                condition: None,
            });
        }
        graph.add_entry(NodeId::new("entry"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::UnreachableNode { nodes, reason } => {
                assert_eq!(
                    nodes,
                    vec![NodeId::new("b"), NodeId::new("c"), NodeId::new("d")],
                    "all three offenders must be reported together, in registration order"
                );
                for id in ["b", "c", "d"] {
                    assert!(reason.contains(id), "reason should name {id}: {reason}");
                }
            }
            other => panic!("expected UnreachableNode, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn validate_accepts_and_runs_stranded_node_once_made_reachable_from_entry() {
        // Deliberately no self-loop on "stranded" here (unlike the
        // rejection test's fixture): a node whose incoming edges are BOTH
        // a self-loop and an external edge can never resolve its own
        // self-loop edge's Pending state before it first runs (ENG-FR-06's
        // join semantics require every incoming edge to resolve, and a
        // self-loop's source is the node itself) -- an unrelated engine
        // property, not what this check is pinning. This fixture isolates
        // "made reachable from entry" cleanly: an otherwise-edgeless node,
        // exactly the kind the isolated-node rejection test above also
        // uses, now wired to entry.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        let entry = CountingFunctionNode::fixed(
            FieldName::new("result").unwrap(),
            serde_json::json!("entry-ran"),
        );
        let formerly_stranded = CountingFunctionNode::fixed(
            FieldName::new("result").unwrap(),
            serde_json::json!("stranded-ran"),
        );
        graph.add_node(NodeId::new("entry"), NodeSpec::Function(entry));
        graph.add_node(
            NodeId::new("stranded"),
            NodeSpec::Function(formerly_stranded.clone()),
        );
        // The fix: an edge from entry making "stranded" reachable.
        graph.add_edge(EdgeSpec {
            from: NodeId::new("entry"),
            to: NodeId::new("stranded"),
            condition: None,
        });
        graph.add_entry(NodeId::new("entry"));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );

        let outcome = run_to_completion(&graph).await;
        assert!(matches!(outcome, RunOutcome::Completed { .. }));
        assert_eq!(
            formerly_stranded.run_count(),
            1,
            "the formerly-stranded node must actually execute once reachable"
        );
    }

    #[tokio::test]
    async fn validate_accepts_and_runs_stranded_node_once_marked_dynamic_target() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        let entry = CountingFunctionNode::fixed(
            FieldName::new("result").unwrap(),
            serde_json::json!("entry-ran"),
        );
        graph.add_node(NodeId::new("entry"), NodeSpec::Function(entry));
        graph.add_node(
            NodeId::new("jump-target"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_entry(NodeId::new("entry"));
        graph.mark_dynamic_target(NodeId::new("jump-target"));

        // No edge at all into "jump-target" -- the marker alone is enough.
        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );

        let outcome = run_to_completion(&graph).await;
        assert!(matches!(outcome, RunOutcome::Completed { .. }));
    }

    #[tokio::test]
    async fn self_loop_on_entry_node_still_validates_and_runs() {
        // Readiness dodge, not a strandedness workaround: `a` is the only
        // node in this graph, so its self-loop is its only incoming edge --
        // a single-node self-loop graph needs an entry to ever start at
        // all, regardless of BUG-02's eligible-set check (entry nodes are
        // always eligible) or BUG-03's starvation-release fix
        // (`Frontier::starved_release`, `engine::superstep`), neither of
        // which this shape needs: `a` has no feed from outside itself, so a
        // non-entry `a` genuinely could never take its first turn here.
        // Entry status is what bootstraps it (Phase 22 Plan 16 audit,
        // `22-deferred-items.md`).
        let field_name = FieldName::new("status").unwrap();
        let node = CountingFunctionNode::new(move |run_index, _state| {
            let status = if run_index == 1 {
                "approved"
            } else {
                "looping"
            };
            let mut delta = StateDelta::new();
            delta.set(field_name.clone(), status).unwrap();
            delta
        });
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("status").unwrap(),
            DispatchRule::LastWrite,
            None,
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(node.clone()));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("a"),
            condition: Some(EdgeCondition::Contains("looping".to_string())),
        });
        graph.add_entry(NodeId::new("a"));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok(),
            "self-loops remain legal on entry nodes -- the check rejects strandedness, not loops"
        );

        let outcome = run_to_completion(&graph).await;
        assert!(matches!(outcome, RunOutcome::Completed { .. }));
        assert_eq!(node.run_count(), 2);
    }

    #[test]
    fn validate_accepts_self_loop_on_node_reachable_from_entry_by_normal_edge() {
        // Deliberately `validate`-only -- this is the "unrelated" bucket of
        // the Phase 22 Plan 16 fixture audit (`22-deferred-items.md`): `b`
        // here has BOTH a self-loop and an external incoming edge from `a`.
        // Before BUG-03 was fixed, running this graph to completion would
        // have reproduced BUG-03's cycle-bootstrap starvation (a `Pending`
        // self-loop edge blocked `b`'s first turn even though the external
        // edge from `a` fired); `Frontier::starved_release`
        // (`engine::superstep`) now releases `b` in exactly this shape, so
        // running it would no longer reproduce a defect. This fixture
        // stays `validate`-only regardless, because that is still the
        // point it pins -- that `validate`, a static check, has no opinion
        // about runtime readiness. See the now-passing regression tests
        // `self_looping_node_fed_by_upstream_edge_can_never_take_first_turn`
        // and `cycle_node_fed_from_outside_the_cycle_takes_its_first_turn`
        // in `engine::superstep` for the runnable BUG-03 coverage.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("b"),
            condition: None,
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("b"),
            to: NodeId::new("b"),
            condition: None,
        });
        graph.add_entry(NodeId::new("a"));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
    }

    #[test]
    fn validate_rejects_graph_with_no_entry_point_naming_absent_entry() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        // No add_entry call at all.

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::UnreachableNode { nodes, reason } => {
                assert_eq!(nodes, vec![NodeId::new("a")]);
                assert!(
                    reason.contains("entry"),
                    "reason should name the absent entry point as the cause, distinguishing \
                     this from the ordinary stranded case: {reason}"
                );
            }
            other => panic!("expected UnreachableNode, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_isolated_node_with_no_edges_when_graph_has_entry() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("isolated"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_entry(NodeId::new("entry"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::UnreachableNode { nodes, .. } => {
                assert_eq!(nodes, vec![NodeId::new("isolated")]);
            }
            other => panic!("expected UnreachableNode, got {other:?}"),
        }
    }

    #[test]
    fn validate_prefers_limit_error_over_unreachable_node() {
        let mut graph = WarGraph::new(
            one_field_schema(),
            EngineLimits {
                max_supersteps: 0,
                ..EngineLimits::default()
            },
        );
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("stranded"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_edge(EdgeSpec {
            from: NodeId::new("stranded"),
            to: NodeId::new("stranded"),
            condition: None,
        });
        graph.add_entry(NodeId::new("entry"));

        assert!(matches!(
            graph.validate(&CustomDispatchResolver::new(), &EngineRegistries::default()),
            Err(EngineError::InvalidLimits { .. })
        ));
    }

    #[test]
    fn validate_prefers_unknown_node_error_over_unreachable_node() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("stranded"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_edge(EdgeSpec {
            from: NodeId::new("stranded"),
            to: NodeId::new("stranded"),
            condition: None,
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("entry"),
            to: NodeId::new("ghost"),
            condition: None,
        });
        graph.add_entry(NodeId::new("entry"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(matches!(err, EngineError::UnknownNode(id) if id == NodeId::new("ghost")));
    }

    #[test]
    fn validate_prefers_custom_dispatch_error_over_unreachable_node() {
        let schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("special").unwrap(),
            DispatchRule::Custom("merge_scores".to_string()),
            None,
            false,
        )]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("stranded"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_edge(EdgeSpec {
            from: NodeId::new("stranded"),
            to: NodeId::new("stranded"),
            condition: None,
        });
        graph.add_entry(NodeId::new("entry"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::Battlefield(BattlefieldError::CustomDispatchNotRegistered { name }) => {
                assert_eq!(name, "merge_scores");
            }
            other => panic!("expected CustomDispatchNotRegistered, got {other:?}"),
        }
    }

    // --- D-03 / BUG-03: unschedulable-cycle validate-time guard (Phase
    // 22.1 Plan 02). `unschedulable_unfed_nodes` is the fixpoint
    // `validate_schedulable` consumes -- see both methods' rustdoc for the
    // rule. These tests exercise the private fixpoint directly (same-module
    // access) so the fixpoint's own behaviour is pinned independently of
    // `validate`'s clause ordering, which the fourth test below pins
    // separately.

    #[test]
    fn unschedulable_unfed_nodes_is_empty_for_a_cycle_fed_from_entry() {
        // entry -> a, a -> b, b -> a; only "entry" is a declared entry
        // point. This is exactly the shape ENG-FR-06a's starvation release
        // (Plan 22.1-01) fixed: "a" is fed from outside the {a, b}
        // component by "entry", so the whole component is reachable from a
        // single external firing -- this fixpoint must NOT reject it.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("entry"),
            to: NodeId::new("a"),
            condition: None,
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("b"),
            condition: None,
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("b"),
            to: NodeId::new("a"),
            condition: None,
        });
        graph.add_entry(NodeId::new("entry"));

        assert!(graph.unschedulable_unfed_nodes().is_empty());
        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok(),
            "a cycle fed from entry must validate cleanly -- it is schedulable via the \
             starvation release"
        );
    }

    #[test]
    fn unschedulable_unfed_nodes_names_every_node_of_an_externally_unfed_cycle() {
        // An entry node plus a disjoint 2-cycle x -> y, y -> x: neither x
        // nor y is entry, and no edge reaches the pair from outside it --
        // the component can never receive a fired edge from anywhere but
        // its own members, so the starvation release can never bootstrap
        // it.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(NodeId::new("x"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("y"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("x"),
            to: NodeId::new("y"),
            condition: None,
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("y"),
            to: NodeId::new("x"),
            condition: None,
        });
        graph.add_entry(NodeId::new("entry"));

        assert_eq!(
            graph.unschedulable_unfed_nodes(),
            vec![NodeId::new("x"), NodeId::new("y")],
            "both cycle members must be named, in node_order order"
        );
    }

    #[test]
    fn unschedulable_unfed_nodes_exempts_runtime_entry_marked_nodes() {
        // Same externally-unfed 2-cycle as above, but both members are
        // marked dynamic_target -- the declared runtime-entry escape hatch
        // must exempt them from this check exactly as it does from the
        // eligible-set check.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(NodeId::new("x"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("y"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("x"),
            to: NodeId::new("y"),
            condition: None,
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("y"),
            to: NodeId::new("x"),
            condition: None,
        });
        graph.add_entry(NodeId::new("entry"));
        graph.mark_dynamic_target(NodeId::new("x"));
        graph.mark_dynamic_target(NodeId::new("y"));

        assert!(
            graph.unschedulable_unfed_nodes().is_empty(),
            "runtime-entry-marked nodes must be exempted from the unschedulable-cycle check"
        );
    }

    #[test]
    fn validate_prefers_unreachable_node_error_over_unschedulable_cycle() {
        // The externally-unfed 2-cycle, unmarked: validate_eligible_set
        // rejects "x" and "y" as UnreachableNode first (they are not
        // statically reachable from "entry" and carry no dynamic_target
        // marker), so validate() must never reach validate_schedulable's
        // UnschedulableCycle clause for this graph -- the ordering pinned
        // by D-02(d).
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("entry"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(NodeId::new("x"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("y"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("x"),
            to: NodeId::new("y"),
            condition: None,
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("y"),
            to: NodeId::new("x"),
            condition: None,
        });
        graph.add_entry(NodeId::new("entry"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(
            matches!(err, EngineError::UnreachableNode { .. }),
            "expected UnreachableNode (eligible-set clause runs first), got {err:?}"
        );
    }

    // --- BUG-01 / CF-01: registered-evaluator edge conditions, engine
    // validation half. These reproduce BUG-01 on the `WarEngine` path and
    // are committed FAILING (RED) before the fix (GREEN) lands in the same
    // task, per D-05 / traceability protocol step 4.

    #[test]
    fn unregistered_custom_edge_condition_fails_graph_validation() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("b"),
            condition: Some(EdgeCondition::Custom("is_urgent".to_string())),
        });
        graph.add_entry(NodeId::new("a"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::UnregisteredEdgeCondition { names } => {
                assert_eq!(names, vec!["is_urgent".to_string()]);
            }
            other => panic!("expected UnregisteredEdgeCondition, got {other:?}"),
        }
    }

    #[test]
    fn every_unregistered_custom_name_is_listed_sorted_and_deduped() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("c"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("b"),
            condition: Some(EdgeCondition::Custom("zeta".to_string())),
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("c"),
            condition: Some(EdgeCondition::Custom("alpha".to_string())),
        });
        graph.add_edge(EdgeSpec {
            from: NodeId::new("b"),
            to: NodeId::new("c"),
            condition: Some(EdgeCondition::Custom("alpha".to_string())),
        });
        graph.add_entry(NodeId::new("a"));

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::UnregisteredEdgeCondition { names } => {
                assert_eq!(names, vec!["alpha".to_string(), "zeta".to_string()]);
            }
            other => panic!("expected UnregisteredEdgeCondition, got {other:?}"),
        }
    }

    #[test]
    fn validate_accepts_registered_custom_edge_condition() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(NodeId::new("b"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_edge(EdgeSpec {
            from: NodeId::new("a"),
            to: NodeId::new("b"),
            condition: Some(EdgeCondition::Custom("is_urgent".to_string())),
        });
        graph.add_entry(NodeId::new("a"));

        struct AlwaysTrue;
        #[async_trait::async_trait]
        impl crate::edge_evaluator::EdgeConditionEvaluator for AlwaysTrue {
            async fn evaluate(
                &self,
                _output: &str,
                _ctx: &crate::edge_evaluator::EdgeContext<'_>,
            ) -> Result<bool, crate::edge_evaluator::EdgeEvaluatorError> {
                Ok(true)
            }
        }
        let mut registries = EngineRegistries::default();
        registries
            .edge_evaluators
            .register("is_urgent", StdArc::new(AlwaysTrue));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &registries)
                .is_ok()
        );
    }

    // --- Plan 23-08: StateMap and recursive-embedding validation ---------

    fn trivial_graph_named(node_name: &str) -> WarGraph {
        let mut g = WarGraph::new(one_field_schema(), EngineLimits::default());
        g.add_node(
            NodeId::new(node_name),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        g.add_entry(NodeId::new(node_name));
        g
    }

    fn trivial_graph() -> WarGraph {
        trivial_graph_named("only")
    }

    #[test]
    fn state_map_input_naming_an_unknown_parent_field_fails_validation() {
        let child = trivial_graph();
        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        let sub = NodeId::new("sub");
        let state_map = StateMap::new().with_input(
            FieldName::new("ghost_parent").unwrap(),
            FieldName::new("result").unwrap(),
        );
        parent.add_node(sub.clone(), NodeSpec::battalion(Arc::new(child), state_map));
        parent.add_entry(sub);

        let err = parent
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::BattalionStateMapUnknownField { fields, .. } => {
                assert!(
                    fields.iter().any(|f| f.contains("ghost_parent")),
                    "fields: {fields:?}"
                );
            }
            other => panic!("expected BattalionStateMapUnknownField, got {other:?}"),
        }
    }

    #[test]
    fn state_map_input_naming_an_unknown_child_field_fails_validation() {
        let child = trivial_graph();
        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        let sub = NodeId::new("sub");
        let state_map = StateMap::new().with_input(
            FieldName::new("result").unwrap(),
            FieldName::new("ghost_child").unwrap(),
        );
        parent.add_node(sub.clone(), NodeSpec::battalion(Arc::new(child), state_map));
        parent.add_entry(sub);

        let err = parent
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::BattalionStateMapUnknownField { fields, .. } => {
                assert!(
                    fields.iter().any(|f| f.contains("ghost_child")),
                    "fields: {fields:?}"
                );
            }
            other => panic!("expected BattalionStateMapUnknownField, got {other:?}"),
        }
    }

    #[test]
    fn state_map_output_naming_an_unknown_child_field_fails_validation() {
        let child = trivial_graph();
        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        let sub = NodeId::new("sub");
        let state_map = StateMap::new().with_output(
            FieldName::new("ghost_child").unwrap(),
            FieldName::new("result").unwrap(),
        );
        parent.add_node(sub.clone(), NodeSpec::battalion(Arc::new(child), state_map));
        parent.add_entry(sub);

        let err = parent
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::BattalionStateMapUnknownField { fields, .. } => {
                assert!(
                    fields.iter().any(|f| f.contains("ghost_child")),
                    "fields: {fields:?}"
                );
            }
            other => panic!("expected BattalionStateMapUnknownField, got {other:?}"),
        }
    }

    #[test]
    fn state_map_output_naming_an_unknown_parent_field_fails_validation() {
        let child = trivial_graph();
        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        let sub = NodeId::new("sub");
        let state_map = StateMap::new().with_output(
            FieldName::new("result").unwrap(),
            FieldName::new("ghost_parent").unwrap(),
        );
        parent.add_node(sub.clone(), NodeSpec::battalion(Arc::new(child), state_map));
        parent.add_entry(sub);

        let err = parent
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::BattalionStateMapUnknownField { fields, .. } => {
                assert!(
                    fields.iter().any(|f| f.contains("ghost_parent")),
                    "fields: {fields:?}"
                );
            }
            other => panic!("expected BattalionStateMapUnknownField, got {other:?}"),
        }
    }

    #[test]
    fn every_offending_mapped_field_is_reported_not_just_the_first() {
        let child = trivial_graph();
        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        let sub = NodeId::new("sub");
        let state_map = StateMap::new()
            .with_input(
                FieldName::new("ghost_parent_1").unwrap(),
                FieldName::new("result").unwrap(),
            )
            .with_input(
                FieldName::new("result").unwrap(),
                FieldName::new("ghost_child_1").unwrap(),
            )
            .with_output(
                FieldName::new("ghost_child_2").unwrap(),
                FieldName::new("result").unwrap(),
            )
            .with_output(
                FieldName::new("result").unwrap(),
                FieldName::new("ghost_parent_2").unwrap(),
            );
        parent.add_node(sub.clone(), NodeSpec::battalion(Arc::new(child), state_map));
        parent.add_entry(sub);

        let err = parent
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        match err {
            EngineError::BattalionStateMapUnknownField { fields, .. } => {
                assert_eq!(
                    fields.len(),
                    4,
                    "all four offenders must be reported at once: {fields:?}"
                );
            }
            other => panic!("expected BattalionStateMapUnknownField, got {other:?}"),
        }
    }

    #[test]
    fn child_graph_is_validated_with_the_parents_registries() {
        let mut child = WarGraph::new(one_field_schema(), EngineLimits::default());
        let a = NodeId::new("a");
        let b = NodeId::new("b");
        child.add_node(a.clone(), NodeSpec::Function(StdArc::new(NoopNode)));
        child.add_node(b.clone(), NodeSpec::Function(StdArc::new(NoopNode)));
        child.add_edge(EdgeSpec {
            from: a.clone(),
            to: b.clone(),
            condition: Some(EdgeCondition::Custom("special".to_string())),
        });
        child.add_entry(a);

        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        let sub = NodeId::new("sub");
        parent.add_node(
            sub.clone(),
            NodeSpec::battalion(Arc::new(child), StateMap::new()),
        );
        parent.add_entry(sub);

        // Unregistered on either side: fails, because the child is
        // validated with the SAME registry the parent was given (D-19).
        let err = parent
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(
            matches!(err, EngineError::UnregisteredEdgeCondition { .. }),
            "got {err:?}"
        );

        // Registered on the PARENT's own registry: the child validates too.
        struct AlwaysTrue;
        #[async_trait::async_trait]
        impl crate::edge_evaluator::EdgeConditionEvaluator for AlwaysTrue {
            async fn evaluate(
                &self,
                _output: &str,
                _ctx: &crate::edge_evaluator::EdgeContext<'_>,
            ) -> Result<bool, crate::edge_evaluator::EdgeEvaluatorError> {
                Ok(true)
            }
        }
        let mut registries = EngineRegistries::default();
        registries
            .edge_evaluators
            .register("special", StdArc::new(AlwaysTrue));
        assert!(
            parent
                .validate(&CustomDispatchResolver::new(), &registries)
                .is_ok()
        );
    }

    #[test]
    fn child_graph_with_its_own_structural_defect_fails_the_parent_validate() {
        let child_schema = BattlefieldSchema::new(vec![FieldSpec::new(
            FieldName::new("special").unwrap(),
            DispatchRule::Custom("missing".to_string()),
            None,
            false,
        )]);
        let mut child = WarGraph::new(child_schema, EngineLimits::default());
        child.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        child.add_entry(NodeId::new("a"));

        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        let sub = NodeId::new("sub");
        parent.add_node(
            sub.clone(),
            NodeSpec::battalion(Arc::new(child), StateMap::new()),
        );
        parent.add_entry(sub);

        let err = parent
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .unwrap_err();
        assert!(
            matches!(
                err,
                EngineError::Battlefield(BattlefieldError::CustomDispatchNotRegistered { .. })
            ),
            "got {err:?}"
        );
    }

    // NOTE (Plan 23-10, D-18): `v3`'s new `battalion:` section correctly
    // distinguishes a `NodeSpec::Battalion` node from a `NodeSpec::Function`
    // node -- v2 taken alone did not (both got the same "no output field"
    // tag byte), which is exactly the coincidental blindness that let the
    // two tests below previously fake self-containment by embedding a
    // structurally-"identical" (under v2's blind spot) leaf graph and
    // relying on it hashing the same as its Battalion-wrapping parent.
    // Under `v3`'s now depth-sensitive, Merkle-style encoding (each
    // Battalion node hashes its child's OWN fingerprint string), a
    // descendant's fingerprint can never algebraically equal an ancestor's
    // via honest finite construction: the ancestor's hash is partly
    // DEFINED BY the descendant's hash through the wrapping chain, so
    // requiring equality asks for a hash fixed point, which a
    // collision-resistant hash function does not yield except by
    // astronomically unlikely accident. That is a genuine correctness
    // improvement (RecursiveEmbedding can no longer misfire OR be
    // legitimately reachable through an encoding blind spot), but it means
    // these two tests must now exercise `validate_battalion_children`'s
    // ancestry-collision check directly, seeding a hand-built ancestry
    // list, rather than manufacturing an impossible hash coincidence
    // end-to-end through the public `validate` entry point.

    #[test]
    fn directly_recursive_embedding_is_rejected() {
        // Simulates self-containment -- an immutable Arc<WarGraph> cannot
        // literally self-contain (D-19's own defensive rationale for a
        // fingerprint path-set walk rather than pointer identity) -- by
        // calling the private ancestry-walk helper with a starting ancestry
        // that already contains the embedded child's own fingerprint, as if
        // an outer caller had already visited a graph with that exact
        // fingerprint. The collision fires on the FIRST node checked (no
        // recursion needed), matching "direct" self-reference.
        let child = trivial_graph_named("child");
        let child_fp = child.fingerprint();

        let mut outer = WarGraph::new(one_field_schema(), EngineLimits::default());
        outer.add_node(
            NodeId::new("only"),
            NodeSpec::battalion(Arc::new(child), StateMap::new()),
        );
        outer.add_entry(NodeId::new("only"));

        let err = outer
            .validate_battalion_children(
                &CustomDispatchResolver::new(),
                &EngineRegistries::default(),
                &[child_fp],
            )
            .unwrap_err();
        assert!(
            matches!(err, EngineError::RecursiveEmbedding { .. }),
            "got {err:?}"
        );
    }

    #[test]
    fn transitively_recursive_embedding_is_rejected() {
        // A -> B -> collision: the starting ancestry is seeded with the
        // GRANDCHILD's fingerprint (simulating a third level up the real
        // descent chain), so the collision is only discovered after
        // `validate_battalion_children` has recursed one level down from A
        // into B -- exercising the same multi-level `next_ancestry`
        // accumulation a genuine multi-level embedding would use, without
        // an impossible self-referential fingerprint coincidence (see
        // `directly_recursive_embedding_is_rejected`'s comment above).
        let grandchild = trivial_graph_named("grandchild");
        let grandchild_fp = grandchild.fingerprint();

        let mut b = WarGraph::new(one_field_schema(), EngineLimits::default());
        b.add_node(
            NodeId::new("mid"),
            NodeSpec::battalion(Arc::new(grandchild), StateMap::new()),
        );
        b.add_entry(NodeId::new("mid"));

        let mut a = WarGraph::new(one_field_schema(), EngineLimits::default());
        a.add_node(
            NodeId::new("only"),
            NodeSpec::battalion(Arc::new(b), StateMap::new()),
        );
        a.add_entry(NodeId::new("only"));

        let err = a
            .validate_battalion_children(
                &CustomDispatchResolver::new(),
                &EngineRegistries::default(),
                &[grandchild_fp],
            )
            .unwrap_err();
        assert!(
            matches!(err, EngineError::RecursiveEmbedding { .. }),
            "got {err:?}"
        );
    }

    #[test]
    fn deep_but_acyclic_nesting_validates() {
        let level3 = trivial_graph_named("level3_leaf");
        let mut level2 = WarGraph::new(one_field_schema(), EngineLimits::default());
        level2.add_node(
            NodeId::new("level2_node"),
            NodeSpec::battalion(Arc::new(level3), StateMap::new()),
        );
        level2.add_entry(NodeId::new("level2_node"));

        let mut level1 = WarGraph::new(one_field_schema(), EngineLimits::default());
        level1.add_node(
            NodeId::new("level1_node"),
            NodeSpec::battalion(Arc::new(level2), StateMap::new()),
        );
        level1.add_entry(NodeId::new("level1_node"));

        assert!(
            level1
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
    }

    #[test]
    fn state_map_mapping_one_child_field_to_two_parent_fields_is_accepted() {
        let child = trivial_graph();
        let parent_schema = BattlefieldSchema::new(vec![
            FieldSpec::new(
                FieldName::new("result").unwrap(),
                DispatchRule::LastWrite,
                None,
                false,
            ),
            FieldSpec::new(
                FieldName::new("result2").unwrap(),
                DispatchRule::LastWrite,
                None,
                false,
            ),
        ]);
        let mut parent = WarGraph::new(parent_schema, EngineLimits::default());
        let sub = NodeId::new("sub");
        let state_map = StateMap::new()
            .with_output(
                FieldName::new("result").unwrap(),
                FieldName::new("result").unwrap(),
            )
            .with_output(
                FieldName::new("result").unwrap(),
                FieldName::new("result2").unwrap(),
            );
        parent.add_node(sub.clone(), NodeSpec::battalion(Arc::new(child), state_map));
        parent.add_entry(sub);

        assert!(
            parent
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
    }

    #[test]
    fn state_map_with_empty_inputs_is_accepted() {
        let child = trivial_graph();
        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        let sub = NodeId::new("sub");
        let state_map = StateMap::new().with_output(
            FieldName::new("result").unwrap(),
            FieldName::new("result").unwrap(),
        );
        assert!(state_map.inputs.is_empty());
        parent.add_node(sub.clone(), NodeSpec::battalion(Arc::new(child), state_map));
        parent.add_entry(sub);

        assert!(
            parent
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok()
        );
    }

    // --- Plan 25-03: EngineRegistries, the two fail-closed registries, and
    // the Aegis validation matrix -----------------------------------------

    #[test]
    fn unregistered_custom_retry_predicate_fails_validation() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));
        graph.set_aegis(
            NodeId::new("a"),
            Aegis {
                retry: Some(RetryPolicy {
                    retry_on: RetryPredicate::Custom("nope".to_string()),
                    ..RetryPolicy::default()
                }),
                ..Aegis::default()
            },
        );

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("an unregistered Custom retry predicate must fail validation");
        match err {
            EngineError::UnregisteredRetryPredicate { names } => {
                assert_eq!(names, vec!["nope".to_string()]);
            }
            other => panic!("expected UnregisteredRetryPredicate, got {other:?}"),
        }
    }

    #[test]
    fn unregistered_custom_error_handler_fails_validation() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));
        graph.set_aegis(
            NodeId::new("a"),
            Aegis {
                on_error: Some(ErrorHandlerSpec::Custom("nope".to_string())),
                ..Aegis::default()
            },
        );

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("an unregistered Custom error handler must fail validation");
        match err {
            EngineError::UnregisteredErrorHandler { names } => {
                assert_eq!(names, vec!["nope".to_string()]);
            }
            other => panic!("expected UnregisteredErrorHandler, got {other:?}"),
        }
    }

    #[test]
    fn validation_lists_every_unregistered_name_not_just_the_first() {
        // Three unregistered `RetryPredicate::Custom` names reachable from
        // three nodes: two via their own `set_aegis` override, one via
        // `default_aegis` (a node's own entry always wins wholesale, D-10,
        // so a node with its own override never sees the default). A single
        // node can carry only ONE `retry_on` value, so three DISTINCT
        // names within the SAME category necessarily spans more than two
        // resolved-Aegis sources -- this is that structurally-minimal case.
        let schema = one_field_schema();
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        let a = NodeId::new("a");
        let b = NodeId::new("b");
        let c = NodeId::new("c");
        graph.add_node(a.clone(), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(b.clone(), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(c.clone(), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(a.clone());
        graph.add_entry(b.clone());
        graph.add_entry(c.clone());
        graph.set_aegis(
            a,
            Aegis {
                retry: Some(RetryPolicy {
                    retry_on: RetryPredicate::Custom("nope-a".to_string()),
                    ..RetryPolicy::default()
                }),
                ..Aegis::default()
            },
        );
        graph.set_aegis(
            b,
            Aegis {
                retry: Some(RetryPolicy {
                    retry_on: RetryPredicate::Custom("nope-b".to_string()),
                    ..RetryPolicy::default()
                }),
                ..Aegis::default()
            },
        );
        // `c` has no own override, so it resolves through `default_aegis`.
        let _ = &c;
        graph.with_default_aegis(Aegis {
            retry: Some(RetryPolicy {
                retry_on: RetryPredicate::Custom("nope-c".to_string()),
                ..RetryPolicy::default()
            }),
            ..Aegis::default()
        });

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("three unregistered retry predicate names must fail validation");
        match err {
            EngineError::UnregisteredRetryPredicate { names } => {
                assert_eq!(
                    names,
                    vec![
                        "nope-a".to_string(),
                        "nope-b".to_string(),
                        "nope-c".to_string(),
                    ],
                    "all three unregistered names must appear in the ONE returned error, not \
                     just the first encountered"
                );
            }
            other => panic!("expected UnregisteredRetryPredicate, got {other:?}"),
        }
    }

    #[test]
    fn registered_custom_names_validate_cleanly() {
        struct AlwaysAllow;
        #[async_trait::async_trait]
        impl crate::retry_predicate::RetryPredicateEvaluator for AlwaysAllow {
            async fn allows(
                &self,
                _err: &paladin_core::platform::container::node_error::NodeError,
                _attempt: u32,
            ) -> Result<bool, crate::retry_predicate::RetryPredicateError> {
                Ok(true)
            }
        }
        struct NoopHandler;
        #[async_trait::async_trait]
        impl crate::error_handler::ErrorHandler for NoopHandler {
            async fn handle(
                &self,
                _err: &paladin_core::platform::container::node_error::NodeError,
                _state: &Battlefield,
            ) -> Result<
                paladin_core::platform::container::directive::Directive,
                paladin_core::platform::container::node_error::NodeError,
            > {
                Ok(paladin_core::platform::container::battlefield::StateDelta::new().into())
            }
        }

        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));
        graph.set_aegis(
            NodeId::new("a"),
            Aegis {
                retry: Some(RetryPolicy {
                    retry_on: RetryPredicate::Custom("my_retry".to_string()),
                    ..RetryPolicy::default()
                }),
                on_error: Some(ErrorHandlerSpec::Custom("my_handler".to_string())),
                ..Aegis::default()
            },
        );

        let mut registries = EngineRegistries::default();
        registries
            .retry_predicates
            .register("my_retry", StdArc::new(AlwaysAllow));
        registries
            .error_handlers
            .register("my_handler", StdArc::new(NoopHandler));

        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &registries)
                .is_ok(),
            "a graph whose Custom retry predicate and error handler are both registered on the \
             engine must validate cleanly"
        );
    }

    #[test]
    fn aegis_on_undeclared_node_is_a_validation_error() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));
        graph.set_aegis(NodeId::new("ghost-1"), Aegis::default());
        graph.set_aegis(NodeId::new("ghost-2"), Aegis::default());

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("Aegis set on undeclared nodes must fail validation");
        match err {
            EngineError::AegisOnUndeclaredNode { nodes, .. } => {
                assert_eq!(
                    nodes,
                    vec![NodeId::new("ghost-1"), NodeId::new("ghost-2")],
                    "every undeclared node must be named, not just the first"
                );
            }
            other => panic!("expected AegisOnUndeclaredNode, got {other:?}"),
        }
    }

    #[test]
    fn battalion_node_rejects_retry_and_cache_but_accepts_timeout_and_on_error() {
        let sub = NodeId::new("sub");

        // retry is rejected.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            sub.clone(),
            NodeSpec::battalion(Arc::new(trivial_graph()), StateMap::new()),
        );
        graph.add_entry(sub.clone());
        graph.set_aegis(
            sub.clone(),
            Aegis {
                retry: Some(RetryPolicy::default()),
                ..Aegis::default()
            },
        );
        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("retry on a Battalion node must fail validation");
        assert!(
            matches!(err, EngineError::AegisUnsupportedForNodeKind { .. }),
            "got {err:?}"
        );

        // cache is rejected.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            sub.clone(),
            NodeSpec::battalion(Arc::new(trivial_graph()), StateMap::new()),
        );
        graph.add_entry(sub.clone());
        graph.set_aegis(
            sub.clone(),
            Aegis {
                cache: Some(CachePolicy {
                    ttl: Duration::from_secs(1),
                    key: CacheKeySpec::Default,
                }),
                ..Aegis::default()
            },
        );
        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("cache on a Battalion node must fail validation");
        assert!(
            matches!(err, EngineError::AegisUnsupportedForNodeKind { .. }),
            "got {err:?}"
        );

        // timeout and on_error are accepted.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(
            sub.clone(),
            NodeSpec::battalion(Arc::new(trivial_graph()), StateMap::new()),
        );
        graph.add_entry(sub.clone());
        graph.set_aegis(
            sub,
            Aegis {
                timeout: Some(TimeoutPolicy {
                    run_timeout: Some(Duration::from_secs(30)),
                    idle_timeout: None,
                }),
                on_error: Some(ErrorHandlerSpec::Absorb {
                    fallback_delta: paladin_core::platform::container::battlefield::StateDelta::new(
                    ),
                }),
                ..Aegis::default()
            },
        );
        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok(),
            "timeout and on_error must be accepted on a Battalion node"
        );
    }

    #[test]
    fn gate_node_rejects_any_aegis() {
        let schema =
            BattlefieldSchema::new(vec![field_with_default("result", serde_json::json!(true))]);
        let mut graph = WarGraph::new(schema, EngineLimits::default());
        let gate_id = NodeId::new("gate");
        graph.add_node(
            gate_id.clone(),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("go?")),
                Some(FieldName::new("result").unwrap()),
            ),
        );
        graph.add_entry(gate_id.clone());
        graph.set_aegis(
            gate_id,
            Aegis {
                timeout: Some(TimeoutPolicy {
                    run_timeout: Some(Duration::from_secs(5)),
                    idle_timeout: None,
                }),
                ..Aegis::default()
            },
        );

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("any Aegis on a Gate node must fail validation");
        assert!(
            matches!(err, EngineError::AegisUnsupportedForNodeKind { .. }),
            "got {err:?}"
        );
    }

    #[test]
    fn retry_policy_with_zero_attempts_fails_validation() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));
        graph.set_aegis(
            NodeId::new("a"),
            Aegis {
                retry: Some(RetryPolicy {
                    max_attempts: 0,
                    ..RetryPolicy::default()
                }),
                ..Aegis::default()
            },
        );

        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("RetryPolicy.max_attempts == 0 must fail validation");
        match err {
            EngineError::RetryPolicyInvalid { node, .. } => {
                assert_eq!(node, NodeId::new("a"));
            }
            other => panic!("expected RetryPolicyInvalid, got {other:?}"),
        }
    }

    #[test]
    fn timeout_policy_with_zero_duration_fails_validation() {
        // A zero `run_timeout` fails.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));
        graph.set_aegis(
            NodeId::new("a"),
            Aegis {
                timeout: Some(TimeoutPolicy {
                    run_timeout: Some(Duration::ZERO),
                    idle_timeout: None,
                }),
                ..Aegis::default()
            },
        );
        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("a zero run_timeout must fail validation");
        assert!(
            matches!(err, EngineError::TimeoutPolicyInvalid { .. }),
            "got {err:?}"
        );

        // A zero `idle_timeout` fails.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));
        graph.set_aegis(
            NodeId::new("a"),
            Aegis {
                timeout: Some(TimeoutPolicy {
                    run_timeout: None,
                    idle_timeout: Some(Duration::ZERO),
                }),
                ..Aegis::default()
            },
        );
        let err = graph
            .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
            .expect_err("a zero idle_timeout must fail validation");
        assert!(
            matches!(err, EngineError::TimeoutPolicyInvalid { .. }),
            "got {err:?}"
        );

        // `TimeoutPolicy { run_timeout: None, idle_timeout: None }` is a
        // valid no-op.
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("a"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_entry(NodeId::new("a"));
        graph.set_aegis(
            NodeId::new("a"),
            Aegis {
                timeout: Some(TimeoutPolicy {
                    run_timeout: None,
                    idle_timeout: None,
                }),
                ..Aegis::default()
            },
        );
        assert!(
            graph
                .validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
                .is_ok(),
            "TimeoutPolicy with both fields None must be a valid no-op"
        );
    }

    #[test]
    fn child_battalion_inherits_parent_registries() {
        struct NoopHandler;
        #[async_trait::async_trait]
        impl crate::error_handler::ErrorHandler for NoopHandler {
            async fn handle(
                &self,
                _err: &paladin_core::platform::container::node_error::NodeError,
                _state: &Battlefield,
            ) -> Result<
                paladin_core::platform::container::directive::Directive,
                paladin_core::platform::container::node_error::NodeError,
            > {
                Ok(paladin_core::platform::container::battlefield::StateDelta::new().into())
            }
        }

        let mut child = trivial_graph();
        child.set_aegis(
            NodeId::new("only"),
            Aegis {
                on_error: Some(ErrorHandlerSpec::Custom("compensate".to_string())),
                ..Aegis::default()
            },
        );

        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        let sub = NodeId::new("sub");
        parent.add_node(
            sub.clone(),
            NodeSpec::battalion(Arc::new(child), StateMap::new()),
        );
        parent.add_entry(sub);

        let mut registries = EngineRegistries::default();
        registries
            .error_handlers
            .register("compensate", StdArc::new(NoopHandler));

        assert!(
            parent
                .validate(&CustomDispatchResolver::new(), &registries)
                .is_ok(),
            "a Custom handler registered on the parent's registries must resolve inside a \
             child Battalion graph with no re-registration"
        );
    }

    // --- Plan 25-10 Task 1: Route / Absorb validation clauses and
    // Route-target eligibility seeding (D-21, FT-FR-11, FT-FR-12) --------

    /// A two-field schema for the handler-wiring tests: `result`
    /// (`LastWrite`, the ordinary output field a `Route.error_field` may
    /// legally target) and `total` (`Sum`, the one dispatch a serialized
    /// error object can never be written under).
    fn handler_schema() -> BattlefieldSchema {
        BattlefieldSchema::new(vec![
            FieldSpec::new(
                FieldName::new("result").unwrap(),
                DispatchRule::LastWrite,
                None,
                false,
            ),
            FieldSpec::new(
                FieldName::new("total").unwrap(),
                DispatchRule::Sum,
                Some(serde_json::json!(0)),
                false,
            ),
        ])
    }

    fn route_aegis(to: &str, error_field: &str) -> Aegis {
        Aegis {
            on_error: Some(ErrorHandlerSpec::Route {
                to: NodeId::new(to),
                error_field: FieldName::new(error_field).unwrap(),
            }),
            ..Aegis::default()
        }
    }

    fn absorb_aegis(fields: &[&str]) -> Aegis {
        let mut delta = paladin_core::platform::container::battlefield::StateDelta::new();
        for name in fields {
            delta.set_raw(
                FieldName::new(*name).unwrap(),
                serde_json::json!("fallback"),
            );
        }
        Aegis {
            on_error: Some(ErrorHandlerSpec::Absorb {
                fallback_delta: delta,
            }),
            ..Aegis::default()
        }
    }

    /// `book` (entry) with a static edge to `cancel`, so `cancel` is
    /// reachable regardless of any Route seeding -- the error_field /
    /// target-kind tests below isolate ONE fault each.
    fn book_cancel_graph() -> WarGraph {
        let mut graph = WarGraph::new(handler_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("book"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("cancel"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_edge(EdgeSpec {
            from: NodeId::new("book"),
            to: NodeId::new("cancel"),
            condition: None,
        });
        graph.add_entry(NodeId::new("book"));
        graph
    }

    fn validate_default(graph: &WarGraph) -> Result<(), EngineError> {
        graph.validate(&CustomDispatchResolver::new(), &EngineRegistries::default())
    }

    #[test]
    fn route_error_field_must_be_declared_in_the_schema() {
        let mut graph = book_cancel_graph();
        graph.set_aegis(NodeId::new("book"), route_aegis("cancel", "nope"));

        let err = validate_default(&graph)
            .expect_err("a Route error_field absent from the schema must fail validation");
        match err {
            EngineError::RouteErrorFieldUndeclared { offenders, reason } => {
                assert_eq!(offenders.len(), 1, "exactly one offender: {offenders:?}");
                assert!(
                    offenders[0].contains("book"),
                    "names the node: {offenders:?}"
                );
                assert!(
                    offenders[0].contains("nope"),
                    "names the field: {offenders:?}"
                );
                assert!(
                    reason.contains("nope"),
                    "the reason names the field: {reason}"
                );
            }
            other => panic!("expected RouteErrorFieldUndeclared, got {other:?}"),
        }
    }

    #[test]
    fn route_error_field_must_not_use_sum_dispatch() {
        let mut graph = book_cancel_graph();
        graph.set_aegis(NodeId::new("book"), route_aegis("cancel", "total"));

        let err = validate_default(&graph)
            .expect_err("a Route error_field declared with DispatchRule::Sum must fail validation");
        match err {
            EngineError::RouteErrorFieldDispatchInvalid { offenders, reason } => {
                assert_eq!(offenders.len(), 1, "exactly one offender: {offenders:?}");
                assert!(
                    offenders[0].contains("total"),
                    "names the field: {offenders:?}"
                );
                let text = format!("{reason} {}", offenders.join(" "));
                assert!(
                    text.contains("summed") || text.contains("Sum"),
                    "the message must explain that a serialized error object cannot be \
                     summed, not merely report rejection: {text}"
                );
            }
            other => panic!("expected RouteErrorFieldDispatchInvalid, got {other:?}"),
        }
    }

    #[test]
    fn route_target_must_be_a_declared_node() {
        let mut graph = book_cancel_graph();
        graph.set_aegis(NodeId::new("book"), route_aegis("ghost", "result"));

        let err = validate_default(&graph)
            .expect_err("a Route target that is not a declared node must fail validation");
        match err {
            EngineError::RouteTargetUnknown { offenders, reason } => {
                assert_eq!(offenders.len(), 1, "exactly one offender: {offenders:?}");
                assert!(
                    offenders[0].contains("ghost"),
                    "names the target: {offenders:?}"
                );
                assert!(
                    reason.contains("ghost"),
                    "the reason names the target: {reason}"
                );
            }
            other => panic!("expected RouteTargetUnknown, got {other:?}"),
        }
    }

    #[test]
    fn route_target_must_not_be_a_worker_template() {
        let mut graph = book_cancel_graph();
        graph.add_worker_template(
            NodeId::new("worker"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.set_aegis(NodeId::new("book"), route_aegis("worker", "result"));

        let err = validate_default(&graph)
            .expect_err("a Route target that is a worker template must fail validation");
        match err {
            EngineError::RouteTargetIsWorkerTemplate { offenders, reason } => {
                assert_eq!(offenders.len(), 1, "exactly one offender: {offenders:?}");
                assert!(
                    offenders[0].contains("worker"),
                    "names the target: {offenders:?}"
                );
                assert!(
                    reason.contains("aggregator"),
                    "the message names the alternative (route at the aggregator): {reason}"
                );
            }
            other => panic!("expected RouteTargetIsWorkerTemplate, got {other:?}"),
        }
    }

    #[test]
    fn a_route_target_reachable_only_by_routing_is_not_stranded() {
        // `recovery` has NO static incoming edge and is never marked with
        // `mark_dynamic_target`: it is named ONLY by `book`'s Route. D-21:
        // the Route target joins the eligibility worklist through
        // `validate_eligible_set`'s documented insertion point, so this
        // validates cleanly with no extra marker call.
        let mut graph = WarGraph::new(handler_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("book"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("recovery"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_entry(NodeId::new("book"));
        graph.set_aegis(NodeId::new("book"), route_aegis("recovery", "result"));
        assert!(
            !graph.is_dynamic_target(&NodeId::new("recovery")),
            "the test must not rely on mark_dynamic_target"
        );

        assert!(
            validate_default(&graph).is_ok(),
            "a recovery node reachable only by routing must validate without \
             mark_dynamic_target: {:?}",
            validate_default(&graph)
        );

        // And the same shape WITHOUT the Route is still the stranded-node
        // rejection -- proving the Route seeding is what made it eligible.
        let mut stranded = WarGraph::new(handler_schema(), EngineLimits::default());
        stranded.add_node(
            NodeId::new("book"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        stranded.add_node(
            NodeId::new("recovery"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        stranded.add_entry(NodeId::new("book"));
        assert!(matches!(
            validate_default(&stranded),
            Err(EngineError::UnreachableNode { .. })
        ));
    }

    #[test]
    fn a_route_target_reached_late_has_its_own_edges_expanded() {
        // Fixed-point, not single-pass: `recovery` is reachable only by
        // routing, and `after_recovery` only by a static edge FROM
        // `recovery` -- so `after_recovery` is eligible only if the Route
        // target's own outgoing edges are re-expanded once it is admitted.
        let mut graph = WarGraph::new(handler_schema(), EngineLimits::default());
        for id in ["book", "recovery", "after_recovery"] {
            graph.add_node(NodeId::new(id), NodeSpec::Function(StdArc::new(NoopNode)));
        }
        graph.add_edge(EdgeSpec {
            from: NodeId::new("recovery"),
            to: NodeId::new("after_recovery"),
            condition: None,
        });
        graph.add_entry(NodeId::new("book"));
        graph.set_aegis(NodeId::new("book"), route_aegis("recovery", "result"));

        assert!(
            validate_default(&graph).is_ok(),
            "{:?}",
            validate_default(&graph)
        );
    }

    #[test]
    fn absorb_fallback_delta_is_validated_against_the_schema() {
        let mut graph = book_cancel_graph();
        graph.set_aegis(NodeId::new("book"), absorb_aegis(&["nope"]));

        let err = validate_default(&graph).expect_err(
            "an Absorb fallback_delta writing an undeclared field must fail validation",
        );
        match err {
            EngineError::AbsorbDeltaSchemaInvalid { offenders, reason } => {
                assert_eq!(offenders.len(), 1, "exactly one offender: {offenders:?}");
                assert!(
                    offenders[0].contains("book"),
                    "names the node: {offenders:?}"
                );
                assert!(
                    offenders[0].contains("nope"),
                    "names the field: {offenders:?}"
                );
                assert!(
                    reason.contains("nope"),
                    "the reason names the field: {reason}"
                );
            }
            other => panic!("expected AbsorbDeltaSchemaInvalid, got {other:?}"),
        }
    }

    #[test]
    fn absorb_with_an_empty_fallback_delta_validates() {
        let mut graph = book_cancel_graph();
        graph.set_aegis(NodeId::new("book"), absorb_aegis(&[]));
        assert!(
            validate_default(&graph).is_ok(),
            "{:?}",
            validate_default(&graph)
        );

        // A delta writing only DECLARED fields is equally legal.
        let mut declared = book_cancel_graph();
        declared.set_aegis(NodeId::new("book"), absorb_aegis(&["result"]));
        assert!(
            validate_default(&declared).is_ok(),
            "{:?}",
            validate_default(&declared)
        );
    }

    #[test]
    fn every_handler_validation_error_lists_all_offenders() {
        // One graph per fault class, each carrying TWO offenders, proving
        // every clause aggregates rather than failing on the first; then
        // one graph carrying all three classes at once, proving exactly one
        // error (the shallowest class) is returned and that it still lists
        // every offender OF ITS OWN CLASS.
        fn six_entries() -> WarGraph {
            let mut graph = WarGraph::new(handler_schema(), EngineLimits::default());
            for id in ["a", "b", "c", "d", "e", "f"] {
                graph.add_node(NodeId::new(id), NodeSpec::Function(StdArc::new(NoopNode)));
                graph.add_entry(NodeId::new(id));
            }
            graph
        }

        // Class 1: RouteTargetUnknown, two offenders.
        let mut unknown = six_entries();
        unknown.set_aegis(NodeId::new("a"), route_aegis("ghost-a", "result"));
        unknown.set_aegis(NodeId::new("b"), route_aegis("ghost-b", "result"));
        match validate_default(&unknown) {
            Err(EngineError::RouteTargetUnknown { offenders, .. }) => {
                assert_eq!(offenders.len(), 2, "{offenders:?}");
                assert!(offenders.iter().any(|o| o.contains("ghost-a")));
                assert!(offenders.iter().any(|o| o.contains("ghost-b")));
            }
            other => panic!("expected RouteTargetUnknown, got {other:?}"),
        }

        // Class 2: RouteErrorFieldUndeclared, two offenders.
        let mut undeclared = six_entries();
        undeclared.set_aegis(NodeId::new("c"), route_aegis("a", "nope-c"));
        undeclared.set_aegis(NodeId::new("d"), route_aegis("a", "nope-d"));
        match validate_default(&undeclared) {
            Err(EngineError::RouteErrorFieldUndeclared { offenders, .. }) => {
                assert_eq!(offenders.len(), 2, "{offenders:?}");
                assert!(offenders.iter().any(|o| o.contains("nope-c")));
                assert!(offenders.iter().any(|o| o.contains("nope-d")));
            }
            other => panic!("expected RouteErrorFieldUndeclared, got {other:?}"),
        }

        // Class 3: AbsorbDeltaSchemaInvalid, two offenders.
        let mut absorb = six_entries();
        absorb.set_aegis(NodeId::new("e"), absorb_aegis(&["nope-e"]));
        absorb.set_aegis(NodeId::new("f"), absorb_aegis(&["nope-f"]));
        match validate_default(&absorb) {
            Err(EngineError::AbsorbDeltaSchemaInvalid { offenders, .. }) => {
                assert_eq!(offenders.len(), 2, "{offenders:?}");
                assert!(offenders.iter().any(|o| o.contains("nope-e")));
                assert!(offenders.iter().any(|o| o.contains("nope-f")));
            }
            other => panic!("expected AbsorbDeltaSchemaInvalid, got {other:?}"),
        }

        // All three classes at once: ONE error, the shallowest class
        // (an undeclared target is structural, like `UnknownNode`), still
        // listing both of its own offenders.
        let mut combined = six_entries();
        combined.set_aegis(NodeId::new("a"), route_aegis("ghost-a", "result"));
        combined.set_aegis(NodeId::new("b"), route_aegis("ghost-b", "result"));
        combined.set_aegis(NodeId::new("c"), route_aegis("a", "nope-c"));
        combined.set_aegis(NodeId::new("e"), absorb_aegis(&["nope-e"]));
        match validate_default(&combined) {
            Err(EngineError::RouteTargetUnknown { offenders, .. }) => {
                assert_eq!(offenders.len(), 2, "{offenders:?}");
            }
            other => panic!("expected RouteTargetUnknown first, got {other:?}"),
        }
    }

    // --- Plan 25-11 Task 1: worker-template handler restrictions (D-22) --

    /// `planner` (entry) -> `cancel`, plus `worker`, a worker template
    /// carrying `aegis`. Whether the planner ever musters is irrelevant to
    /// validation: the restriction is on the template's RESOLVED handler,
    /// checked before any node runs.
    fn worker_template_graph(aegis: Aegis) -> WarGraph {
        let mut graph = WarGraph::new(handler_schema(), EngineLimits::default());
        graph.add_node(
            NodeId::new("planner"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_node(
            NodeId::new("cancel"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.add_edge(EdgeSpec {
            from: NodeId::new("planner"),
            to: NodeId::new("cancel"),
            condition: None,
        });
        graph.add_worker_template(
            NodeId::new("worker"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.set_aegis(NodeId::new("worker"), aegis);
        graph.add_entry(NodeId::new("planner"));
        graph
    }

    /// D-22: a `Route` ON a worker template is rejected at validation with a
    /// typed error whose message names the alternative -- handle the failure
    /// at the aggregator -- because aggregation semantics for a routed task
    /// are undefined and the case is rejected, not guessed.
    #[test]
    fn route_on_a_worker_template_is_rejected_at_validation() {
        // The target itself is a perfectly legal ordinary node: the fault is
        // WHERE the Route sits, not where it points.
        let graph = worker_template_graph(route_aegis("cancel", "result"));

        let err = validate_default(&graph)
            .expect_err("a Route on a worker template must fail validation");
        match err {
            EngineError::HandlerNotAllowedOnWorkerTemplate { offenders, reason } => {
                assert_eq!(offenders.len(), 1, "exactly one offender: {offenders:?}");
                assert!(
                    offenders[0].contains("worker"),
                    "names the template: {offenders:?}"
                );
                assert!(
                    reason.contains("aggregator"),
                    "the message names the alternative (handle it at the aggregator): {reason}"
                );
                assert!(
                    reason.contains("undefined") || reason.contains("deferred"),
                    "the message says WHY (aggregation semantics for a routed task are \
                     undefined / routing out of one task is deferred), not merely that the \
                     Route is rejected: {reason}"
                );
            }
            other => panic!("expected HandlerNotAllowedOnWorkerTemplate, got {other:?}"),
        }
    }

    /// D-22: `Absorb` on a worker template validates -- its fallback delta
    /// becomes that task's contribution to the aggregation.
    #[test]
    fn absorb_on_a_worker_template_validates() {
        let graph = worker_template_graph(absorb_aegis(&["result"]));
        validate_default(&graph).expect("Absorb on a worker template is permitted");
    }

    /// D-22: `Custom` on a worker template validates, because whether the
    /// handler is delta-only is only knowable when it runs (enforced at
    /// dispatch as `EngineError::MusterHandlerMustBeDeltaOnly`).
    #[test]
    fn custom_on_a_worker_template_validates() {
        struct NoopHandler;
        #[async_trait::async_trait]
        impl crate::error_handler::ErrorHandler for NoopHandler {
            async fn handle(
                &self,
                _err: &paladin_core::platform::container::node_error::NodeError,
                _state: &Battlefield,
            ) -> Result<
                paladin_core::platform::container::directive::Directive,
                paladin_core::platform::container::node_error::NodeError,
            > {
                Ok(paladin_core::platform::container::battlefield::StateDelta::new().into())
            }
        }
        let graph = worker_template_graph(Aegis {
            on_error: Some(ErrorHandlerSpec::Custom("compensate".to_string())),
            ..Aegis::default()
        });
        let mut registries = EngineRegistries::default();
        registries
            .error_handlers
            .register("compensate", StdArc::new(NoopHandler));
        graph
            .validate(&CustomDispatchResolver::new(), &registries)
            .expect("Custom on a worker template is permitted at validation");
    }

    /// D-22: the template restriction lists EVERY offending template, and a
    /// `Route` whose target is ALSO a worker template still reports the
    /// template-placement fault first (it is the shallower class: the
    /// handler cannot sit there at all, whatever it points at).
    #[test]
    fn every_worker_template_route_offender_is_listed() {
        let mut graph = worker_template_graph(route_aegis("cancel", "result"));
        graph.add_worker_template(
            NodeId::new("worker2"),
            NodeSpec::Function(StdArc::new(NoopNode)),
        );
        graph.set_aegis(NodeId::new("worker2"), route_aegis("worker", "result"));

        match validate_default(&graph) {
            Err(EngineError::HandlerNotAllowedOnWorkerTemplate { offenders, .. }) => {
                assert_eq!(offenders.len(), 2, "{offenders:?}");
                assert!(offenders.iter().any(|o| o.starts_with("worker:")));
                assert!(offenders.iter().any(|o| o.starts_with("worker2:")));
            }
            other => panic!("expected HandlerNotAllowedOnWorkerTemplate, got {other:?}"),
        }
    }

    // --- MODEL-04 (D-09): node-model enumeration for workflow admission.

    fn paladin_node(name: &str, model: &str) -> NodeSpec {
        NodeSpec::paladin(
            make_fixture_paladin(name, "prompt", model),
            InputMapping::new("prompt"),
            FieldName::new("result").unwrap(),
        )
    }

    #[test]
    fn node_models_lists_each_paladin_model_once_in_order() {
        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("c"), paladin_node("c", "gpt-4o-mini"));
        graph.add_node(NodeId::new("a"), paladin_node("a", "claude-sonnet"));
        graph.add_node(NodeId::new("b"), paladin_node("b", "gpt-4o-mini"));
        graph.add_node(NodeId::new("d"), paladin_node("d", "gpt-3.5-turbo"));

        let models: Vec<&str> = graph.node_models().into_iter().collect();
        assert_eq!(models, ["claude-sonnet", "gpt-3.5-turbo", "gpt-4o-mini"]);
    }

    #[test]
    fn node_models_recurses_into_nested_battalion_subgraphs() {
        let mut grandchild = WarGraph::new(one_field_schema(), EngineLimits::default());
        grandchild.add_node(NodeId::new("g"), paladin_node("g", "deep-model"));
        let mut child = WarGraph::new(one_field_schema(), EngineLimits::default());
        child.add_node(NodeId::new("c"), paladin_node("c", "child-model"));
        child.add_node(
            NodeId::new("sub"),
            NodeSpec::battalion(StdArc::new(grandchild), StateMap::new()),
        );
        let mut parent = WarGraph::new(one_field_schema(), EngineLimits::default());
        parent.add_node(NodeId::new("p"), paladin_node("p", "parent-model"));
        parent.add_node(
            NodeId::new("sub"),
            NodeSpec::battalion(StdArc::new(child), StateMap::new()),
        );

        let models: Vec<&str> = parent.node_models().into_iter().collect();
        assert_eq!(models, ["child-model", "deep-model", "parent-model"]);
    }

    #[test]
    fn node_models_skips_function_and_gate_nodes() {
        use paladin_core::platform::container::parley::ParleyKind;

        let mut graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        graph.add_node(NodeId::new("f"), NodeSpec::Function(StdArc::new(NoopNode)));
        graph.add_node(
            NodeId::new("g"),
            NodeSpec::gate(
                GateRequestTemplate::new(ParleyKind::Approval, InputMapping::new("ok?")),
                Some(FieldName::new("result").unwrap()),
            ),
        );
        assert!(graph.node_models().is_empty());

        graph.add_node(NodeId::new("p"), paladin_node("p", "gpt-4o-mini"));
        let models: Vec<&str> = graph.node_models().into_iter().collect();
        assert_eq!(models, ["gpt-4o-mini"]);
    }

    #[test]
    fn an_empty_graph_names_no_model() {
        let graph = WarGraph::new(one_field_schema(), EngineLimits::default());
        assert!(graph.node_models().is_empty());
    }
}
