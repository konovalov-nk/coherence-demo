use std::path::PathBuf;

use clap::{ArgAction, Parser, Subcommand, ValueEnum};
use cli_core::{CliContext, OutputMode};

use crate::commands;

#[derive(Debug, Parser)]
#[command(name = "stc", version, about = "Stacked commits workflow helper")]
pub(crate) struct Cli {
    #[command(flatten)]
    pub(crate) global: GlobalArgs,
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Debug, Clone, clap::Args)]
pub(crate) struct GlobalArgs {
    #[arg(short = 'v', long = "verbose", action = ArgAction::Count)]
    pub(crate) verbose: u8,

    #[arg(long)]
    pub(crate) quiet: bool,

    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    pub(crate) format: OutputFormat,

    #[arg(long)]
    pub(crate) config: Option<PathBuf>,
}

impl GlobalArgs {
    pub(crate) fn to_context(&self) -> CliContext {
        CliContext {
            verbose: self.verbose,
            quiet: self.quiet,
            output_mode: self.format.into(),
            config: self.config.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub(crate) enum OutputFormat {
    Text,
    Json,
}

impl From<OutputFormat> for OutputMode {
    fn from(value: OutputFormat) -> Self {
        match value {
            OutputFormat::Text => Self::Text,
            OutputFormat::Json => Self::Json,
        }
    }
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Initialize metadata in a target directory.
    Init(commands::init::Args),
    /// Validate local stacked-commit data.
    Check(commands::check::Args),
    /// Diagnose local environment and configuration.
    Doctor(commands::doctor::Args),
}
