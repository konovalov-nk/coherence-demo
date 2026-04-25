use std::path::PathBuf;

use anyhow::Result;
use clap::Args as ClapArgs;
use cli_core::{emit, CliContext};
use serde::Serialize;

#[derive(Debug, ClapArgs)]
pub(crate) struct Args {
    #[arg(default_value = ".")]
    path: PathBuf,
    #[arg(long)]
    force: bool,
}

#[derive(Debug, Serialize)]
struct InitResult {
    path: String,
    force: bool,
}

pub(crate) fn run(args: Args, context: &CliContext) -> Result<()> {
    let result = InitResult {
        path: args.path.display().to_string(),
        force: args.force,
    };

    emit(
        context,
        &format!("Initialized metadata skeleton at {}", result.path),
        &result,
    )
}
