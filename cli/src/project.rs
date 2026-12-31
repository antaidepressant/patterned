mod guards;

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::{env, fs};

use patterned_format::{Config, Kind, Lock, LockRelease, SkillPath};
use semver::Version;
use strum::IntoEnumIterator;
use walkdir::WalkDir;

use crate::error::Error;
use crate::generated::{Generated, RULES, SKILL};
use crate::source::Source;

/// The environment variable that names the root of the project.
const ROOT: &str = "PATTERNED_ROOT";

/// A project at its root, with its config file and its lock file.
pub(crate) struct Project {
    config: Option<Config>,
    /// The lock file, or `None` when it is missing or empty.
    pub(crate) lock: Option<Lock>,
    pub(crate) root: PathBuf,
}

impl Project {
    /// Fails when the lock file holds a newer version of an item than the library of `source`.
    pub(crate) fn check_lock(&self, source: &Source) -> Result<(), Error> {
        let Some(lock) = &self.lock else {
            return Ok(());
        };

        for kind in Kind::iter() {
            for (id, locked) in lock.versions(kind) {
                if let Some(item) = source.library.get(kind, id)
                    && *locked > item.version
                {
                    return Err(Error::NewerItem {
                        id: id.clone(),
                        kind,
                        library: item.version,
                        lock: *locked,
                    });
                }
            }
        }

        Ok(())
    }

    /// The config file. Fails when it does not exist.
    pub(crate) fn config(&self) -> Result<&Config, Error> {
        match (&self.config, &self.lock) {
            (Some(config), _) => Ok(config),
            (None, Some(_)) => Err(Error::LockWithoutConfig),
            (None, None) => Err(Error::MissingConfig {
                root: self.root.clone(),
            }),
        }
    }

    /// Each file below the folder `folder` that `keep` accepts, relative to the root. `keep` gets the path relative to `folder`, and the walk does not enter a folder that it rejects. A symbolic link counts as a file, so the walk follows no link.
    fn files(&self, folder: &Path, keep: impl Fn(&Path) -> bool) -> Result<Vec<PathBuf>, Error> {
        self.check_links(folder)?;

        let top = self.root.join(folder);
        let relative = |path: &Path| path.strip_prefix(&top).unwrap_or(path).to_owned();
        let mut files = Vec::new();

        let entries = WalkDir::new(&top)
            .min_depth(1)
            .into_iter()
            .filter_entry(|entry| keep(&relative(entry.path())));

        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error)
                    if error.io_error().map(io::Error::kind) == Some(ErrorKind::NotFound) =>
                {
                    continue;
                }
                Err(error) => {
                    let path = error.path().unwrap_or(&top).to_owned();
                    // NOTE: The `Display` of a walkdir error leaves out the error of the OS, and `into_io_error` keeps it.
                    let other = io::Error::other(error.to_string());
                    return Err(Error::Read {
                        error: error.into_io_error().unwrap_or(other),
                        path,
                    });
                }
            };
            if !entry.file_type().is_dir() {
                files.push(folder.join(relative(entry.path())));
            }
        }
        files.sort();

        Ok(files)
    }

    /// Whether the file at `path`, relative to the root, holds `bytes`. A CRLF line end counts as LF, so that a checkout with `core.autocrlf` stays in sync.
    pub(crate) fn holds(&self, path: &Path, bytes: &[u8]) -> Result<bool, Error> {
        let lf = |bytes: &[u8]| -> Vec<u8> {
            let crlf = |index: usize| bytes[index] == b'\r' && bytes.get(index + 1) == Some(&b'\n');
            (0..bytes.len())
                .filter(|index| !crlf(*index))
                .map(|index| bytes[index])
                .collect()
        };

        Ok(self
            .read(path)?
            .is_some_and(|disk| disk == bytes || lf(&disk) == lf(bytes)))
    }

    /// Finds the root, and reads the config file and the lock file there. The root is the folder that `PATTERNED_ROOT` names, else the current folder. Fails as `new` does.
    pub(crate) fn locate(release: &Version) -> Result<Self, Error> {
        let root = match env::var_os(ROOT) {
            Some(root) => {
                let path = PathBuf::from(root);
                if !path.is_dir() {
                    return Err(Error::Root { path });
                }
                path
            }
            None => env::current_dir().map_err(|error| Error::Read {
                error,
                path: PathBuf::from("."),
            })?,
        };

        Self::new(root, release)
    }

    /// The project at the root `root`, with its config file and its lock file. Fails when a release newer than `release` wrote the lock file.
    pub(crate) fn new(root: PathBuf, release: &Version) -> Result<Self, Error> {
        let mut project = Self {
            config: None,
            lock: None,
            root,
        };

        let lock = project
            .read_text(Path::new(Lock::FILE))?
            .filter(|text| !text.trim().is_empty());

        // NOTE: The release comes before the rest of both files, because a newer release can change their formats.
        if let Some(text) = &lock
            && let Ok(LockRelease { patterned }) = LockRelease::parse(text)
            && patterned > *release
        {
            return Err(Error::NewerRelease {
                lock: patterned,
                own: release.clone(),
            });
        }

        project.config = project
            .read_text(Path::new(Config::FILE))?
            .map(|text| Config::parse(&text))
            .transpose()?;

        project.lock = lock
            .map(|text| Lock::parse(&text).map_err(|error| Error::BrokenLock { error }))
            .transpose()?;

        Ok(project)
    }

    /// The bytes of the file at `path`, relative to the root, or `None` when the file does not exist. An empty folder counts as a missing file, because `sync` replaces it. Fails for each other path that is no regular file, for example a folder with files, a device or a FIFO, also behind a link.
    pub(crate) fn read(&self, path: &Path) -> Result<Option<Vec<u8>>, Error> {
        let full = self.root.join(path);
        let read = |error| Error::Read {
            error,
            path: path.to_owned(),
        };

        match fs::metadata(&full) {
            Ok(metadata) if metadata.is_file() => fs::read(full).map(Some).map_err(read),
            Ok(metadata)
                if metadata.is_dir()
                    && fs::read_dir(&full).is_ok_and(|mut entries| entries.next().is_none()) =>
            {
                Ok(None)
            }
            Ok(_) => Err(read(io::Error::new(
                ErrorKind::InvalidInput,
                "the path names no regular file",
            ))),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(read(error)),
        }
    }

    fn read_text(&self, path: &Path) -> Result<Option<String>, Error> {
        Ok(self
            .read(path)?
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
    }

    /// Each file that `sync` deletes: a file in the folder of the rules files, or a shipped file of the skill folder, that `sync` does not generate.
    pub(crate) fn stale(&self, generated: &Generated) -> Result<Vec<PathBuf>, Error> {
        let mut files = self.files(Path::new(RULES), |_| true)?;
        files.extend(self.files(Path::new(SKILL), |path| SkillPath::new(path).is_shipped())?);
        files.retain(|path| !generated.files.contains_key(path));

        Ok(files)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use tempfile::TempDir;

    use super::Project;
    use crate::source::Source;

    #[cfg(unix)]
    #[test]
    fn verbatim_project_files() {
        use std::os::unix::fs::PermissionsExt;

        let root = TempDir::new().unwrap();
        for path in ["rules/a.md", "rules/skip/b.md", "rules/sub/c.md"] {
            let path = root.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let project = Project::new(root.path().to_owned(), &Source::fixture().release).unwrap();
        let files = |folder: &str| {
            project
                .files(Path::new(folder), |path| path != Path::new("skip"))
                .map_err(|error| error.to_string())
        };

        assert_eq!(
            files("rules"),
            Ok(vec![
                PathBuf::from("rules/a.md"),
                PathBuf::from("rules/sub/c.md")
            ]),
        );
        assert_eq!(files("missing"), Ok(vec![]));

        let sub = root.path().join("rules/sub");
        fs::set_permissions(&sub, fs::Permissions::from_mode(0o000)).unwrap();
        let unreadable = files("rules");
        fs::set_permissions(&sub, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            unreadable,
            Err(format!(
                "read {}: Permission denied (os error 13)",
                sub.display()
            )),
        );
    }

    #[test]
    fn verbatim_project_read() {
        let root = TempDir::new().unwrap();
        fs::write(root.path().join("a.md"), "A").unwrap();
        fs::create_dir(root.path().join("empty")).unwrap();
        fs::create_dir(root.path().join("folder")).unwrap();
        fs::write(root.path().join("folder/b.md"), "B").unwrap();
        let project = Project::new(root.path().to_owned(), &Source::fixture().release).unwrap();
        let read = |path: &str| {
            project
                .read(Path::new(path))
                .map_err(|error| error.to_string())
        };

        assert_eq!(read("a.md"), Ok(Some(b"A".to_vec())));
        assert_eq!(read("missing.md"), Ok(None));
        assert_eq!(read("empty"), Ok(None));
        assert_eq!(
            read("a.md/x"),
            Err("read a.md/x: Not a directory (os error 20)".to_owned()),
        );
        assert_eq!(
            read("folder"),
            Err("read folder: the path names no regular file".to_owned()),
        );
    }
}
