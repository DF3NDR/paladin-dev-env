//! Assistant resolver seam (D-33's predecessor, scoped to this tracer
//! slice): resolves an assistant reference to a runnable engine artifact
//! without [`super::submission::RunSubmissionService`](crate::application::services::run::submission::RunSubmissionService) or the web layer
//! needing to know how resolution works.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use async_trait::async_trait;
use thiserror::Error;

use paladin_battalion::engine::WarGraph;
use paladin_core::platform::container::assistant::AssistantSource;
use paladin_core::platform::container::paladin::Paladin;
use paladin_core::platform::container::run::AssistantRef;
use paladin_core::platform::container::user::UserRole;

/// What an assistant resolves to.
///
/// Only `Workflow` is exercised by this plan's tracer; `Agent` is declared
/// now so plan 27-12's stored-assistant resolver does not need a breaking
/// change to this enum (D-28).
#[derive(Clone)]
pub enum Runnable {
    /// A `WarGraph` this run drives through `WarEngine::start`/`resume`.
    Workflow(Arc<WarGraph>),
    /// A single Paladin agent.
    Agent(Arc<Paladin>),
}

// `WarGraph` (`paladin-battalion`) does not implement `Debug`, so this is
// hand-written rather than derived -- deliberately shallow (never prints
// graph/agent internals) since a `Runnable` may end up in a log line.
impl std::fmt::Debug for Runnable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Runnable::Workflow(_) => f.write_str("Runnable::Workflow(..)"),
            Runnable::Agent(_) => f.write_str("Runnable::Agent(..)"),
        }
    }
}

/// The result of resolving an assistant reference.
#[derive(Clone)]
pub struct ResolvedAssistant {
    /// The concrete, frozen assistant reference (`assistant_id` + version).
    pub reference: AssistantRef,
    /// What to run.
    pub runnable: Runnable,
    /// Roles permitted to invoke this assistant; empty means any
    /// authenticated caller (D-46).
    pub allowed_roles: Vec<UserRole>,
    /// Whether this resolution came from the stored assistant repository or
    /// the code registry (D-30, D-32) -- `RunSubmissionService::submit`
    /// routes a `version: None` submission through
    /// `RunRepositoryPort::insert_with_latest` only when this is
    /// [`AssistantSource::Stored`]; a code-registered assistant is always
    /// frozen at version 1 by [`CodeWorkflowResolver`] itself, so a plain
    /// `insert` is correct and `insert_with_latest` would only fail with
    /// `UnknownAssistant` (no `assistants` row for a code id).
    pub source: AssistantSource,
}

impl std::fmt::Debug for ResolvedAssistant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResolvedAssistant")
            .field("reference", &self.reference)
            .field("runnable", &self.runnable)
            .field("allowed_roles", &self.allowed_roles)
            .field("source", &self.source)
            .finish()
    }
}

/// Errors returned by [`AssistantResolver::resolve`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ResolveError {
    /// No assistant is registered under this id.
    #[error("unknown assistant: {assistant_id}")]
    UnknownAssistant {
        /// The requested assistant id.
        assistant_id: String,
    },
    /// The assistant exists, but not at the requested version.
    #[error("unknown version {version} for assistant {assistant_id}")]
    UnknownVersion {
        /// The requested assistant id.
        assistant_id: String,
        /// The requested (unknown) version.
        version: u32,
    },
}

/// The seam every assistant source plugs into: code-registered today
/// ([`CodeWorkflowResolver`]), a stored, database-backed implementation
/// plus a `ChainedResolver` behind this SAME trait in plan 27-12.
#[async_trait]
pub trait AssistantResolver: Send + Sync {
    /// Resolve `assistant_id` (at `version`, or `latest` when `None`) to a
    /// runnable artifact.
    async fn resolve(
        &self,
        assistant_id: &str,
        version: Option<u32>,
    ) -> Result<ResolvedAssistant, ResolveError>;

    /// The model ids named by the Paladin nodes of every code-registered workflow graph this
    /// resolver holds, keyed by assistant id, each set sorted and de-duplicated (D-20).
    ///
    /// The boot pricing check reads this to refuse a deployment whose code-registered graph
    /// names a model with no `treasurer.pricing` row while an allowance is configured (D-10).
    /// Stored assistants are NOT listed here: boot reads them from the assistant repository
    /// instead, and their unpriced models are reported, never refused (D-12). The default is an
    /// empty map, so a resolver that holds no code graphs need not implement it; the shipped
    /// server registers no code graphs (ADR-0039), so its boot reads an empty map.
    fn workflow_node_models(&self) -> BTreeMap<String, BTreeSet<String>> {
        BTreeMap::new()
    }
}

/// This slice's only [`AssistantResolver`] implementation: a `HashMap` of
/// code-registered [`WarGraph`]s, version fixed at `1` (D-32).
#[derive(Clone, Default)]
pub struct CodeWorkflowResolver {
    graphs: HashMap<String, Arc<WarGraph>>,
}

impl CodeWorkflowResolver {
    /// Construct an empty resolver.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a workflow graph under `assistant_id` (always resolved at
    /// version `1`).
    pub fn register(mut self, assistant_id: impl Into<String>, graph: Arc<WarGraph>) -> Self {
        self.graphs.insert(assistant_id.into(), graph);
        self
    }
}

#[async_trait]
impl AssistantResolver for CodeWorkflowResolver {
    fn workflow_node_models(&self) -> BTreeMap<String, BTreeSet<String>> {
        self.graphs
            .iter()
            .map(|(id, graph)| {
                (
                    id.clone(),
                    graph.node_models().into_iter().map(str::to_owned).collect(),
                )
            })
            .collect()
    }

    async fn resolve(
        &self,
        assistant_id: &str,
        version: Option<u32>,
    ) -> Result<ResolvedAssistant, ResolveError> {
        if let Some(v) = version
            && v != 1
        {
            return Err(ResolveError::UnknownVersion {
                assistant_id: assistant_id.to_string(),
                version: v,
            });
        }
        let graph = self.graphs.get(assistant_id).cloned().ok_or_else(|| {
            ResolveError::UnknownAssistant {
                assistant_id: assistant_id.to_string(),
            }
        })?;
        Ok(ResolvedAssistant {
            reference: AssistantRef {
                assistant_id: assistant_id.to_string(),
                version: 1,
            },
            runnable: Runnable::Workflow(graph),
            allowed_roles: Vec::new(),
            source: AssistantSource::Code,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use paladin_battalion::engine::EngineLimits;
    use paladin_core::platform::container::battlefield::BattlefieldSchema;

    fn empty_graph() -> Arc<WarGraph> {
        Arc::new(WarGraph::new(
            BattlefieldSchema::new(vec![]),
            EngineLimits::default(),
        ))
    }

    #[tokio::test]
    async fn resolve_returns_registered_graph_at_version_one() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let resolved = resolver.resolve("wf1", None).await.unwrap();
        assert_eq!(resolved.reference.assistant_id, "wf1");
        assert_eq!(resolved.reference.version, 1);
        assert!(matches!(resolved.runnable, Runnable::Workflow(_)));
        assert_eq!(resolved.source, AssistantSource::Code);
    }

    #[tokio::test]
    async fn resolve_explicit_version_one_succeeds() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let resolved = resolver.resolve("wf1", Some(1)).await.unwrap();
        assert_eq!(resolved.reference.version, 1);
    }

    #[tokio::test]
    async fn resolve_unknown_assistant_errors() {
        let resolver = CodeWorkflowResolver::new();
        let err = resolver.resolve("nope", None).await.unwrap_err();
        assert!(matches!(err, ResolveError::UnknownAssistant { .. }));
    }

    #[tokio::test]
    async fn resolve_unknown_version_errors() {
        let resolver = CodeWorkflowResolver::new().register("wf1", empty_graph());
        let err = resolver.resolve("wf1", Some(2)).await.unwrap_err();
        assert!(matches!(err, ResolveError::UnknownVersion { .. }));
    }

    /// D-20: each registered graph lists its own sorted, de-duplicated node models by id.
    #[test]
    fn code_workflow_resolver_lists_node_models_per_graph() {
        use paladin_battalion::engine::{InputMapping, NodeSpec};
        use paladin_core::platform::container::battlefield::{
            BattlefieldSchema, DispatchRule, FieldName, FieldSpec,
        };
        use paladin_core::platform::container::paladin::PaladinData;
        use paladin_core::platform::container::waypoint::NodeId;

        fn graph_with(models: &[&str]) -> Arc<WarGraph> {
            let schema = BattlefieldSchema::new(vec![FieldSpec::new(
                FieldName::new("result").unwrap(),
                DispatchRule::LastWrite,
                None,
                false,
            )]);
            let mut graph = WarGraph::new(schema, EngineLimits::default());
            for (i, model) in models.iter().enumerate() {
                let data = PaladinData {
                    model: (*model).to_string(),
                    ..Default::default()
                };
                graph.add_node(
                    NodeId::new(format!("n{i}")),
                    NodeSpec::paladin(
                        paladin_core::base::entity::Entity::new(data, None),
                        InputMapping::new("hi"),
                        FieldName::new("result").unwrap(),
                    ),
                );
            }
            Arc::new(graph)
        }

        let resolver = CodeWorkflowResolver::new()
            .register("wf-b", graph_with(&["zeta", "alpha", "zeta"]))
            .register("wf-a", graph_with(&["gpt-4o-mini"]))
            .register("wf-none", empty_graph());
        let listed = resolver.workflow_node_models();
        assert_eq!(
            listed.keys().map(String::as_str).collect::<Vec<_>>(),
            ["wf-a", "wf-b", "wf-none"]
        );
        assert_eq!(
            listed["wf-b"]
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["alpha", "zeta"]
        );
        assert_eq!(listed["wf-a"].len(), 1);
        assert!(listed["wf-none"].is_empty());
        assert!(
            CodeWorkflowResolver::new()
                .workflow_node_models()
                .is_empty()
        );
    }

    #[test]
    fn trait_is_object_safe() {
        let _: Option<Arc<dyn AssistantResolver>> = None;
    }
}
