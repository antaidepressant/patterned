use std::collections::HashMap;
use std::io::{self, ErrorKind::InvalidData};
use std::path::Path;
use std::{fs, str};

use strum::IntoEnumIterator;
use walkdir::WalkDir;

use crate::config::Config;
use crate::error::Error;
use crate::item::{Id, Item, Kind};

/// The items in the folder `library/` of a skill folder, sorted by kind and by id.
#[derive(Debug)]
pub struct Library {
    items: Vec<Item>,
}

impl Library {
    /// The name of the folder of the item files in a skill folder.
    pub const FOLDER: &str = "library";

    /// Adds the item file `<skill>/library/<relative>` with the text `text`. `exists` tells whether a path relative to `skill` exists.
    fn add(
        &mut self,
        skill: &Path,
        relative: &Path,
        text: &str,
        exists: impl Fn(&Path) -> bool,
    ) -> Result<(), Error> {
        let path = skill.join(Self::FOLDER).join(relative);

        let item = Item::parse(relative, text).map_err(|error| Error::Item {
            error,
            path: path.clone(),
        })?;

        if let Some(example) = item.example_path() {
            let indicator = item.ecosystem.example_indicator();
            if !exists(&indicator.map_or_else(|| example.clone(), |file| example.join(file))) {
                return Err(Error::MissingExample {
                    path: skill.join(example),
                });
            }
        }

        self.check_ids(&item, &path)?;
        self.items.push(item);

        Ok(())
    }

    fn check_ids(&self, item: &Item, path: &Path) -> Result<(), Error> {
        if self.get(item.kind, &item.id).is_some() {
            return Err(Error::DuplicateId {
                id: item.id.clone(),
                kind: item.kind,
                path: path.to_owned(),
            });
        }

        if let Some(group) = item.id.group()
            && let Some(topic) = self
                .items
                .iter()
                .filter(|other| other.id.group() == Some(group))
                .find_map(|other| other.topic.filter(|topic| Some(*topic) != item.topic))
        {
            return Err(Error::GroupTopic {
                group: group.to_owned(),
                path: path.to_owned(),
                topic,
            });
        }

        Ok(())
    }

    /// The item of the kind `kind` with the id `id`.
    pub fn get(&self, kind: Kind, id: &Id) -> Option<&Item> {
        self.items
            .iter()
            .find(|item| item.kind == kind && item.id == *id)
    }

    /// Each item of the library.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Parses and checks each item file among `files`: the files of a skill folder, each with its path relative to that folder. The other files count only for the check of the executable examples.
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use patterned_format::Library;
    ///
    /// let item = r#"---
    /// description: A pattern.
    /// ecosystem: rust
    /// example: testing
    /// version: 1
    /// ---
    ///
    /// ## A
    ///
    /// 1. A rule.
    ///
    /// ### Review
    ///
    /// None.
    /// "#;
    /// let item = (Path::new("library/patterns/a-rust.md"), item.as_bytes());
    /// let example = (Path::new("examples-rust/pattern/a-rust/Cargo.toml"), "".as_bytes());
    ///
    /// let library = Library::parse(&[item, example]).unwrap();
    /// assert_eq!(library.items()[0].id.as_str(), "a-rust");
    ///
    /// assert_eq!(
    ///     Library::parse(&[item]).unwrap_err().to_string(),
    ///     "examples-rust/pattern/a-rust: the executable example does not exist",
    /// );
    /// ```
    pub fn parse(files: &[(&Path, &[u8])]) -> Result<Self, Error> {
        let mut library = Self { items: Vec::new() };
        let exists = |path: &Path| files.iter().any(|(file, _)| file.starts_with(path));

        for (file, bytes) in files {
            let Ok(relative) = file.strip_prefix(Self::FOLDER) else {
                continue;
            };

            let text = str::from_utf8(bytes).map_err(|_| Error::Read {
                error: InvalidData.into(),
                path: file.to_path_buf(),
            })?;

            library.add(Path::new(""), relative, text, exists)?;
        }

        Ok(library.sorted())
    }

    /// Reads and checks each item file in `<skill>/library/`. Files and folders whose names start with `.` do not count.
    pub fn read(skill: &Path) -> Result<Self, Error> {
        let folder = skill.join(Self::FOLDER);
        let mut library = Self { items: Vec::new() };

        let entries = WalkDir::new(&folder)
            .follow_links(true)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|entry| {
                entry.depth() == 0 || !entry.file_name().to_string_lossy().starts_with('.')
            });

        for entry in entries {
            let entry = entry.map_err(|error| {
                let path = error.path().unwrap_or(&folder).to_owned();
                // NOTE: The `Display` of a walkdir error leaves out the error of the OS, and `into_io_error` keeps it.
                let other = io::Error::other(error.to_string());
                Error::Read {
                    error: error.into_io_error().unwrap_or(other),
                    path,
                }
            })?;

            if entry.file_type().is_dir() {
                continue;
            }

            let path = entry.path();
            let text = fs::read_to_string(path).map_err(|error| Error::Read {
                error,
                path: path.to_owned(),
            })?;
            let relative = path.strip_prefix(&folder).unwrap_or(path);
            library.add(skill, relative, &text, |path| skill.join(path).exists())?;
        }

        Ok(library.sorted())
    }

    /// The items that `config` selects, in the order of the kinds and then of the file.
    pub fn select(&self, config: &Config) -> Result<Vec<&Item>, Error> {
        let mut groups = HashMap::new();
        let mut items = Vec::new();

        for kind in Kind::iter() {
            for id in config.ids(kind) {
                let item = self.get(kind, id).ok_or_else(|| Error::UnknownId {
                    id: id.clone(),
                    kind,
                })?;

                if let Some(group) = item.id.group()
                    && let Some(first) = groups.insert(group, &item.id)
                {
                    return Err(Error::GroupClash {
                        first: first.clone(),
                        group: group.to_owned(),
                        second: item.id.clone(),
                    });
                }

                items.push(item);
            }
        }

        Ok(items)
    }

    fn sorted(mut self) -> Self {
        self.items
            .sort_by(|a, b| (a.kind, &a.id).cmp(&(b.kind, &b.id)));

        self
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Library;
    use crate::config::Config;
    use crate::item::Item;

    const ITEM: &str =
        "---\ndescription: A choice.\necosystem: rust\nversion: 1\n---\n\n# Title\n\n1. A rule.\n";

    impl Library {
        fn fixture(paths: &[&str]) -> Self {
            let items = paths
                .iter()
                .map(|path| Item::parse(Path::new(path), ITEM).unwrap())
                .collect();
            Self { items }
        }
    }

    #[test]
    fn verbatim_library_check_ids() {
        let library = Library::fixture(&["choices/docs/g/a-rust.md", "choices/docs/b-rust.md"]);
        let check = |path| {
            let path = Path::new(path);
            library
                .check_ids(&Item::parse(path, ITEM).unwrap(), path)
                .map_err(|error| error.to_string())
        };

        assert_eq!(check("choices/docs/g/c-rust.md"), Ok(()));
        assert_eq!(
            check("choices/code-style/g/c-rust.md"),
            Err("choices/code-style/g/c-rust.md: the group `g` also exists in the topic `docs`: a group name must be unique across the topics".to_owned()),
        );
        assert_eq!(
            check("choices/testing/b-rust.md"),
            Err("choices/testing/b-rust.md: a second choice has the id `b-rust`".to_owned()),
        );
    }

    // NOTE: A unit test and not a doctest, against rule 3 of `verbatim-tests-rust`: a doctest cannot build a `Library` without files on disk.
    #[test]
    fn verbatim_library_select() {
        let library = Library::fixture(&[
            "choices/code-style/mod-files/mod-rs-rust.md",
            "choices/code-style/mod-files/self-named-rust.md",
            "choices/docs/terse-docs-rust.md",
        ]);
        let select = |text| {
            library
                .select(&Config::parse(text).unwrap())
                .map(|items| {
                    items
                        .iter()
                        .map(|item| item.id.as_str())
                        .collect::<Vec<_>>()
                })
                .map_err(|error| error.to_string())
        };

        assert_eq!(
            select(r#"choices = ["terse-docs-rust", "mod-files/mod-rs-rust"]"#),
            Ok(vec!["terse-docs-rust", "mod-files/mod-rs-rust"]),
        );
        assert_eq!(
            select(r#"choices = ["mod-files/self-named-rust", "mod-files/mod-rs-rust"]"#),
            Err("patterned.toml: `mod-files/self-named-rust` and `mod-files/mod-rs-rust` are choices of the group `mod-files`: select at most one".to_owned()),
        );
        assert_eq!(
            select(r#"patterns = ["terse-docs-rust"]"#),
            Err("patterned.toml: the library has no pattern `terse-docs-rust`".to_owned()),
        );
    }
}
