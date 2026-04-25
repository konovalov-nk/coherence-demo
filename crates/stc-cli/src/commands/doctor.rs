use anyhow::Result;
use clap::Args as ClapArgs;
use cli_core::{emit, CliContext};
use serde::Serialize;

#[derive(Debug, ClapArgs)]
pub(crate) struct Args {
    #[arg(long)]
    fix: bool,
}

#[derive(Debug, Serialize)]
struct DoctorResult {
    status: &'static str,
    verbose: u8,
    config: Option<String>,
    fix: bool,
}

pub(crate) fn run(args: Args, context: &CliContext) -> Result<()> {
    let result = DoctorResult {
        status: "ok",
        verbose: context.verbose,
        config: context
            .config
            .as_ref()
            .map(|path| path.display().to_string()),
        fix: args.fix,
    };

    emit(
        context,
        &format!("Doctor status: {}", result.status),
        &result,
    )
}
