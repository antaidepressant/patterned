use std::fmt;

use strum::EnumIter;

use super::section::{Presence, Section};

/// The kind of an item. The variants are in the order of the index of the skill.
#[derive(Clone, Copy, Debug, EnumIter, Eq, Ord, PartialEq, PartialOrd)]
#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "`EnumIter` and `Ord` follow the order of the index of the skill"
)]
pub enum Kind {
    Choice,
    Pattern,
    Layer,
}

impl Kind {
    /// The folder of the kind in `library/`, which is also the name of its list in `patterned.toml`.
    pub fn folder(self) -> &'static str {
        match self {
            Self::Choice => "choices",
            Self::Layer => "layers",
            Self::Pattern => "patterns",
        }
    }

    /// Whether an item of the kind can be in a group. Only a choice can.
    pub(crate) fn has_groups(self) -> bool {
        match self {
            Self::Choice => true,
            Self::Layer | Self::Pattern => false,
        }
    }

    /// The name of the kind.
    pub fn name(self) -> &'static str {
        match self {
            Self::Choice => "choice",
            Self::Layer => "layer",
            Self::Pattern => "pattern",
        }
    }

    /// The reserved sections that an item of the kind can have, as the table of `items.md` lists them. Each other reserved section is forbidden.
    pub(super) const fn sections(self) -> &'static [(Section, Presence)] {
        match self {
            Self::Choice => &[
                (Section::Rationale, Presence::Optional),
                (Section::Misapplications, Presence::Optional),
                (Section::Setup, Presence::Optional),
                (Section::Teardown, Presence::Optional),
                (Section::Changelog, Presence::Optional),
            ],
            Self::Layer | Self::Pattern => &[
                (Section::Invariant, Presence::Optional),
                (Section::Review, Presence::Required),
                (Section::Rationale, Presence::Optional),
                (Section::Misapplications, Presence::Optional),
                (Section::Setup, Presence::Optional),
                (Section::Teardown, Presence::Optional),
                (Section::Changelog, Presence::Optional),
            ],
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
