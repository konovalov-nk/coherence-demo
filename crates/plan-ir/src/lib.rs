//! Intermediate representation for executable plans.

use serde::{Deserialize, Serialize};

/// Runtime type selected for a plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeKind {
    /// Browser-based runtime.
    Browser,
    /// Command-line runtime.
    Cli,
}

/// Executable plan with ordered steps and assertions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    /// Plan identifier.
    pub id: String,
    /// Selected runtime kind.
    pub runtime: RuntimeKind,
    /// Ordered plan steps.
    pub steps: Vec<Step>,
    /// Expected assertions after or during execution.
    pub assertions: Vec<Assertion>,
}

/// Single plan step operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    /// Operation key.
    pub op: String,
    /// Optional step description.
    pub description: Option<String>,
}

/// Assertion expected from a plan run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assertion {
    /// Assertion kind.
    pub kind: String,
    /// Assertion description.
    pub description: String,
}
