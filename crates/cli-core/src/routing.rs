//! Shared command-routing contract.

use crate::CliContext;

/// Shared trait for routing parsed commands to handlers.
pub trait CommandRouter {
    /// Executes a parsed command with the supplied CLI context.
    fn run(self, context: &CliContext) -> anyhow::Result<()>;
}
