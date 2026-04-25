use anyhow::Result;
use clap::Args as ClapArgs;
use cli_core::{emit, CliContext};
use serde::Serialize;

#[derive(Debug, ClapArgs)]
pub(crate) struct Args {
    #[arg(long)]
    deny_warnings: bool,
}

#[derive(Debug, Serialize)]
struct CheckResult {
    status: &'static str,
    warnings: u32,
    deny_warnings: bool,
}

pub(crate) fn run(args: Args, context: &CliContext) -> Result<()> {
    let warnings = 0;
    let status = if args.deny_warnings && warnings > 0 {
        "failed"
    } else {
        "ok"
    };

    let result = CheckResult {
        status,
        warnings,
        deny_warnings: args.deny_warnings,
    };

    emit(
        context,
        &format!(
            "Check status: {} (warnings: {})",
            result.status, result.warnings
        ),
        &result,
    )
}
