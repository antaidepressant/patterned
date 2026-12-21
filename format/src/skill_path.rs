use std::path::Path;

use strum::IntoEnumIterator;

use crate::config::Config;
use crate::item::Ecosystem;

/// A path in a skill folder, relative to that folder.
#[derive(Clone, Copy, Debug)]
pub struct SkillPath<'a>(&'a Path);

impl<'a> SkillPath<'a> {
    /// Whether the file or the folder belongs to the skill that patterned ships. A name that starts with `.` does not belong to it. In the folder `examples-<ecosystem>/`, the file `.gitignore` belongs to it, but the selection `patterned.toml` and the folder of the build output, for example `target`, do not.
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use patterned_format::SkillPath;
    ///
    /// let shipped = |path| SkillPath::new(Path::new(path)).is_shipped();
    ///
    /// assert!(shipped("library/choices/docs/writing-style/ste.md"));
    /// assert!(shipped("library/choices/code-style/target/wasm-rust.md"));
    /// assert!(shipped("examples-rust/.gitignore"));
    /// assert!(shipped("examples-rust/pattern/config-static-rust/patterned.toml"));
    /// assert!(!shipped("examples-rust/target/debug/build"));
    /// assert!(!shipped("examples-rust/patterned.toml"));
    /// assert!(!shipped("library/.gitignore"));
    /// ```
    pub fn is_shipped(self) -> bool {
        let parts: Vec<&str> = self
            .0
            .iter()
            .map(|part| part.to_str().unwrap_or_default())
            .collect();

        let examples = parts
            .first()
            .and_then(|folder| folder.strip_prefix("examples-"))
            .and_then(|name| Ecosystem::iter().find(|ecosystem| ecosystem.name() == name));

        match (examples, parts.as_slice()) {
            (Some(_), [_, ".gitignore"]) => true,
            (Some(_), [_, file]) if *file == Config::FILE => false,
            (Some(ecosystem), [_, folder, ..]) if ecosystem.example_output() == Some(*folder) => {
                false
            }
            (_, parts) => !parts.iter().any(|part| part.starts_with('.')),
        }
    }

    pub fn new(path: &'a Path) -> Self {
        Self(path)
    }
}
