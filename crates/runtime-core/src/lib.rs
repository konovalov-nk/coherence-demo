//! Runtime abstraction models and adapter contract.

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Input for a runtime execution request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRequest {
    /// Plan identifier to execute.
    pub plan_id: String,
    /// Runtime key selected for execution.
    pub runtime: String,
}

/// Output summary from a runtime execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    /// Executed plan identifier.
    pub plan_id: String,
    /// Execution status label.
    pub status: String,
}

/// Adapter interface for runtime backends.
pub trait RuntimeAdapter {
    /// Executes a plan request and returns the runtime result.
    ///
    /// # Errors
    ///
    /// Returns an error when runtime execution fails.
    fn execute(&self, request: RunRequest) -> Result<RunResult>;
}
