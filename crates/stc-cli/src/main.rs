//! Command-line entrypoint for stacked-commits tooling.

mod cli;
mod commands;

use anyhow::Result;
use clap::Parser;
use cli_core::CommandRouter;

use crate::cli::Cli;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let context = cli.global.to_context();
    cli.command.run(&context)
}
