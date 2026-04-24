use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlastRadiusCandidate {
    pub spec_id: String,
    pub ac_ids: Vec<String>,
    pub reason: String,
}
