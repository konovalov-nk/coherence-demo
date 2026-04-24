use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

use crate::cmd;

#[derive(Debug, Parser)]
#[command(name = "stc", about = "Stacked commits helper CLI")]
pub struct Cli {
    #[arg(long, global = true, help = "Print machine-readable JSON output")]
    json: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Init(InitArgs),
    Msg(MsgArgs),
    Verify(VerifyArgs),
}

#[derive(Debug, Args)]
struct InitArgs {
    #[arg(long, help = "Base branch for stack creation")]
    base: Option<String>,

    #[arg(long, help = "Ticket or issue identifier")]
    ticket: Option<String>,
}

#[derive(Debug, Args)]
struct MsgArgs {
    #[command(subcommand)]
    command: MsgCommand,
}

#[derive(Debug, Subcommand)]
enum MsgCommand {
    Build(MsgBuildArgs),
    Lint(MsgLintArgs),
    Template(MsgTemplateArgs),
}

#[derive(Debug, Args)]
struct MsgBuildArgs {
    #[arg(long, help = "Commit title")]
    title: String,

    #[arg(
        long,
        default_value = ".stc/template.json",
        help = "Template file that defines section headers and source files"
    )]
    template_file: PathBuf,

    #[arg(
        long,
        default_value = ".stc/message",
        help = "Directory with section files referenced by template"
    )]
    sections_dir: PathBuf,

    #[arg(long, help = "Write output to file instead of stdout")]
    output_file: Option<PathBuf>,
}

#[derive(Debug, Args)]
struct MsgLintArgs {
    #[arg(long, help = "Path to commit message file")]
    file: Option<String>,
}

#[derive(Debug, Args)]
struct MsgTemplateArgs {
    #[arg(
        long,
        default_value = ".stc/message",
        help = "Directory where section template files will be created"
    )]
    dir: PathBuf,

    #[arg(
        long,
        default_value = ".stc/template.json",
        help = "Path where message template config will be created"
    )]
    template_file: PathBuf,

    #[arg(long, help = "Overwrite existing files")]
    force: bool,
}

#[derive(Debug, Args)]
struct VerifyArgs {
    #[arg(long, help = "Enable stricter policy checks")]
    strict: bool,
}

pub fn run() -> i32 {
    let cli = Cli::parse();

    match cli.command {
        Command::Init(args) => cmd::init::run(args.base, args.ticket, cli.json),
        Command::Msg(args) => match args.command {
            MsgCommand::Build(build) => cmd::msg::run_build(
                build.title,
                build.template_file,
                build.sections_dir,
                build.output_file,
                cli.json,
            ),
            MsgCommand::Lint(lint) => cmd::msg::run_lint(lint.file, cli.json),
            MsgCommand::Template(template) => cmd::msg::run_template(
                template.dir,
                template.template_file,
                template.force,
                cli.json,
            ),
        },
        Command::Verify(args) => cmd::verify::run(args.strict, cli.json),
    }
}
