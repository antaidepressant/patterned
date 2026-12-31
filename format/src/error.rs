use std::io;
use std::path::PathBuf;

use crate::config::Config;
use crate::item::{Id, ItemError, Kind};
use crate::lock::Lock;
use crate::topic::Topic;

/// An error of the library, of the config file or of the lock file.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The text of `patterned.toml` breaks its format.
    #[error("{file}: {0}", file = Config::FILE)]
    Config(toml::de::Error),
    /// Two item files of one kind have the same id.
    #[error("{}: a second {kind} has the id `{id}`", .path.display())]
    DuplicateId { id: Id, kind: Kind, path: PathBuf },
    /// `patterned.toml` selects an id twice.
    #[error("{file}: the {kind} `{id}` is selected twice", file = Config::FILE)]
    DuplicateSelection { id: Id, kind: Kind },
    /// `patterned.toml` selects two choices of one group.
    #[error(
        "{file}: `{first}` and `{second}` are choices of the group `{group}`: select at most one",
        file = Config::FILE
    )]
    GroupClash {
        first: Id,
        group: String,
        second: Id,
    },
    /// A group name exists in two topics.
    #[error(
        "{}: the group `{group}` also exists in the topic `{}`: a group name must be unique across the topics",
        .path.display(),
        .topic.name()
    )]
    GroupTopic {
        group: String,
        path: PathBuf,
        topic: Topic,
    },
    /// An item file breaks the format.
    #[error("{}: {error}", .path.display())]
    Item { error: ItemError, path: PathBuf },
    /// The text of `patterned.lock` breaks its format.
    #[error("{file}: {0}", file = Lock::FILE)]
    Lock(toml::de::Error),
    /// An item has the key `example`, but its executable example does not exist.
    #[error("{}: the executable example does not exist", .path.display())]
    MissingExample { path: PathBuf },
    /// A file or a folder cannot be read.
    #[error("read {}: {error}", .path.display())]
    Read { error: io::Error, path: PathBuf },
    /// An id of a pattern or of a layer in `patterned.toml` or `patterned.lock` has a group.
    #[error("{file}: the {kind} `{id}` has a group, but only a choice can have a group")]
    UnexpectedGroup {
        file: &'static str,
        id: Id,
        kind: Kind,
    },
    /// `patterned.toml` selects an id that the library does not have.
    #[error("{file}: the library has no {kind} `{id}`", file = Config::FILE)]
    UnknownId { id: Id, kind: Kind },
}
