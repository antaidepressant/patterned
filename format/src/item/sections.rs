use pulldown_cmark::HeadingLevel;

use super::document::{Block, Document};
use super::error::ItemError;
use super::kind::Kind;
use super::section::{Presence, Section};

/// The reserved sections of an item file, each with its blocks, in the order of the file.
pub(super) struct Sections<'d, 'a> {
    document: &'d Document<'a>,
    entries: Vec<(Section, Vec<&'d Block<'a>>)>,
}

impl<'d, 'a> Sections<'d, 'a> {
    /// The blocks of the section `section`, or no blocks when the item does not have the section.
    pub(super) fn blocks(&self, section: Section) -> &[&'d Block<'a>] {
        self.entries
            .iter()
            .find(|(other, _)| *other == section)
            .map_or(&[][..], |(_, blocks)| blocks.as_slice())
    }

    fn check(&self, kind: Kind) -> Result<(), ItemError> {
        for (section, _) in &self.entries {
            if !kind
                .sections()
                .iter()
                .any(|(allowed, _)| allowed == section)
            {
                return Err(ItemError::SectionNotAllowed {
                    kind,
                    section: *section,
                });
            }
        }

        if !self.entries.is_sorted_by(|(a, _), (b, _)| a < b) {
            return Err(ItemError::SectionOrder);
        }

        for (section, blocks) in &self.entries {
            if !blocks.iter().any(|block| block.has_text()) {
                return Err(ItemError::EmptySection { section: *section });
            }

            match (section, blocks.as_slice()) {
                (Section::Invariant, [block]) if block.is_paragraph() => {}
                (Section::Invariant, _) => return Err(ItemError::Invariant),
                (Section::Review, [block]) if block.list_start() == Some(1) => {}
                (Section::Review, [block])
                    if block.is_paragraph()
                        && self
                            .document
                            .source(&[block])
                            .is_ok_and(|text| text.trim() == "None.") => {}
                (Section::Review, _) => return Err(ItemError::Review),
                _ => {}
            }
        }

        for (section, presence) in kind.sections() {
            if *presence == Presence::Required && self.blocks(*section).is_empty() {
                return Err(ItemError::MissingSection {
                    kind,
                    section: *section,
                });
            }
        }

        Ok(())
    }

    /// Collects the reserved sections from the blocks after the intro, and checks them for an item of the kind `kind`. The blocks before the first reserved section are the detail.
    pub(super) fn parse(
        document: &'d Document<'a>,
        blocks: impl IntoIterator<Item = &'d Block<'a>>,
        kind: Kind,
    ) -> Result<Self, ItemError> {
        let mut sections = Self {
            document,
            entries: Vec::new(),
        };

        for block in blocks {
            if let Some(section) = document.reserved(block) {
                sections.entries.push((section, Vec::new()));
            } else if let Some((_, blocks)) = sections.entries.last_mut() {
                if matches!(block.heading(), Some(HeadingLevel::H1 | HeadingLevel::H2)) {
                    return Err(ItemError::ReservedHeading {
                        heading: document.heading_text(block)?,
                    });
                }

                blocks.push(block);
            }
        }

        sections.check(kind)?;

        Ok(sections)
    }

    /// The text of each section, without its heading and without HTML comments.
    pub(super) fn texts(&self) -> Result<Vec<(Section, String)>, ItemError> {
        self.entries
            .iter()
            .map(|(section, blocks)| Ok((*section, self.document.source(blocks)?)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Sections;
    use crate::item::document::Document;
    use crate::item::error::ItemError;
    use crate::item::kind::Kind;
    use crate::item::section::Section;

    #[test]
    fn verbatim_sections_parse() {
        let parse = |kind, text: &str| {
            let document = Document::parse(text).unwrap();
            Sections::parse(&document, document.blocks(), kind)
                .and_then(|sections| sections.texts())
        };

        assert_eq!(
            parse(
                Kind::Choice,
                "Detail.\n\n## Notes\n\nMore detail.\n\n## Setup\n\nDo it.\n\n## Changelog\n\n### 2\n\nA.\n",
            ),
            Ok(vec![
                (Section::Setup, "Do it.".to_owned()),
                (Section::Changelog, "### 2\n\nA.".to_owned()),
            ]),
        );
        assert_eq!(
            parse(Kind::Layer, "## Invariant\n\nA.\n\n## Review\n\nNone.\n"),
            Ok(vec![
                (Section::Invariant, "A.".to_owned()),
                (Section::Review, "None.".to_owned()),
            ]),
        );
        assert_eq!(
            parse(Kind::Choice, "## Setup\n\nA.\n\n## Notes\n\nB.\n"),
            Err(ItemError::ReservedHeading {
                heading: "Notes".to_owned(),
            }),
        );
        assert_eq!(
            parse(Kind::Choice, "## Review\n\n1. A part.\n"),
            Err(ItemError::SectionNotAllowed {
                kind: Kind::Choice,
                section: Section::Review,
            }),
        );
        assert_eq!(
            parse(Kind::Choice, "## Setup\n\nA.\n\n## Rationale\n\nB.\n"),
            Err(ItemError::SectionOrder),
        );
        assert_eq!(
            parse(Kind::Choice, "## Setup\n\nA.\n\n## Setup\n\nB.\n"),
            Err(ItemError::SectionOrder),
        );
        assert_eq!(
            parse(Kind::Choice, "## Setup\n\n## Teardown\n\nB.\n"),
            Err(ItemError::EmptySection {
                section: Section::Setup,
            }),
        );
        assert_eq!(
            parse(
                Kind::Layer,
                "## Invariant\n\nA.\n\nB.\n\n## Review\n\nNone.\n"
            ),
            Err(ItemError::Invariant),
        );
        assert_eq!(
            parse(Kind::Pattern, "## Review\n\n   None.\n"),
            Ok(vec![(Section::Review, "   None.".to_owned())]),
        );
        assert_eq!(
            parse(Kind::Choice, "## Setup\n\n### Notes\n"),
            Err(ItemError::EmptySection {
                section: Section::Setup,
            }),
        );
        assert_eq!(
            parse(Kind::Pattern, "## Review\n\n- A part.\n"),
            Err(ItemError::Review),
        );
        assert_eq!(
            parse(Kind::Pattern, "## Rationale\n\nA.\n"),
            Err(ItemError::MissingSection {
                kind: Kind::Pattern,
                section: Section::Review,
            }),
        );
    }
}
