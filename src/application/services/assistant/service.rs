//! `AssistantService` — the facade [`AssistantAdminPort`](paladin_ports::input::assistant_admin_port::AssistantAdminPort) implementation (D-31).
//!
//! Validates a definition through [`AssistantValidator`] BEFORE any
//! [`AssistantRepositoryPort`](paladin_ports::output::assistant_repository_port::AssistantRepositoryPort) call: an invalid definition never reaches the repository,
//! so "compile is validation" (D-31) holds all the way down to storage. Version-publish
//! retry-on-conflict is already handled by
//! [`AssistantRepositoryPort::append_version`](paladin_ports::output::assistant_repository_port::AssistantRepositoryPort::append_version)'s own implementation (27-09) -- this
//! service surfaces an exhausted retry budget typed, it does not retry a second time
//! itself.

use std::sync::Arc;

use async_trait::async_trait;

use paladin_core::platform::container::assistant::{
    Assistant, AssistantId, AssistantVersion, NewAssistantVersion,
};
use paladin_ports::input::assistant_admin_port::{
    AssistantAdminError, AssistantAdminPort, PublishAssistant,
};
use paladin_ports::output::assistant_repository_port::{
    AssistantPage, AssistantRepositoryError, AssistantRepositoryPort, AssistantVersionPage,
};

use super::validator::{AssistantValidator, Validated};
use crate::application::services::treasurer::coverage::{CoverageVerdict, PricingCoverage};

/// Implements [`AssistantAdminPort`] over an [`AssistantRepositoryPort`] and an
/// [`AssistantValidator`].
///
/// # Examples
///
/// Constructing an `AssistantService` from its port dependencies: the shipped
/// in-memory assistant repository, and an [`AssistantValidator`] built over an
/// empty [`EngineRegistries`](paladin_battalion::engine::registries::EngineRegistries)
/// bundle -- the same bundle a live `WarEngine` carries, but with no
/// `Custom`/`Registered` names pre-registered, since this example validates
/// no Workflow body.
///
/// ```
/// use std::sync::Arc;
///
/// use paladin::application::services::assistant::{AssistantService, AssistantValidator};
/// use paladin_battalion::engine::registries::EngineRegistries;
/// use paladin_ports::input::assistant_admin_port::AssistantAdminPort;
/// use paladin_storage::assistant::in_memory::InMemoryAssistantRepository;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let repository = Arc::new(InMemoryAssistantRepository::new());
///     let validator = Arc::new(AssistantValidator::new(Arc::new(EngineRegistries::new())));
///     let service = AssistantService::new(repository, validator);
///
///     // No assistant has been published yet, so the freshly wired service
///     // reports an empty first page -- a cheap, real call proving the two
///     // dependencies wired together without a live backend.
///     let page = service.list(10, None, false).await?;
///     assert!(page.items.is_empty());
///     Ok(())
/// }
/// ```
pub struct AssistantService {
    repository: Arc<dyn AssistantRepositoryPort>,
    validator: Arc<AssistantValidator>,
    /// The pricing-coverage rule for workflow node models; `None` until the wiring installs it
    /// (a bare `AssistantService::new` checks nothing, as before).
    pricing_coverage: Option<PricingCoverage>,
}

impl AssistantService {
    /// Construct a service over `repository`, validating every publish through
    /// `validator` first.
    pub fn new(
        repository: Arc<dyn AssistantRepositoryPort>,
        validator: Arc<AssistantValidator>,
    ) -> Self {
        Self {
            repository,
            validator,
            pricing_coverage: None,
        }
    }

    /// Install the pricing-coverage rule applied to a workflow definition's node models at
    /// create and publish time (D-11, D-13): refuse with
    /// [`AssistantAdminError::ModelUnpriced`] when enforcing, report once per process
    /// otherwise.
    #[cfg_attr(not(feature = "web-server"), allow(dead_code))]
    pub(crate) fn with_pricing_coverage(mut self, coverage: PricingCoverage) -> Self {
        self.pricing_coverage = Some(coverage);
        self
    }

    /// Validate `publish`'s definition and apply the pricing-coverage rule to a workflow's
    /// node models, before any repository call. Agent-kind definitions are not checked here
    /// (D-11 concerns workflow assistants).
    fn check(
        &self,
        assistant_id: &AssistantId,
        publish: &PublishAssistant,
    ) -> Result<(), AssistantAdminError> {
        let validated = self
            .validator
            .validate(&publish.definition)
            .map_err(|violations| AssistantAdminError::Invalid { violations })?;
        let (Some(coverage), Validated::Workflow(graph)) = (&self.pricing_coverage, &validated)
        else {
            return Ok(());
        };
        match coverage.verdict(graph.node_models()) {
            CoverageVerdict::Clear => Ok(()),
            CoverageVerdict::Refuse(models) => Err(AssistantAdminError::ModelUnpriced { models }),
            CoverageVerdict::Report(_) => {
                coverage.report(&format!("assistant {assistant_id}"), graph.node_models());
                Ok(())
            }
        }
    }
}

fn map_repository_error(err: AssistantRepositoryError) -> AssistantAdminError {
    match err {
        AssistantRepositoryError::NotFound { assistant_id } => {
            AssistantAdminError::NotFound { assistant_id }
        }
        AssistantRepositoryError::AlreadyExists { assistant_id } => {
            AssistantAdminError::AlreadyExists { assistant_id }
        }
        AssistantRepositoryError::VersionConflict { assistant_id, .. } => {
            AssistantAdminError::VersionConflict { assistant_id }
        }
        other => AssistantAdminError::Backend {
            source: Box::new(other),
        },
    }
}

#[async_trait]
impl AssistantAdminPort for AssistantService {
    async fn create(
        &self,
        assistant_id: &AssistantId,
        publish: PublishAssistant,
    ) -> Result<AssistantVersion, AssistantAdminError> {
        self.check(assistant_id, &publish)?;
        let new = NewAssistantVersion {
            definition: publish.definition,
            created_by: publish.created_by,
            note: publish.note,
        };
        self.repository
            .create(assistant_id, new)
            .await
            .map_err(map_repository_error)
    }

    async fn publish_version(
        &self,
        assistant_id: &AssistantId,
        publish: PublishAssistant,
    ) -> Result<AssistantVersion, AssistantAdminError> {
        self.check(assistant_id, &publish)?;
        let new = NewAssistantVersion {
            definition: publish.definition,
            created_by: publish.created_by,
            note: publish.note,
        };
        self.repository
            .append_version(assistant_id, new)
            .await
            .map_err(map_repository_error)
    }

    async fn get(
        &self,
        assistant_id: &AssistantId,
    ) -> Result<Option<Assistant>, AssistantAdminError> {
        self.repository
            .get(assistant_id)
            .await
            .map_err(map_repository_error)
    }

    async fn get_version(
        &self,
        assistant_id: &AssistantId,
        version: u32,
    ) -> Result<Option<AssistantVersion>, AssistantAdminError> {
        self.repository
            .get_version(assistant_id, version)
            .await
            .map_err(map_repository_error)
    }

    async fn list(
        &self,
        limit: u32,
        cursor: Option<AssistantId>,
        include_deleted: bool,
    ) -> Result<AssistantPage, AssistantAdminError> {
        self.repository
            .list(limit, cursor, include_deleted)
            .await
            .map_err(map_repository_error)
    }

    async fn list_versions(
        &self,
        assistant_id: &AssistantId,
        limit: u32,
        cursor: Option<u32>,
    ) -> Result<AssistantVersionPage, AssistantAdminError> {
        self.repository
            .list_versions(assistant_id, limit, cursor)
            .await
            .map_err(map_repository_error)
    }

    async fn delete(&self, assistant_id: &AssistantId) -> Result<(), AssistantAdminError> {
        self.repository
            .soft_delete(assistant_id)
            .await
            .map_err(map_repository_error)
    }
}
