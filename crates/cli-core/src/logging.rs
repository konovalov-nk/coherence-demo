//! Shared logging initialization and formatting.

use tracing_subscriber::EnvFilter;

use crate::CliContext;

/// Initializes process-wide logging with shared defaults.
pub fn init_logging(context: &CliContext, app_name: &str) -> anyhow::Result<()> {
    let default_level = if context.quiet {
        "warn"
    } else {
        match context.verbose {
            0 => "info",
            1 => "debug",
            _ => "trace",
        }
    };

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(format!("{default_level},{app_name}={default_level}")));

    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(context.verbose > 0)
        .with_thread_ids(context.verbose > 1)
        .with_writer(std::io::stderr)
        .compact()
        .finish();

    match tracing::subscriber::set_global_default(subscriber) {
        Ok(()) => Ok(()),
        Err(_) => Ok(()),
    }
}
