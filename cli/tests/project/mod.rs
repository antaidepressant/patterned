use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;
use walkdir::WalkDir;

/// A temporary project folder.
pub(crate) struct Project {
    pub(crate) folder: TempDir,
}

impl Project {
    pub(crate) fn exists(&self, path: &str) -> bool {
        self.path(path).exists()
    }

    /// Each file of the project, with its bytes.
    pub(crate) fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        WalkDir::new(self.folder.path())
            .into_iter()
            .map(Result::unwrap)
            .filter(|entry| entry.file_type().is_file())
            .map(|entry| {
                let path = entry.path().strip_prefix(self.folder.path()).unwrap();
                (path.to_owned(), fs::read(entry.path()).unwrap())
            })
            .collect()
    }

    /// Creates the path `path` of the project as a symbolic link to `target`.
    #[cfg(unix)]
    pub(crate) fn link(&self, path: &str, target: &Path) {
        let path = self.path(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(target, path).unwrap();
    }

    /// A project with the files `files`, each with its path and its text.
    pub(crate) fn new(files: &[(&str, &str)]) -> Self {
        let folder = TempDir::new().unwrap();
        let project = Self { folder };
        for (path, text) in files {
            project.write(path, text);
        }

        project
    }

    /// The exit status, the output and the errors of `command`.
    pub(crate) fn output(&self, command: &mut Command) -> (bool, String, String) {
        let output = command.output().unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();

        (
            output.status.success(),
            text(output.stdout),
            text(output.stderr),
        )
    }

    pub(crate) fn path(&self, path: &str) -> PathBuf {
        self.folder.path().join(path)
    }

    /// The path of each file of the project below the folder `folder`.
    pub(crate) fn paths(&self, folder: &str) -> Vec<PathBuf> {
        let files = self.files().into_keys();
        files.filter(|path| path.starts_with(folder)).collect()
    }

    pub(crate) fn read(&self, path: &str) -> String {
        fs::read_to_string(self.path(path)).unwrap()
    }

    /// Runs `patterned <command>` with `PATTERNED_ROOT` at the root of the project, and returns its exit status, its output and its errors.
    pub(crate) fn run(&self, command: &str) -> (bool, String, String) {
        self.output(
            Command::new(env!("CARGO_BIN_EXE_patterned"))
                .arg(command)
                .env("PATTERNED_ROOT", self.folder.path()),
        )
    }

    /// Runs `patterned <command>` in the subfolder `folder` of the project, without `PATTERNED_ROOT`, so that `patterned` finds the root itself.
    pub(crate) fn run_in(&self, folder: &str, command: &str) -> (bool, String, String) {
        self.output(
            Command::new(env!("CARGO_BIN_EXE_patterned"))
                .arg(command)
                .current_dir(self.path(folder))
                .env_remove("PATTERNED_ROOT"),
        )
    }

    pub(crate) fn write(&self, path: &str, text: &str) {
        let path = self.path(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}
