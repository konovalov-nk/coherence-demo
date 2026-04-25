//! Shared CLI foundation primitives reusable across repository tools.

mod context;
mod output;
mod routing;

pub use context::CliContext;
pub use output::{emit, OutputMode};
pub use routing::CommandRouter;
