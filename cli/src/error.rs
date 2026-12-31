use std::io;
use std::num::NonZeroU8;
use std::path::PathBuf;

use patterned_format::{Id, Kind};
use semver::Version;

/// An error of a command.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error(
        "patterned.lock breaks its format, so restore it, for example with `git restore patterned.lock`: {error}"
    )]
    BrokenLock { error: patterned_format::Error },
    #[error("delete {}: {error}", .path.display())]
    Delete { error: io::Error, path: PathBuf },
    #[error(transparent)]
    Format(#[from] patterned_format::Error),
    #[error("{} has a second hard link: patterned writes no file that another path shares", .path.display())]
    HardLink { path: PathBuf },
    #[error("{} is a symbolic link: patterned follows no link in the files and folders that `sync` writes", .path.display())]
    Link { path: PathBuf },
    #[error(
        "patterned.toml does not exist, but patterned.lock does: restore patterned.toml, or create it with empty lists to remove each item"
    )]
    LockWithoutConfig,
    #[error("patterned.toml does not exist in {}: run patterned in the root of the project, or create an empty patterned.toml there", .root.display())]
    MissingConfig { root: PathBuf },
    #[error(
        "patterned.lock holds version {lock} of the {kind} `{id}`, but this binary has only version {library}: install or build a newer patterned"
    )]
    NewerItem {
        id: Id,
        kind: Kind,
        library: NonZeroU8,
        lock: NonZeroU8,
    },
    #[error(
        "patterned.lock comes from patterned {lock}, which is newer than this binary, patterned {own}: install patterned {lock} or newer"
    )]
    NewerRelease { lock: Version, own: Version },
    #[error(
        "{} differs from the state that this binary embeds: build the binary again, for example with `cargo run -p patterned -- sync`",
        .path.display()
    )]
    Outdated { path: PathBuf },
    #[error("print the texts of the changed items: {error}")]
    Print { error: io::Error },
    #[error("read {}: {error}", .path.display())]
    Read { error: io::Error, path: PathBuf },
    #[error("PATTERNED_ROOT must name an existing folder, not `{}`", .path.display())]
    Root { path: PathBuf },
    #[error("write {}: {error}", .path.display())]
    Write { error: io::Error, path: PathBuf },
}
