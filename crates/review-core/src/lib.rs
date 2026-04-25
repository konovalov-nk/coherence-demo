//! Human review decision models for runtime outputs.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Reviewer decision for a runtime execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewDecision {
    /// Runtime execution identifier.
    pub run_id: String,
    /// Final review status.
    pub status: ReviewStatus,
    /// Optional reviewer note.
    pub note: Option<String>,
    /// Decision timestamp in UTC.
    pub decided_at: DateTime<Utc>,
}

/// Review status taxonomy.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    /// Output is accepted.
    Approved,
    /// Output is rejected.
    Rejected,
    /// Output needs additional follow-up.
    NeedsFollowup,
}
