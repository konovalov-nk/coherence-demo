//! Shared output rendering helpers.

use serde::Serialize;

use crate::CliContext;

/// Rendering mode used for command output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// Human-friendly textual output.
    Text,
    /// Machine-readable JSON output.
    Json,
}

/// Emits output in text or JSON mode depending on context.
pub fn emit<T: Serialize>(context: &CliContext, text: &str, payload: &T) -> anyhow::Result<()> {
    if context.quiet {
        return Ok(());
    }

    match context.output_mode {
        OutputMode::Text => {
            println!("{text}");
        }
        OutputMode::Json => {
            println!("{}", serde_json::to_string_pretty(payload)?);
        }
    }

    Ok(())
}
