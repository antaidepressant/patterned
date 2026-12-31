use std::collections::BTreeSet;
use std::process::ExitCode;

use patterned_format::{Id, Kind};
use similar::TextDiff;
use strum::IntoEnumIterator;

use super::Command;
use crate::error::Error;
use crate::generated::Generated;
use crate::project::Project;
use crate::source::Source;

/// The command `check`.
pub(super) struct Check {
    pub(super) project: Project,
    pub(super) source: Source,
}

impl Check {
    /// Each difference between the project and the state that `sync` produces.
    fn failures(&self) -> Result<Vec<String>, Error> {
        let Self { project, source } = self;
        project.check_lock(source)?;
        let config = project.config()?;
        let items = source.library.select(config)?;
        let generated = Generated::new(source, &items);
        let stale = project.stale(&generated)?;
        project.check_source(source, &stale)?;
        let mut failures = Vec::new();

        for kind in Kind::iter() {
            let selected: BTreeSet<&Id> = config.ids(kind).iter().collect();
            let locked: BTreeSet<&Id> = project
                .lock
                .iter()
                .flat_map(|lock| lock.versions(kind).keys())
                .collect();
            for id in selected.difference(&locked) {
                failures.push(format!(
                    "patterned.toml selects the {kind} `{id}`, but patterned.lock does not hold it"
                ));
            }
            for id in locked.difference(&selected) {
                failures.push(format!(
                    "patterned.lock holds the {kind} `{id}`, but patterned.toml does not select it"
                ));
            }
        }

        for item in &items {
            if let Some(locked) = project
                .lock
                .as_ref()
                .and_then(|lock| lock.versions(item.kind).get(&item.id))
                && *locked != item.version
            {
                failures.push(format!(
                    "patterned.lock holds version {locked} of the {} `{}`, but the library has version {}",
                    item.kind,
                    item.id,
                    item.version,
                ));
            }
        }

        for (path, bytes) in &generated.files {
            if project.holds(path, bytes)? {
                continue;
            }
            let Some(disk) = project.read(path)? else {
                failures.push(format!("{} does not exist", path.display()));
                continue;
            };
            let (old, new) = (
                String::from_utf8_lossy(&disk),
                String::from_utf8_lossy(bytes),
            );
            let name = path.display().to_string();
            let diff = TextDiff::from_lines(&old, &new)
                .unified_diff()
                .header(&name, &format!("{name} (sync)"))
                .to_string();
            failures.push(format!("{name} differs from the file of sync:\n{diff}"));
        }

        for path in stale {
            failures.push(format!(
                "{} is no file of sync, and sync deletes it",
                path.display()
            ));
        }

        Ok(failures)
    }
}

impl Command for Check {
    /// Prints each difference between the project and the state that `sync` produces, and fails when one exists. Without a difference, it prints that the project is in sync.
    fn apply(self) -> Result<ExitCode, Error> {
        let failures = self.failures()?;

        if failures.is_empty() {
            println!("The project is in sync with patterned.toml.");
            return Ok(ExitCode::SUCCESS);
        }

        for failure in &failures {
            println!("{failure}");
        }

        println!("Run `patterned sync` to bring the project to the state of patterned.toml.");

        Ok(ExitCode::FAILURE)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::{Check, Command as _};
    use crate::commands::sync::Sync;
    use crate::project::Project;
    use crate::source::Source;

    // NOTE: A unit test and not an integration test, because each item of the library of this repository has version 1, so that no locked version is lower.
    #[test]
    fn verbatim_check_failures() {
        let root = TempDir::new().unwrap();
        fs::write(
            root.path().join("patterned.toml"),
            "choices = [\"c-rust\"]\n",
        )
        .unwrap();
        let project = || Project::new(root.path().to_owned(), &Source::fixture().release).unwrap();
        let sync = Sync {
            project: project(),
            source: Source::fixture(),
        };
        assert!(sync.apply().is_ok());
        let lock = root.path().join("patterned.lock");
        let text = fs::read_to_string(&lock).unwrap();
        fs::write(&lock, text.replace("c-rust = 3", "c-rust = 2")).unwrap();

        let check = Check {
            project: project(),
            source: Source::fixture(),
        };

        assert_eq!(
            check
                .failures()
                .map_err(|error| error.to_string()),
            Ok(vec![
                "patterned.lock holds version 2 of the choice `c-rust`, but the library has version 3".to_owned(),
                format!(
                    "patterned.lock differs from the file of sync:\n--- patterned.lock\n+++ patterned.lock (sync)\n@@ -1,4 +1,4 @@\n patterned = \"{}\"\n \n [choices]\n-c-rust = 2\n+c-rust = 3\n",
                    env!("CARGO_PKG_VERSION"),
                ),
            ]),
        );
    }
}
