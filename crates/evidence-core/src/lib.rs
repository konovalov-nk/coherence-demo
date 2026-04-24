use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceBundle {
    pub run_id: String,
    pub created_at: DateTime<Utc>,
    pub artifacts: Vec<EvidenceArtifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceArtifact {
    pub kind: String,
    pub path: String,
    pub description: Option<String>,
}
