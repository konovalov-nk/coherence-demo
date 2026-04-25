//! Shared CLI foundation primitives reusable across repository tools.

mod context;
mod error;
mod logging;
mod output;
mod routing;

pub use context::CliContext;
pub use error::{finalize, CliError, ErrorKind};
pub use logging::init_logging;
pub use output::{emit, OutputMode};
pub use routing::CommandRouter;
