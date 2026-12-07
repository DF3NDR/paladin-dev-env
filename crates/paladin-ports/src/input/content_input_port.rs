#![allow(missing_docs)]
//! Content Port
//!
//! A port that defines how the application fetches content from external sources. This
//! could be an HTTP API, a database, a file system, or any other source of content.

use paladin_core::platform::container::content::ContentItem;

/// Port abstracting how content is fetched from external sources.
///
/// # Examples
///
/// ```rust
/// use paladin_ports::input::content_input_port::ContentIngestionPort;
/// use paladin_core::platform::container::content::ContentItem;
///
/// fn fetch(source: &dyn ContentIngestionPort, item: ContentItem) -> Result<ContentItem, String> {
///     source.fetch_content(item)
/// }
/// ```
pub trait ContentIngestionPort {
    /// Fetches (and optionally transforms) a content item from its source.
    fn fetch_content(&self, content: ContentItem) -> Result<ContentItem, String>;
}
