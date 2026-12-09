/*
Field Version Service

The Field Version Service manages versioning for Field entities. Fields are child
entities of Entities and can have independent versioning enabled. This service tracks
changes to individual fields and maintains their history.

This allows for granular version control where only specific fields of an entity
are versioned, similar to Drupal's field-level revision system.
*/

use crate::base::service::entity_version_service::{ChangeType, HashAlgorithm, VersioningError};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldVersion<T> {
    pub version_id: Uuid,
    pub field_id: Uuid,
    /// Identifier of the entity that owns the versioned field. v0.11 records spelled this key
    /// `node_id`.
    #[serde(alias = "node_id")]
    pub entity_id: Uuid,
    pub version_number: u32,
    pub field_value: T,
    pub metadata: FieldVersionMetadata,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<String>,
    pub change_summary: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldVersionMetadata {
    pub is_current: bool,
    pub change_type: ChangeType,
    pub content_hash: String,
    pub size_bytes: Option<u64>,
    pub validation_status: ValidationStatus,
    pub field_type: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ValidationStatus {
    Valid,
    Invalid(String),
    Pending,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct FieldVersionHistory<T> {
    pub field_id: Uuid,
    pub entity_id: Uuid,
    pub current_version: u32,
    pub versions: Vec<FieldVersion<T>>,
    pub total_versions: u32,
}

/// Field Version Repository trait
pub trait FieldVersionRepository<T> {
    fn save_field_version(&self, version: &FieldVersion<T>) -> Result<(), VersioningError>;
    fn get_field_version(
        &self,
        field_id: Uuid,
        version_number: u32,
    ) -> Result<Option<FieldVersion<T>>, VersioningError>;
    fn get_current_field_version(
        &self,
        field_id: Uuid,
    ) -> Result<Option<FieldVersion<T>>, VersioningError>;
    /// Return the complete, version-ordered history of a field.
    ///
    /// # Errors
    ///
    /// [`VersioningError::EntityNotFound`] carrying `field_id` when the field
    /// has no stored version: there is no history and no parent id to report
    /// (FIXES-02, D-03). Storage failures surface as
    /// [`VersioningError::StorageError`].
    fn get_field_version_history(
        &self,
        field_id: Uuid,
    ) -> Result<FieldVersionHistory<T>, VersioningError>;
    /// Get every field version whose parent entity is `entity_id`.
    ///
    /// The order of the returned versions is unspecified.
    fn get_entity_field_versions(
        &self,
        entity_id: Uuid,
    ) -> Result<Vec<FieldVersion<T>>, VersioningError>;
    fn delete_field_version(
        &self,
        field_id: Uuid,
        version_number: u32,
    ) -> Result<(), VersioningError>;
    fn purge_old_field_versions(
        &self,
        field_id: Uuid,
        keep_count: u32,
    ) -> Result<u32, VersioningError>;
}

/// Field Version Service
///
/// Kept under Option C (Phase 62, ADR-0067), in-memory only with no persistence;
/// finishing the content system would be a feature milestone. The fence is that a field with
/// no stored version is refused with [`VersioningError::EntityNotFound`] for
/// its history rather than given an invented parent id. The in-memory
/// repository is the only implementation.
///
/// # Examples
///
/// ```
/// use paladin_core::base::service::field_version_service::{
///     FieldVersion, FieldVersionRepository, FieldVersionService,
/// };
/// use paladin_core::base::service::entity_version_service::VersioningError;
/// use std::sync::Arc;
/// use uuid::Uuid;
///
/// fn latest_field_version<T>(
///     repository: Arc<dyn FieldVersionRepository<T> + Send + Sync>,
///     field_id: Uuid,
/// ) -> Result<Option<FieldVersion<T>>, VersioningError>
/// where
///     T: Clone + serde::Serialize + for<'de> serde::Deserialize<'de>,
/// {
///     let service = FieldVersionService::new(repository, None);
///     service.get_current_field_version(field_id)
/// }
/// ```
pub struct FieldVersionService<T> {
    repository: Arc<dyn FieldVersionRepository<T> + Send + Sync>,
    config: FieldVersioningConfig,
}

#[derive(Debug, Clone)]
pub struct FieldVersioningConfig {
    pub max_versions_per_field: Option<u32>,
    pub auto_purge_enabled: bool,
    pub validate_on_save: bool,
    pub hash_algorithm: HashAlgorithm,
    pub track_size_changes: bool,
}

impl Default for FieldVersioningConfig {
    fn default() -> Self {
        Self {
            max_versions_per_field: Some(25),
            auto_purge_enabled: true,
            validate_on_save: true,
            hash_algorithm: HashAlgorithm::Sha256,
            track_size_changes: true,
        }
    }
}

impl<T> FieldVersionService<T>
where
    T: Clone + serde::Serialize + for<'de> serde::Deserialize<'de>,
{
    pub fn new(
        repository: Arc<dyn FieldVersionRepository<T> + Send + Sync>,
        config: Option<FieldVersioningConfig>,
    ) -> Self {
        Self {
            repository,
            config: config.unwrap_or_default(),
        }
    }

    /// Create a new version when a field is created or modified.
    ///
    /// The version is described by three plain inputs: `field_id` identifies the
    /// field whose history grows, `entity_id` is the id of the parent entity the
    /// field belongs to, and `value` is the payload to record. The version
    /// number is one more than the field's current version, or 1 for a field
    /// with no stored version.
    ///
    /// # Errors
    ///
    /// [`VersioningError::SerializationError`] when `value` cannot be serialized
    /// for hashing or size tracking, and [`VersioningError::StorageError`] when
    /// the repository fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_core::base::service::entity_version_service::{ChangeType, VersioningError};
    /// use paladin_core::base::service::field_version_service::{
    ///     FieldVersionService, InMemoryFieldVersionRepository,
    /// };
    /// use std::sync::Arc;
    /// use uuid::Uuid;
    ///
    /// fn main() -> Result<(), VersioningError> {
    ///     let service =
    ///         FieldVersionService::<String>::new(Arc::new(InMemoryFieldVersionRepository::new()), None);
    ///     let version = service.create_field_version(
    ///         Uuid::new_v4(),
    ///         Uuid::new_v4(),
    ///         &"draft".to_string(),
    ///         ChangeType::Created,
    ///         None,
    ///         None,
    ///     )?;
    ///     assert_eq!(version.version_number, 1);
    ///     Ok(())
    /// }
    /// ```
    pub fn create_field_version(
        &self,
        field_id: Uuid,
        entity_id: Uuid,
        value: &T,
        change_type: ChangeType,
        created_by: Option<String>,
        change_summary: Option<String>,
    ) -> Result<FieldVersion<T>, VersioningError> {
        // Get current version number
        let current_version_number = match self.repository.get_current_field_version(field_id)? {
            Some(current) => current.version_number + 1,
            None => 1,
        };

        // Generate content hash
        let content_hash = self.generate_content_hash(value)?;

        // Calculate serialized size
        let size_bytes = if self.config.track_size_changes {
            Some(self.calculate_size(value)?)
        } else {
            None
        };

        // Validate field if enabled
        let validation_status = if self.config.validate_on_save {
            self.validate_field_value(value)
        } else {
            ValidationStatus::Unknown
        };

        let metadata = FieldVersionMetadata {
            is_current: true,
            change_type,
            content_hash,
            size_bytes,
            validation_status,
            field_type: std::any::type_name::<T>().to_string(),
        };

        let version = FieldVersion {
            version_id: Uuid::new_v4(),
            field_id,
            entity_id,
            version_number: current_version_number,
            field_value: value.clone(),
            metadata,
            created_at: Utc::now(),
            created_by,
            change_summary,
        };

        // Mark previous version as not current
        if let Some(mut current) = self.repository.get_current_field_version(field_id)? {
            current.metadata.is_current = false;
            self.repository.save_field_version(&current)?;
        }

        // Save new version
        self.repository.save_field_version(&version)?;

        // Auto-purge if enabled
        if self.config.auto_purge_enabled
            && let Some(max_versions) = self.config.max_versions_per_field
            && current_version_number > max_versions
        {
            let _ = self
                .repository
                .purge_old_field_versions(field_id, max_versions);
        }

        Ok(version)
    }

    /// Get a specific version of a field
    pub fn get_field_version(
        &self,
        field_id: Uuid,
        version_number: u32,
    ) -> Result<Option<FieldVersion<T>>, VersioningError> {
        self.repository.get_field_version(field_id, version_number)
    }

    /// Get the current (latest) version of a field
    pub fn get_current_field_version(
        &self,
        field_id: Uuid,
    ) -> Result<Option<FieldVersion<T>>, VersioningError> {
        self.repository.get_current_field_version(field_id)
    }

    /// Get complete version history for a field
    ///
    /// # Errors
    ///
    /// [`VersioningError::EntityNotFound`] carrying `field_id` when the field
    /// has no stored version, because there is no history and no parent id to
    /// report (FIXES-02, D-03).
    pub fn get_field_version_history(
        &self,
        field_id: Uuid,
    ) -> Result<FieldVersionHistory<T>, VersioningError> {
        self.repository.get_field_version_history(field_id)
    }

    /// Get every field version whose parent entity is `entity_id`.
    ///
    /// The order of the returned versions is unspecified.
    pub fn get_entity_field_versions(
        &self,
        entity_id: Uuid,
    ) -> Result<Vec<FieldVersion<T>>, VersioningError> {
        self.repository.get_entity_field_versions(entity_id)
    }

    /// Compare two field versions
    pub fn compare_field_versions(
        &self,
        field_id: Uuid,
        version1: u32,
        version2: u32,
    ) -> Result<FieldVersionComparison<T>, VersioningError> {
        let v1 = self
            .repository
            .get_field_version(field_id, version1)?
            .ok_or_else(|| {
                VersioningError::VersionNotFound(format!("{}:{}", field_id, version1))
            })?;

        let v2 = self
            .repository
            .get_field_version(field_id, version2)?
            .ok_or_else(|| {
                VersioningError::VersionNotFound(format!("{}:{}", field_id, version2))
            })?;

        let time_diff = v2.created_at.signed_duration_since(v1.created_at);
        let value_changed = self.values_differ(&v1.field_value, &v2.field_value)?;
        let hash_changed = v1.metadata.content_hash != v2.metadata.content_hash;
        let size_changed = v1.metadata.size_bytes != v2.metadata.size_bytes;

        Ok(FieldVersionComparison {
            field_id,
            entity_id: v1.entity_id,
            version1: v1,
            version2: v2,
            value_changed,
            hash_changed,
            size_changed,
            time_diff,
        })
    }

    /// Restore a specific field version
    pub fn restore_field_version(
        &self,
        field_id: Uuid,
        version_number: u32,
        restored_by: Option<String>,
    ) -> Result<FieldVersion<T>, VersioningError> {
        let version_to_restore = self
            .repository
            .get_field_version(field_id, version_number)?
            .ok_or_else(|| {
                VersioningError::VersionNotFound(format!("{}:{}", field_id, version_number))
            })?;

        self.create_field_version(
            field_id,
            version_to_restore.entity_id,
            &version_to_restore.field_value,
            ChangeType::Restored,
            restored_by,
            Some(format!("Restored from version {}", version_number)),
        )
    }

    fn generate_content_hash(&self, content: &T) -> Result<String, VersioningError> {
        let serialized = serde_json::to_vec(content)
            .map_err(|e| VersioningError::SerializationError(e.to_string()))?;

        match self.config.hash_algorithm {
            HashAlgorithm::Sha256 => {
                use sha2::{Digest, Sha256};
                let hash = Sha256::digest(&serialized);
                Ok(format!("{:x}", hash))
            }
            HashAlgorithm::Blake3 => {
                let hash = blake3::hash(&serialized);
                Ok(hash.to_hex().to_string())
            }
            HashAlgorithm::Xxhash => {
                use std::collections::hash_map::DefaultHasher;
                use std::hash::{Hash, Hasher};
                let mut hasher = DefaultHasher::new();
                serialized.hash(&mut hasher);
                Ok(format!("{:x}", hasher.finish()))
            }
        }
    }

    fn calculate_size(&self, content: &T) -> Result<u64, VersioningError> {
        let serialized = serde_json::to_vec(content)
            .map_err(|e| VersioningError::SerializationError(e.to_string()))?;
        Ok(serialized.len() as u64)
    }

    fn validate_field_value(&self, _value: &T) -> ValidationStatus {
        // Basic validation - in practice, this would be more sophisticated
        ValidationStatus::Valid
    }

    fn values_differ(&self, value1: &T, value2: &T) -> Result<bool, VersioningError> {
        let hash1 = self.generate_content_hash(value1)?;
        let hash2 = self.generate_content_hash(value2)?;
        Ok(hash1 != hash2)
    }
}

#[derive(Debug, Clone)]
pub struct FieldVersionComparison<T> {
    pub field_id: Uuid,
    pub entity_id: Uuid,
    pub version1: FieldVersion<T>,
    pub version2: FieldVersion<T>,
    pub value_changed: bool,
    pub hash_changed: bool,
    pub size_changed: bool,
    pub time_diff: chrono::Duration,
}

/// Type alias for field version storage
type FieldVersionMap<T> = Arc<RwLock<HashMap<(Uuid, u32), FieldVersion<T>>>>;

/// In-memory implementation for testing and development
pub struct InMemoryFieldVersionRepository<T> {
    versions: FieldVersionMap<T>,
    current_versions: Arc<RwLock<HashMap<Uuid, u32>>>,
}

impl<T> Default for InMemoryFieldVersionRepository<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> InMemoryFieldVersionRepository<T> {
    pub fn new() -> Self {
        Self {
            versions: Arc::new(RwLock::new(HashMap::new())),
            current_versions: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl<T> FieldVersionRepository<T> for InMemoryFieldVersionRepository<T>
where
    T: Clone,
{
    fn save_field_version(&self, version: &FieldVersion<T>) -> Result<(), VersioningError> {
        let mut versions = self
            .versions
            .write()
            .map_err(|e| VersioningError::StorageError(e.to_string()))?;
        let mut current_versions = self
            .current_versions
            .write()
            .map_err(|e| VersioningError::StorageError(e.to_string()))?;

        versions.insert((version.field_id, version.version_number), version.clone());

        if version.metadata.is_current {
            current_versions.insert(version.field_id, version.version_number);
        }

        Ok(())
    }

    fn get_field_version(
        &self,
        field_id: Uuid,
        version_number: u32,
    ) -> Result<Option<FieldVersion<T>>, VersioningError> {
        let versions = self
            .versions
            .read()
            .map_err(|e| VersioningError::StorageError(e.to_string()))?;
        Ok(versions.get(&(field_id, version_number)).cloned())
    }

    fn get_current_field_version(
        &self,
        field_id: Uuid,
    ) -> Result<Option<FieldVersion<T>>, VersioningError> {
        let current_versions = self
            .current_versions
            .read()
            .map_err(|e| VersioningError::StorageError(e.to_string()))?;
        let versions = self
            .versions
            .read()
            .map_err(|e| VersioningError::StorageError(e.to_string()))?;

        if let Some(&current_version_number) = current_versions.get(&field_id) {
            Ok(versions.get(&(field_id, current_version_number)).cloned())
        } else {
            Ok(None)
        }
    }

    fn get_field_version_history(
        &self,
        field_id: Uuid,
    ) -> Result<FieldVersionHistory<T>, VersioningError> {
        let versions = self
            .versions
            .read()
            .map_err(|e| VersioningError::StorageError(e.to_string()))?;
        let current_versions = self
            .current_versions
            .read()
            .map_err(|e| VersioningError::StorageError(e.to_string()))?;

        let mut field_versions: Vec<FieldVersion<T>> = versions
            .iter()
            .filter(|((id, _), _)| *id == field_id)
            .map(|(_, version)| version.clone())
            .collect();

        field_versions.sort_by_key(|a| a.version_number);

        let current_version = current_versions.get(&field_id).copied().unwrap_or(0);
        let total_versions = field_versions.len() as u32;
        // A field with no stored version has no history and no parent id to
        // report. Refuse instead of inventing a parent `entity_id` (FIXES-02, D-03).
        let entity_id = field_versions
            .first()
            .map(|v| v.entity_id)
            .ok_or(VersioningError::EntityNotFound(field_id))?;

        Ok(FieldVersionHistory {
            field_id,
            entity_id,
            current_version,
            versions: field_versions,
            total_versions,
        })
    }

    fn get_entity_field_versions(
        &self,
        entity_id: Uuid,
    ) -> Result<Vec<FieldVersion<T>>, VersioningError> {
        let versions = self
            .versions
            .read()
            .map_err(|e| VersioningError::StorageError(e.to_string()))?;

        let entity_field_versions: Vec<FieldVersion<T>> = versions
            .values()
            .filter(|version| version.entity_id == entity_id)
            .cloned()
            .collect();

        Ok(entity_field_versions)
    }

    fn delete_field_version(
        &self,
        field_id: Uuid,
        version_number: u32,
    ) -> Result<(), VersioningError> {
        let mut versions = self
            .versions
            .write()
            .map_err(|e| VersioningError::StorageError(e.to_string()))?;

        versions.remove(&(field_id, version_number));
        Ok(())
    }

    fn purge_old_field_versions(
        &self,
        field_id: Uuid,
        keep_count: u32,
    ) -> Result<u32, VersioningError> {
        let history = match self.get_field_version_history(field_id) {
            Ok(history) => history,
            // Nothing stored means nothing to purge, which is an honest `Ok(0)`.
            Err(VersioningError::EntityNotFound(_)) => return Ok(0),
            Err(other) => return Err(other),
        };

        if history.total_versions <= keep_count {
            return Ok(0);
        }

        let versions_to_delete = history.total_versions - keep_count;
        let mut deleted_count = 0;

        for version in history.versions.iter().take(versions_to_delete as usize) {
            self.delete_field_version(field_id, version.version_number)?;
            deleted_count += 1;
        }

        Ok(deleted_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn string_service() -> FieldVersionService<String> {
        FieldVersionService::new(Arc::new(InMemoryFieldVersionRepository::new()), None)
    }

    #[test]
    fn test_field_version_creation() -> Result<(), Box<dyn std::error::Error>> {
        let service = string_service();
        let field_id = Uuid::new_v4();
        let entity_id = Uuid::new_v4();

        let version = service.create_field_version(
            field_id,
            entity_id,
            &"test_value".to_string(),
            ChangeType::Created,
            Some("test_user".to_string()),
            Some("Initial field creation".to_string()),
        )?;

        assert_eq!(version.version_number, 1);
        assert_eq!(version.field_id, field_id);
        assert_eq!(version.entity_id, entity_id);
        assert!(version.metadata.is_current);
        Ok(())
    }

    #[test]
    fn test_field_version_history() -> Result<(), Box<dyn std::error::Error>> {
        let service = string_service();
        let field_id = Uuid::new_v4();
        let entity_id = Uuid::new_v4();

        service.create_field_version(
            field_id,
            entity_id,
            &"original".to_string(),
            ChangeType::Created,
            None,
            None,
        )?;
        service.create_field_version(
            field_id,
            entity_id,
            &"updated".to_string(),
            ChangeType::Updated,
            None,
            None,
        )?;

        let history = service.get_field_version_history(field_id)?;
        assert_eq!(history.total_versions, 2);
        assert_eq!(history.current_version, 2);
        assert_eq!(history.entity_id, entity_id);
        let numbers: Vec<u32> = history.versions.iter().map(|v| v.version_number).collect();
        assert_eq!(numbers, vec![1, 2]);
        Ok(())
    }

    #[test]
    fn restore_field_version_writes_a_restored_copy_of_the_old_value()
    -> Result<(), Box<dyn std::error::Error>> {
        let service = string_service();
        let field_id = Uuid::new_v4();
        let entity_id = Uuid::new_v4();
        service.create_field_version(
            field_id,
            entity_id,
            &"original".to_string(),
            ChangeType::Created,
            None,
            None,
        )?;
        service.create_field_version(
            field_id,
            entity_id,
            &"updated".to_string(),
            ChangeType::Updated,
            None,
            None,
        )?;

        let restored = service.restore_field_version(field_id, 1, Some("restorer".to_string()))?;

        assert_eq!(restored.version_number, 3);
        assert_eq!(restored.field_value, "original");
        assert_eq!(restored.entity_id, entity_id);
        assert_eq!(restored.metadata.change_type, ChangeType::Restored);
        assert_eq!(
            restored.change_summary.as_deref(),
            Some("Restored from version 1")
        );
        let history = service.get_field_version_history(field_id)?;
        assert_eq!(history.total_versions, 3);
        assert_eq!(history.current_version, 3);
        Ok(())
    }

    #[test]
    fn restoring_a_missing_field_version_is_version_not_found()
    -> Result<(), Box<dyn std::error::Error>> {
        let service = string_service();
        let field_id = Uuid::new_v4();
        service.create_field_version(
            field_id,
            Uuid::new_v4(),
            &"only".to_string(),
            ChangeType::Created,
            None,
            None,
        )?;

        match service.restore_field_version(field_id, 9, None) {
            Err(VersioningError::VersionNotFound(text)) => {
                assert_eq!(text, format!("{field_id}:9"));
            }
            other => panic!("expected VersionNotFound, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn field_version_history_of_an_unversioned_field_is_entity_not_found() {
        let repository = Arc::new(InMemoryFieldVersionRepository::<String>::new());
        let service = FieldVersionService::new(repository.clone(), None);
        let field_id = Uuid::new_v4();

        match service.get_field_version_history(field_id) {
            Err(VersioningError::EntityNotFound(id)) => assert_eq!(id, field_id),
            Err(other) => panic!("expected EntityNotFound, got {other:?}"),
            Ok(history) => panic!(
                "expected a refusal, got a history for {}",
                history.entity_id
            ),
        }
        match repository.get_field_version_history(field_id) {
            Err(VersioningError::EntityNotFound(id)) => assert_eq!(id, field_id),
            Err(other) => panic!("expected EntityNotFound, got {other:?}"),
            Ok(history) => panic!(
                "expected a refusal, got a history for {}",
                history.entity_id
            ),
        }
    }

    #[test]
    fn field_version_rejects_both_key_spellings() -> Result<(), Box<dyn std::error::Error>> {
        let service = string_service();
        let entity_id = Uuid::new_v4();
        let version = service.create_field_version(
            Uuid::new_v4(),
            entity_id,
            &"value".to_string(),
            ChangeType::Created,
            None,
            None,
        )?;

        let mut document = serde_json::to_value(&version)?;
        let object = document
            .as_object_mut()
            .ok_or("a FieldVersion serializes as a JSON object")?;
        assert!(object.contains_key("entity_id"));
        assert!(!object.contains_key("node_id"));

        object.insert("node_id".to_string(), serde_json::json!(entity_id));
        let error = serde_json::from_str::<FieldVersion<String>>(&document.to_string())
            .err()
            .ok_or("a document carrying both keys must be rejected")?;
        assert!(
            error.to_string().contains("duplicate field"),
            "unexpected error: {error}"
        );
        Ok(())
    }

    #[test]
    fn get_entity_field_versions_returns_only_that_entitys_versions()
    -> Result<(), Box<dyn std::error::Error>> {
        let service = string_service();
        let first_entity = Uuid::new_v4();
        let second_entity = Uuid::new_v4();
        let first_field = Uuid::new_v4();
        let second_field = Uuid::new_v4();
        let other_field = Uuid::new_v4();

        service.create_field_version(
            first_field,
            first_entity,
            &"a".to_string(),
            ChangeType::Created,
            None,
            None,
        )?;
        service.create_field_version(
            second_field,
            first_entity,
            &"b".to_string(),
            ChangeType::Created,
            None,
            None,
        )?;
        service.create_field_version(
            other_field,
            second_entity,
            &"c".to_string(),
            ChangeType::Created,
            None,
            None,
        )?;

        let mut found = service.get_entity_field_versions(first_entity)?;
        found.sort_by_key(|v| (v.field_id, v.version_number));
        let mut expected = vec![(first_field, 1), (second_field, 1)];
        expected.sort();
        let actual: Vec<(Uuid, u32)> = found
            .iter()
            .map(|v| (v.field_id, v.version_number))
            .collect();
        assert_eq!(actual, expected);
        assert!(found.iter().all(|v| v.entity_id == first_entity));

        assert!(
            service
                .get_entity_field_versions(Uuid::new_v4())?
                .is_empty()
        );
        Ok(())
    }

    #[test]
    fn history_and_comparison_report_the_parent_entity_id() -> Result<(), Box<dyn std::error::Error>>
    {
        let service = string_service();
        let field_id = Uuid::new_v4();
        let entity_id = Uuid::new_v4();
        service.create_field_version(
            field_id,
            entity_id,
            &"one".to_string(),
            ChangeType::Created,
            None,
            None,
        )?;
        service.create_field_version(
            field_id,
            entity_id,
            &"two".to_string(),
            ChangeType::Updated,
            None,
            None,
        )?;

        assert_eq!(
            service.get_field_version_history(field_id)?.entity_id,
            entity_id
        );
        assert_eq!(
            service.compare_field_versions(field_id, 1, 2)?.entity_id,
            entity_id
        );
        Ok(())
    }

    #[test]
    fn purging_an_unversioned_field_purges_nothing() {
        let repository = InMemoryFieldVersionRepository::<String>::new();

        let purged = repository
            .purge_old_field_versions(Uuid::new_v4(), 1)
            .unwrap();

        assert_eq!(purged, 0);
    }
}
