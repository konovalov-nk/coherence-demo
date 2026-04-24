use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitLinks {
    pub spec_ids: Vec<String>,
    pub ac_ids: Vec<String>,
    pub verify_items: Vec<String>,
}
