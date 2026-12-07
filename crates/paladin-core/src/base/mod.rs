//! Base layer: generic infrastructure that predates the Medieval Military vocabulary.
//!
//! - `entity` holds the base entity wrapper [`Entity<T>`](crate::base::entity::Entity),
//!   `Message`, and `CollectionType` / `Item`.
//! - `component` holds `Action` and `Event`.
//! - `service` holds `AnalysisService`, `EntityVersionService`, `MessageService`,
//!   `FieldVersionService` and `CollectionVersionService`.
//!
//! # Kept under Option C
//!
//! `CollectionType` / `Item`, `FieldVersionService` and `CollectionVersionService` are kept under
//! Option C (Phase 62, ADR-0067), and the base-layer review is closed. They are in-memory only,
//! with no persistence adapter: finishing the content / general-data system they belong to would
//! be a feature milestone, not maintenance. `Field` and the comment-only `element` module were
//! retired in the same decision. Named, typed fields now live on graph state as `Battlefield`'s
//! `FieldName` / `FieldSpec`, a successor concept and not a drop-in replacement.

#[allow(missing_docs)]
pub mod component;
#[allow(missing_docs)]
pub mod entity;
#[allow(missing_docs)]
pub mod service;
