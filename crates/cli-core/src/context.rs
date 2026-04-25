//! Shared execution context derived from global CLI flags.

use std::path::PathBuf;

use crate::OutputMode;

/// Common context propagated to command handlers.
#[derive(Debug, Clone)]
pub struct CliContext {
    /// Verbosity level from repeatable verbose flags.
    pub verbose: u8,
    /// Suppresses non-essential output when enabled.
    pub quiet: bool,
    /// Output rendering mode.
    pub output_mode: OutputMode,
    /// Optional explicit path to config file.
    pub config: Option<PathBuf>,
}
