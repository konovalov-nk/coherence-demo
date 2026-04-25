//! Evidence bundle models produced by runtime executions.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Collected evidence for a single runtime execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceBundle {
    /// Runtime execution identifier.
    pub run_id: String,
    /// Bundle creation timestamp in UTC.
    pub created_at: DateTime<Utc>,
    /// Artifacts captured during execution.
    pub artifacts: Vec<EvidenceArtifact>,
}

/// Single evidence artifact descriptor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceArtifact {
    /// Artifact type (for example: screenshot, log, or trace).
    pub kind: String,
    /// Artifact location.
    pub path: String,
    /// Optional human-friendly description.
    pub description: Option<String>,
}
