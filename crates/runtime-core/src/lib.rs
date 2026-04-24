use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRequest {
    pub plan_id: String,
    pub runtime: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    pub plan_id: String,
    pub status: String,
}

pub trait RuntimeAdapter {
    fn execute(&self, request: RunRequest) -> Result<RunResult>;
}
