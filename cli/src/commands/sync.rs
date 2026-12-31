mod changes;

use std::fs;
use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;

use patterned_format::Lock;

use self::changes::Changes;
use super::Command;
use crate::error::Error;
use crate::generated::{Generated, RULES, SKILL};
use crate::project::Project;
use crate::source::Source;

/// The command `sync`.
pub(super) struct Sync {
    pub(super) project: Project,
    pub(super) source: Source,
}

impl Project {
    /// Deletes the file at `path`, relative to the root, and then each parent folder that is empty after it, up to the folder of the rules files or the skill folder.
    fn delete(&self, path: &Path) -> Result<(), Error> {
        let delete = |error, path: &Path| Error::Delete {
            error,
            path: path.to_owned(),
        };
        fs::remove_file(self.root.join(path)).map_err(|error| delete(error, path))?;

        let tops = [Path::new(RULES), Path::new(SKILL)];
        for folder in path.ancestors().skip(1) {
            if tops.contains(&folder) || !tops.iter().any(|top| folder.starts_with(top)) {
                break;
            }
            let empty = fs::read_dir(self.root.join(folder))
                .map_err(|error| delete(error, folder))?
                .next()
                .is_none();
            if !empty {
                break;
            }
            fs::remove_dir(self.root.join(folder)).map_err(|error| delete(error, folder))?;
        }

        Ok(())
    }

    /// Writes the file at `path`, relative to the root, when it does not hold `bytes`, and replaces an empty folder there. Fails for a path behind a symbolic link, and for a file with a second hard link.
    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), Error> {
        if self.holds(path, bytes)? {
            return Ok(());
        }

        self.check_links(path)?;

        let full = self.root.join(path);
        let write = |error| Error::Write {
            error,
            path: path.to_owned(),
        };

        match fs::symlink_metadata(&full) {
            Ok(metadata) if metadata.is_dir() => fs::remove_dir(&full).map_err(write)?,
            #[cfg(unix)]
            Ok(metadata) if std::os::unix::fs::MetadataExt::nlink(&metadata) > 1 => {
                return Err(Error::HardLink {
                    path: path.to_owned(),
                });
            }
            _ => {}
        }

        if let Some(folder) = full.parent() {
            fs::create_dir_all(folder).map_err(write)?;
        }

        fs::write(&full, bytes).map_err(write)
    }
}

impl Command for Sync {
    /// Deletes each stale file, writes each generated file, prints the texts of each changed item, and then writes the lock file.
    fn apply(self) -> Result<ExitCode, Error> {
        let Self { project, source } = self;
        project.check_lock(&source)?;
        let items = source.library.select(project.config()?)?;
        let generated = Generated::new(&source, &items);
        let stale = project.stale(&generated)?;
        project.check_source(&source, &stale)?;

        // NOTE: The deletes come before the writes: on a file system that ignores case, a stale `Docs.md` is the same file as a generated `docs.md`.
        for path in stale {
            project.delete(&path)?;
        }

        let lock = Path::new(Lock::FILE);
        for (path, bytes) in &generated.files {
            if path != lock {
                project.write(path, bytes)?;
            }
        }

        let mut stdout = io::stdout().lock();
        write!(
            stdout,
            "{}",
            Changes::new(&source.library, &items, project.lock.as_ref())
        )
        .and_then(|()| stdout.flush())
        .map_err(|error| Error::Print { error })?;

        if let Some(bytes) = generated.files.get(lock) {
            project.write(lock, bytes)?;
        }

        Ok(ExitCode::SUCCESS)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use tempfile::TempDir;

    use crate::project::Project;
    use crate::source::Source;

    #[cfg(unix)]
    #[test]
    fn verbatim_project_write() {
        let root = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        let target = outside.path().join("o.md");
        fs::write(&target, "outside").unwrap();
        std::os::unix::fs::symlink(&target, root.path().join("soft.md")).unwrap();
        fs::hard_link(&target, root.path().join("hard.md")).unwrap();
        let project = Project::new(root.path().to_owned(), &Source::fixture().release).unwrap();
        let write = |path: &str| {
            project
                .write(Path::new(path), b"new")
                .map_err(|error| error.to_string())
        };

        fs::create_dir(root.path().join("empty.md")).unwrap();

        assert_eq!(write("folder/new.md"), Ok(()));
        assert_eq!(write("empty.md"), Ok(()));
        assert_eq!(
            fs::read_to_string(root.path().join("empty.md")).unwrap(),
            "new"
        );
        assert_eq!(
            write("soft.md"),
            Err("soft.md is a symbolic link: patterned follows no link in the files and folders that `sync` writes".to_owned()),
        );
        assert_eq!(
            write("hard.md"),
            Err(
                "hard.md has a second hard link: patterned writes no file that another path shares"
                    .to_owned()
            ),
        );
        assert_eq!(fs::read_to_string(target).unwrap(), "outside");
    }
}
