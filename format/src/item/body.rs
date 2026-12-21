use std::num::NonZeroU8;

use pulldown_cmark::HeadingLevel;

use super::changelog::Changelog;
use super::document::Document;
use super::error::ItemError;
use super::kind::Kind;
use super::section::Section;
use super::sections::Sections;

/// The parts of an item file after the frontmatter. The detail has no field, because no code reads it.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct Body {
    pub(super) changelog: Changelog,
    pub(super) intro: Vec<String>,
    pub(super) sections: Vec<(Section, String)>,
    pub(super) title: String,
}

impl Body {
    pub(super) fn parse(
        document: &Document,
        kind: Kind,
        version: NonZeroU8,
    ) -> Result<Self, ItemError> {
        let mut blocks = document.blocks().iter();

        let title = match blocks.next() {
            Some(block) if block.heading() == Some(HeadingLevel::H1) => {
                document.heading_text(block)?
            }
            _ => return Err(ItemError::MissingTitle),
        };

        let intro = blocks
            .next()
            .and_then(|block| document.list_items(block))
            .ok_or(ItemError::Intro)?;

        let sections = Sections::parse(document, blocks, kind)?;

        Ok(Self {
            changelog: Changelog::parse(document, sections.blocks(Section::Changelog), version)?,
            intro,
            sections: sections.texts()?,
            title,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU8;

    use super::Body;
    use crate::item::document::Document;
    use crate::item::error::ItemError;
    use crate::item::kind::Kind;

    const THREE: NonZeroU8 = NonZeroU8::new(3).unwrap();

    impl Body {
        fn of(text: &str) -> Result<Self, ItemError> {
            Self::parse(&Document::parse(text).unwrap(), Kind::Choice, THREE)
        }
    }

    #[test]
    fn verbatim_body_parse() {
        assert_eq!(
            Body::of("# Title\n\n1. A rule.\n\nDetail.\n\n## Setup\n\nDo it.\n\n## Changelog\n\n### 3\n\nMove it.\n")
                .map(|body| (body.title, body.intro, body.changelog.texts().to_vec())),
            Ok((
                "Title".to_owned(),
                vec!["A rule.".to_owned()],
                vec![(THREE, "Move it.".to_owned())],
            )),
        );
        assert_eq!(
            Body::of("# Title\n\n1. A rule.\n\n<!-- -->\n\n1. A list in the detail.\n")
                .map(|body| body.intro),
            Ok(vec!["A rule.".to_owned()]),
        );
        assert_eq!(Body::of("1. A rule.\n"), Err(ItemError::MissingTitle));
        assert_eq!(Body::of("# Title\n\nA rule.\n"), Err(ItemError::Intro));
    }
}
