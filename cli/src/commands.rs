mod check;
mod sync;

use std::process::ExitCode;

use clap::Subcommand;

use self::check::Check;
use self::sync::Sync;
use crate::error::Error;
use crate::project::Project;
use crate::source::Source;

/// A command of the CLI.
pub(crate) trait Command {
    /// Runs the command, and returns the exit code of the process.
    fn apply(self) -> Result<ExitCode, Error>;
}

/// The commands of the CLI.
#[derive(Subcommand)]
pub(crate) enum Commands {
    /// Fails when the project differs from the state that `sync` produces, and shows each difference.
    Check,
    /// Brings the project to the state of `patterned.toml`, and prints the texts of each added, updated or removed item.
    Sync,
}

impl Command for Commands {
    fn apply(self) -> Result<ExitCode, Error> {
        let source = Source::embedded();
        let project = Project::locate(&source.release)?;

        match self {
            Self::Check => Check { project, source }.apply(),
            Self::Sync => Sync { project, source }.apply(),
        }
    }
}
