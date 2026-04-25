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

#[derive(Debug, Serialize)]
struct ErrorEnvelope<'a> {
    code: u8,
    kind: &'a str,
    message: &'a str,
    details: Option<&'a str>,
}

/// Emits a formatted error according to current output mode.
pub fn emit_error(
    context: &CliContext,
    code: u8,
    kind: &str,
    message: &str,
    details: Option<&str>,
) {
    match context.output_mode {
        OutputMode::Text => {
            eprintln!("error[E{code:03}] {message}");
            if context.verbose > 0 {
                eprintln!("kind: {kind}");
            }
            if let Some(extra) = details {
                eprintln!("details: {extra}");
            }
        }
        OutputMode::Json => {
            let payload = ErrorEnvelope {
                code,
                kind,
                message,
                details,
            };
            match serde_json::to_string_pretty(&payload) {
                Ok(body) => eprintln!("{body}"),
                Err(_) => {
                    eprintln!("{{\"code\":{code},\"kind\":\"{kind}\",\"message\":\"{message}\"}}")
                }
            }
        }
    }
}
