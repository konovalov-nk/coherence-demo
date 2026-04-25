pub(crate) mod check;
pub(crate) mod doctor;
pub(crate) mod init;

use cli_core::{CliContext, CommandRouter};

use crate::cli::Command;

impl CommandRouter for Command {
    fn run(self, context: &CliContext) -> anyhow::Result<()> {
        match self {
            Self::Init(args) => init::run(args, context),
            Self::Check(args) => check::run(args, context),
            Self::Doctor(args) => doctor::run(args, context),
        }
    }
}
