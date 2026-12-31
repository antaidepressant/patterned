mod frontmatter;
mod index;
mod overview;
mod topic_file;

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use patterned_format::{Item, Lock};

use self::index::Index;
use self::overview::Overview;
use self::topic_file::TopicFile;
use crate::source::Source;

/// The rule `patterned.md`.
pub(crate) const RULE: &str = ".claude/rules/patterned.md";
/// The folder of the rules files that `sync` generates. `sync` deletes each other file in it.
pub(crate) const RULES: &str = ".claude/rules/patterned";
/// The skill folder.
pub(crate) const SKILL: &str = ".claude/skills/patterned";

/// The files that `sync` writes into a project, each with its path relative to the root.
pub(crate) struct Generated {
    pub(crate) files: BTreeMap<PathBuf, Vec<u8>>,
}

/// The link to the item file of an item, from a folder that `from` names.
struct ItemLink<'a> {
    from: &'static str,
    item: &'a Item,
}

impl Generated {
    /// The files for the selected items `items`.
    pub(crate) fn new(source: &Source, items: &[&Item]) -> Self {
        let mut files = BTreeMap::new();

        let skill = Path::new(SKILL);

        for (path, bytes) in source.files {
            files.insert(skill.join(path), bytes.to_vec());
        }

        files.insert(
            skill.join(Index::FILE),
            Index::new(&source.library).to_string().into_bytes(),
        );

        files.insert(PathBuf::from(RULE), source.rule.as_bytes().to_vec());

        let rules = Path::new(RULES);

        for topic_file in TopicFile::all(items) {
            files.insert(
                rules.join(topic_file.file_name()),
                topic_file.to_string().into_bytes(),
            );
        }

        if let Some(overview) = Overview::new(items) {
            files.insert(
                rules.join(Overview::FILE),
                overview.to_string().into_bytes(),
            );
        }

        let lock = Lock::new(source.release.clone(), items.iter().copied());
        files.insert(PathBuf::from(Lock::FILE), lock.to_string().into_bytes());

        Self { files }
    }
}

impl<'a> ItemLink<'a> {
    /// The link from the index `index.md` in the skill folder.
    fn from_index(item: &'a Item) -> Self {
        Self { from: "", item }
    }

    /// The link from a rules file in the folder of the rules files.
    fn from_rules(item: &'a Item) -> Self {
        Self {
            from: "../../skills/patterned/",
            item,
        }
    }
}

impl fmt::Display for ItemLink<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}library", self.from)?;
        for part in &self.item.path {
            write!(f, "/{}", part.to_string_lossy())?;
        }

        Ok(())
    }
}
