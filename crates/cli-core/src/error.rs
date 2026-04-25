//! Shared error mapping policy for CLI tools.

use std::fmt::{Display, Formatter};
use std::process::ExitCode;

use crate::output::emit_error;
use crate::CliContext;

/// Stable high-level categories used for CLI failures.
#[derive(Debug, Clone, Copy)]
pub enum ErrorKind {
    /// Invalid command usage or unsupported option values.
    Usage,
    /// Invalid or unreadable configuration.
    Config,
    /// Business validation failure.
    Validation,
    /// Referenced entity was not found.
    NotFound,
    /// Unexpected internal failure.
    Internal,
}

impl ErrorKind {
    fn code(self) -> u8 {
        match self {
            Self::Internal => 1,
            Self::Usage => 2,
            Self::Config => 3,
            Self::Validation => 4,
            Self::NotFound => 5,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::Usage => "usage",
            Self::Config => "config",
            Self::Validation => "validation",
            Self::NotFound => "not_found",
        }
    }
}

/// Structured error used by command handlers for deterministic exits.
#[derive(Debug, Clone)]
pub struct CliError {
    /// Error category used for exit code and JSON kind.
    pub kind: ErrorKind,
    /// User-safe message suitable for terminal output.
    pub message: String,
}

impl CliError {
    /// Creates a usage error.
    pub fn usage(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Usage,
            message: message.into(),
        }
    }

    /// Creates a config error.
    pub fn config(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Config,
            message: message.into(),
        }
    }

    /// Creates a validation error.
    pub fn validation(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Validation,
            message: message.into(),
        }
    }

    /// Creates a not-found error.
    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::NotFound,
            message: message.into(),
        }
    }

    /// Creates an internal error with a safe message.
    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Internal,
            message: message.into(),
        }
    }
}

impl Display for CliError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for CliError {}

/// Finalizes command execution by applying shared error mapping policy.
pub fn finalize(context: &CliContext, result: anyhow::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let mapped = err
                .downcast_ref::<CliError>()
                .cloned()
                .unwrap_or_else(|| CliError::internal("Internal error"));
            let details = if matches!(mapped.kind, ErrorKind::Internal) && context.verbose > 0 {
                Some(err.to_string())
            } else {
                None
            };

            emit_error(
                context,
                mapped.kind.code(),
                mapped.kind.label(),
                &mapped.message,
                details.as_deref(),
            );
            ExitCode::from(mapped.kind.code())
        }
    }
}
