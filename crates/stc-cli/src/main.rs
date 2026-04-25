//! Command-line entrypoint for stacked-commits tooling.

mod cli;
mod commands;

use std::process::ExitCode;

use clap::Parser;
use cli_core::{finalize, init_logging, CommandRouter};

use crate::cli::Cli;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let context = cli.global.to_context();
    let result =
        init_logging(&context, env!("CARGO_PKG_NAME")).and_then(|_| cli.command.run(&context));
    finalize(&context, result)
}
