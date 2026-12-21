mod body;
mod changelog;
mod comments;
mod document;
mod error;
mod frontmatter;
mod id;
mod kebab_case;
mod kind;
mod path;
mod section;
mod sections;

use std::num::NonZeroU8;
use std::path::{Path, PathBuf};

use self::body::Body;
use self::changelog::Changelog;
use self::document::Document;
use self::frontmatter::Frontmatter;
use self::path::ItemPath;
use crate::topic::Topic;

pub use self::error::ItemError;
pub use self::frontmatter::{Ecosystem, Example};
pub use self::id::Id;
pub use self::kind::Kind;
pub use self::section::Section;

/// An item file of the library: a choice, a pattern or a layer.
#[derive(Debug)]
pub struct Item {
    changelog: Changelog,
    /// The value of the key `description`.
    pub description: String,
    /// The value of the key `ecosystem`.
    pub ecosystem: Ecosystem,
    /// The value of the key `example`.
    pub example: Option<Example>,
    /// The id of the item.
    pub id: Id,
    /// The text of each entry of the intro, without HTML comments.
    pub intro: Vec<String>,
    /// The kind of the item.
    pub kind: Kind,
    /// The path of the item file, relative to the folder `library/`.
    pub path: PathBuf,
    sections: Vec<(Section, String)>,
    /// The H1 title.
    pub title: String,
    /// The topic of a choice.
    pub topic: Option<Topic>,
    /// The value of the key `version`.
    pub version: NonZeroU8,
}

impl Item {
    /// The changelog texts in ascending order, each with its version.
    pub fn changelog(&self) -> &[(NonZeroU8, String)] {
        self.changelog.texts()
    }

    /// The folder of the executable example, relative to the skill folder, when the item has the key `example`.
    pub fn example_path(&self) -> Option<PathBuf> {
        let parent = self.topic.map_or(self.kind.name(), Topic::name);
        self.example.map(|_| {
            Path::new(&format!("examples-{}", self.ecosystem))
                .join(parent)
                .join(self.id.as_str())
        })
    }

    /// Parses and checks the item file at `path`, relative to the folder `library/`.
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use patterned_format::{Ecosystem, Item, Kind, Section, Topic};
    ///
    /// let text = r#"---
    /// description: Puts each module into `<name>.rs`.
    /// ecosystem: rust
    /// version: 2
    /// ---
    ///
    /// ## Self-named module files
    ///
    /// 1. Put the code of each module into `<name>.rs`.
    /// 2. Never create a `mod.rs` file
    ///    outside `tests/`.
    ///
    /// ### Setup
    ///
    /// Add `mod_module_files = "deny"` to `[lints.clippy]`.
    ///
    /// ### Changelog
    ///
    /// #### 2
    ///
    /// Move each `mod.rs` file.
    /// "#;
    /// let path = Path::new("choices/code-style/mod-files/self-named-rust.md");
    /// let item = Item::parse(path, text).unwrap();
    ///
    /// assert_eq!(item.kind, Kind::Choice);
    /// assert_eq!(item.id.as_str(), "mod-files/self-named-rust");
    /// assert_eq!(item.path, path);
    /// assert_eq!(item.topic, Some(Topic::CodeStyle));
    /// assert_eq!(item.description, "Puts each module into `<name>.rs`.");
    /// assert_eq!(item.ecosystem, Ecosystem::Rust);
    /// assert_eq!(item.version.get(), 2);
    /// assert_eq!(item.title, "Self-named module files");
    /// assert_eq!(
    ///     item.intro,
    ///     [
    ///         "Put the code of each module into `<name>.rs`.",
    ///         "Never create a `mod.rs` file\noutside `tests/`.",
    ///     ],
    /// );
    /// assert_eq!(
    ///     item.section(Section::Setup),
    ///     Some(r#"Add `mod_module_files = "deny"` to `[lints.clippy]`."#),
    /// );
    /// assert_eq!(item.section(Section::Teardown), None);
    /// assert_eq!(item.changelog()[0].0.get(), 2);
    /// assert_eq!(item.changelog()[0].1, "Move each `mod.rs` file.");
    ///
    /// let description = |description: &str| {
    ///     let text = text.replace("Puts each module into `<name>.rs`.", description);
    ///     Item::parse(path, &text).unwrap_err().to_string()
    /// };
    /// assert_eq!(
    ///     description("See [items](items.md)."),
    ///     "the link target `items.md` must start with `https://`",
    /// );
    /// assert_eq!(
    ///     description("1. A list."),
    ///     "the key `description` must be one paragraph of Markdown",
    /// );
    ///
    /// let error = Item::parse(Path::new("choices/tooling/nextest.md"), text).unwrap_err();
    /// assert_eq!(error.to_string(), "the topic `tooling` does not exist");
    ///
    /// let error = Item::parse(Path::new("choices/code-style/self-named.md"), text).unwrap_err();
    /// assert_eq!(
    ///     error.to_string(),
    ///     "the name `self-named` must end with `-rust`, the suffix of its ecosystem",
    /// );
    /// ```
    pub fn parse(path: &Path, text: &str) -> Result<Self, ItemError> {
        let ItemPath { id, kind, topic } = ItemPath::parse(path)?;

        let text = text.strip_prefix('\u{feff}').unwrap_or(text);

        if !text.starts_with("---") {
            return Err(ItemError::MissingFrontmatter);
        }

        let text = text.replace("\r\n", "\n");
        let document = Document::parse(&text)?;
        let frontmatter = document
            .frontmatter()
            .ok_or(ItemError::MissingFrontmatter)?;

        let Frontmatter {
            description,
            ecosystem,
            example,
            version,
            ..
        } = Frontmatter::parse(frontmatter, kind)?;

        let description = Document::markdown(&description)?
            .paragraph()
            .ok_or(ItemError::Description)?;
        id.check_suffix(ecosystem)?;

        let Body {
            changelog,
            intro,
            sections,
            title,
        } = Body::parse(&document, kind, version)?;

        Ok(Self {
            changelog,
            description,
            ecosystem,
            example,
            id,
            intro,
            kind,
            path: path.to_owned(),
            sections,
            title,
            topic,
            version,
        })
    }

    /// The text of the reserved section `section`, without its heading and without HTML comments.
    pub fn section(&self, section: Section) -> Option<&str> {
        self.sections
            .iter()
            .find(|(other, _)| *other == section)
            .map(|(_, text)| text.as_str())
    }
}
