//! The CLI `patterned`: it brings a project to the state of its config file `patterned.toml`, and it checks that state.

mod commands;
mod error;
#[cfg(test)]
mod fixture;
mod generated;
mod project;
mod source;

use std::process::ExitCode;

use clap::Parser;

use crate::commands::{Command, Commands};

/// Applies the items of patterned to a project: the skill `patterned`, the rules files of the selected items and the lock file.
///
/// Run it in the root of the project, next to `patterned.toml`. The environment variable `PATTERNED_ROOT` names another root, for example in a sandbox.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

fn main() -> ExitCode {
    Cli::parse().command.apply().unwrap_or_else(|error| {
        eprintln!("error: {error}");
        ExitCode::FAILURE
    })
}
