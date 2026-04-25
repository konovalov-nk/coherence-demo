//! Core code intelligence links between specs and source files.

use serde::{Deserialize, Serialize};

/// Link between a specification and a relevant code path.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecFileLink {
    /// Specification identifier.
    pub spec_id: String,
    /// Repository-relative file path.
    pub path: String,
    /// Optional rationale for the link.
    pub reason: Option<String>,
}
