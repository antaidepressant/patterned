use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use patterned_format::{Config, Ecosystem};
use strum::IntoEnumIterator;

use super::Project;
use crate::error::Error;
use crate::generated::{RULE, SKILL};
use crate::source::Source;

impl Project {
    /// Fails when the file or the folder at `path`, relative to the root, or one of its parent folders below the root is a symbolic link. Only a skill folder that links to a skill source passes.
    pub(crate) fn check_links(&self, path: &Path) -> Result<(), Error> {
        let mut prefix = PathBuf::new();

        for part in path {
            prefix.push(part);
            match fs::symlink_metadata(self.root.join(&prefix)) {
                Ok(metadata) if metadata.file_type().is_symlink() => {
                    if prefix != Path::new(SKILL) || !self.is_source() {
                        return Err(Error::Link { path: prefix });
                    }
                }
                Ok(_) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
                Err(error) => {
                    return Err(Error::Read {
                        error,
                        path: prefix,
                    });
                }
            }
        }

        Ok(())
    }

    /// Fails when the skill folder is a skill source and differs from the skill that `source` embeds, or holds a file that `source` does not know. When that skill folder is no link, the rule is a source, too.
    pub(crate) fn check_source(&self, source: &Source, stale: &[PathBuf]) -> Result<(), Error> {
        if !self.is_source() {
            return Ok(());
        }

        let linked = fs::symlink_metadata(self.root.join(SKILL))
            .is_ok_and(|metadata| metadata.file_type().is_symlink());

        if !linked && !self.holds(Path::new(RULE), source.rule.as_bytes())? {
            return Err(Error::Outdated { path: RULE.into() });
        }

        if let Some(path) = stale.iter().find(|path| path.starts_with(SKILL)) {
            return Err(Error::Outdated { path: path.clone() });
        }

        for (path, bytes) in source.files {
            let path = Path::new(SKILL).join(path);
            if !self.holds(&path, bytes)? {
                return Err(Error::Outdated { path });
            }
        }

        Ok(())
    }

    /// Whether the skill folder is a skill source of patterned: it holds `examples-<ecosystem>/patterned.toml`, the selection of the executable examples, which `sync` never writes.
    fn is_source(&self) -> bool {
        Ecosystem::iter().any(|ecosystem| {
            self.root
                .join(SKILL)
                .join(format!("examples-{ecosystem}"))
                .join(Config::FILE)
                .is_file()
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use tempfile::TempDir;

    use crate::generated::{RULE, SKILL};
    use crate::project::Project;
    use crate::source::Source;

    /// The selection of the executable examples, which marks a skill source.
    const MARKER: &str = "examples-rust/patterned.toml";

    // NOTE: A unit test and not an integration test, because the link exception needs a skill source other than the one of this repository.
    #[cfg(unix)]
    #[test]
    fn verbatim_project_check_links() {
        let source = TempDir::new().unwrap();
        let other = TempDir::new().unwrap();
        let root = TempDir::new().unwrap();
        let marker = source.path().join(SKILL).join(MARKER);
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(marker, "").unwrap();
        fs::create_dir_all(root.path().join(".claude/skills")).unwrap();
        fs::write(root.path().join(".claude/rules"), "").unwrap();
        let project = Project::new(root.path().to_owned(), &Source::fixture().release).unwrap();
        let check = |target: &Path, path: &str| {
            let link = root.path().join(SKILL);
            let _ = fs::remove_file(&link);
            std::os::unix::fs::symlink(target, link).unwrap();
            project
                .check_links(Path::new(path))
                .map_err(|error| error.to_string())
        };

        assert_eq!(
            check(
                &source.path().join(SKILL),
                ".claude/skills/patterned/SKILL.md"
            ),
            Ok(())
        );
        assert_eq!(
            check(other.path(), ".claude/skills/patterned/SKILL.md"),
            Err(".claude/skills/patterned is a symbolic link: patterned follows no link in the files and folders that `sync` writes".to_owned()),
        );
        assert_eq!(check(other.path(), "missing/file.md"), Ok(()));
        assert_eq!(
            check(other.path(), ".claude/rules/patterned"),
            Err("read .claude/rules/patterned: Not a directory (os error 20)".to_owned()),
        );
    }

    // NOTE: A unit test and not an integration test, because the guard needs a skill source other than the one of this repository.
    #[cfg(unix)]
    #[test]
    fn verbatim_project_check_source() {
        let source = Source::fixture();
        let repository = TempDir::new().unwrap();
        let write = |root: &Path, path: &str, bytes: &[u8]| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        };
        write(repository.path(), RULE, source.rule.as_bytes());
        write(repository.path(), &format!("{SKILL}/{MARKER}"), b"");
        for (path, bytes) in source.files {
            write(repository.path(), &format!("{SKILL}/{path}"), bytes);
        }

        let linked = TempDir::new().unwrap();
        write(linked.path(), RULE, b"# Other rule\n");
        fs::create_dir_all(linked.path().join(".claude/skills")).unwrap();
        let skill = repository.path().join(SKILL);
        std::os::unix::fs::symlink(&skill, linked.path().join(SKILL)).unwrap();
        let copied = TempDir::new().unwrap();
        write(copied.path(), RULE, b"# Other rule\n");
        write(
            copied.path(),
            &format!("{SKILL}/SKILL.md"),
            b"# Other skill\n",
        );

        let check = |root: &Path, stale: &[PathBuf]| {
            Project::new(root.to_owned(), &source.release)
                .unwrap()
                .check_source(&source, stale)
                .map_err(|error| error.to_string())
        };
        let outdated = |path: &str| {
            Err(format!(
                "{path} differs from the state that this binary embeds: build the binary again, for example with `cargo run -p patterned -- sync`"
            ))
        };

        assert_eq!(check(repository.path(), &[]), Ok(()));
        assert_eq!(check(linked.path(), &[]), Ok(()));
        assert_eq!(check(copied.path(), &[]), Ok(()));
        assert_eq!(
            check(repository.path(), &[Path::new(SKILL).join("old.md")]),
            outdated(".claude/skills/patterned/old.md"),
        );
        write(&skill, "SKILL.md", b"# Changed\r\n");
        assert_eq!(
            check(linked.path(), &[]),
            outdated(".claude/skills/patterned/SKILL.md")
        );
        write(&skill, "SKILL.md", b"# Skill\r\n");
        write(repository.path(), RULE, b"# Changed\n");
        assert_eq!(check(repository.path(), &[]), outdated(RULE));
        assert_eq!(check(linked.path(), &[]), Ok(()));
    }
}
