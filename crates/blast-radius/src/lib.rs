//! Blast-radius model for impact analysis.

use serde::{Deserialize, Serialize};

/// Candidate impacted area for a changed specification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlastRadiusCandidate {
    /// Specification identifier that may be impacted.
    pub spec_id: String,
    /// Acceptance criteria identifiers associated with the impact.
    pub ac_ids: Vec<String>,
    /// Human-readable explanation for this candidate.
    pub reason: String,
}
