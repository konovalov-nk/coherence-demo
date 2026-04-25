//! Shared git commit metadata links for specs and verification items.

use serde::{Deserialize, Serialize};

/// References between a commit and tracked product artifacts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitLinks {
    /// Linked specification identifiers.
    pub spec_ids: Vec<String>,
    /// Linked acceptance-criteria identifiers.
    pub ac_ids: Vec<String>,
    /// Linked verification checklist item identifiers.
    pub verify_items: Vec<String>,
}
