//! The `law` binary: the composition root.

mod asked;
mod builtin;
mod catalog;
mod check;
mod cli;
mod commit;
mod coverage;
mod entities;
mod exceptions;
mod exit;
mod hook;
mod hooks;
mod installed;
mod mirror;
mod profile;
mod project;
mod report;
mod rule;
mod schema;
mod seal;
mod test;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Cli, Command, EntitiesCommand, ExceptionsCommand, SealCommand};

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Check(args) => args.run(cli.verbose).into(),
        Command::Test(args) => args.run().into(),
        Command::Rule(args) => args.run().into(),
        Command::Schema(args) => args.run().into(),
        Command::Report(args) => args.run().into(),
        Command::Coverage(args) => args.run().into(),
        Command::Profile(args) => args.run().into(),
        Command::Catalog(args) => args.run().into(),
        Command::Hook(args) => args.run().into(),
        Command::Hooks(args) => args.run().into(),
        Command::Seal(SealCommand::Canonical(args)) => args.canonical().into(),
        Command::Seal(SealCommand::Verify(args)) => args.verify().into(),
        Command::Exceptions(ExceptionsCommand::Init(args)) => args.run().into(),
        Command::Entities(EntitiesCommand::Init(args)) => args.run().into(),
    }
}
