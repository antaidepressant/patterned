use std::fmt;

use strum::{EnumIter, IntoEnumIterator};

/// Whether an item of one kind must have a reserved section.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Presence {
    Optional,
    Required,
}

/// A reserved section of an item file: an H2 heading with a fixed text. The variants are in the order of an item file.
#[derive(Clone, Copy, Debug, EnumIter, Eq, Ord, PartialEq, PartialOrd)]
#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "`EnumIter` and `Ord` follow the order of the reserved sections in an item file"
)]
#[non_exhaustive]
pub enum Section {
    Invariant,
    Review,
    Rationale,
    Misapplications,
    Setup,
    Teardown,
    Changelog,
}

impl Section {
    /// The text of the H2 heading.
    pub fn heading(self) -> &'static str {
        match self {
            Self::Changelog => "Changelog",
            Self::Invariant => "Invariant",
            Self::Misapplications => "Misapplications",
            Self::Rationale => "Rationale",
            Self::Review => "Review",
            Self::Setup => "Setup",
            Self::Teardown => "Teardown",
        }
    }

    pub(super) fn parse(heading: &str) -> Option<Self> {
        Self::iter().find(|section| section.heading() == heading)
    }
}

impl fmt::Display for Section {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.heading())
    }
}

#[cfg(test)]
mod tests {
    use super::Section;

    #[test]
    fn verbatim_section_parse() {
        assert_eq!(Section::parse("Setup"), Some(Section::Setup));
        assert_eq!(Section::parse("Details"), None);
    }
}
