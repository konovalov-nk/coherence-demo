use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecFileLink {
    pub spec_id: String,
    pub path: String,
    pub reason: Option<String>,
}
