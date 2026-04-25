//! Core specification domain models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Product specification record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spec {
    /// Unique specification identifier.
    pub id: String,
    /// Human-readable specification title.
    pub title: String,
    /// Specification level or hierarchy marker.
    pub level: String,
    /// Workflow status (for example: draft, active, archived).
    pub status: String,
    /// Creation timestamp in UTC.
    pub created_at: DateTime<Utc>,
}

/// Acceptance criterion attached to a specification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcceptanceCriterion {
    /// Unique criterion identifier.
    pub id: String,
    /// Parent specification identifier.
    pub spec_id: String,
    /// Criterion title.
    pub title: String,
    /// Intent statement describing expected behavior.
    pub intent: String,
}
