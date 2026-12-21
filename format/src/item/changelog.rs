use std::num::NonZeroU8;

use pulldown_cmark::HeadingLevel;

use super::document::{Block, Document};
use super::error::ItemError;

/// The texts of `## Changelog`, each with its version, in ascending order.
#[derive(Debug, Default, Eq, PartialEq)]
pub(super) struct Changelog(Vec<(NonZeroU8, String)>);

impl Changelog {
    /// Reads the blocks of `## Changelog`: an H3 heading with a version before each text. No blocks give no texts.
    pub(super) fn parse(
        document: &Document,
        blocks: &[&Block],
        version: NonZeroU8,
    ) -> Result<Self, ItemError> {
        if version == NonZeroU8::MIN && !blocks.is_empty() {
            return Err(ItemError::ChangelogAtVersionOne);
        }

        let mut texts: Vec<(NonZeroU8, Vec<&Block>)> = Vec::new();

        for block in blocks {
            if block.heading() != Some(HeadingLevel::H3) {
                texts
                    .last_mut()
                    .ok_or(ItemError::ChangelogText)?
                    .1
                    .push(block);
                continue;
            }

            if let Some((previous, text)) = texts.last()
                && !text.iter().any(|block| block.has_text())
            {
                return Err(ItemError::EmptyChangelogText { version: *previous });
            }

            let heading = document.heading_text(block)?;
            let number = heading
                .parse::<NonZeroU8>()
                .ok()
                .filter(|number| number.to_string() == heading)
                .ok_or(ItemError::ChangelogVersion { version })?;

            let previous = texts.last().map_or(1, |(previous, _)| previous.get());

            if number.get() <= previous || number > version {
                return Err(ItemError::ChangelogVersion { version });
            }

            texts.push((number, Vec::new()));
        }

        if let Some((last, text)) = texts.last()
            && !text.iter().any(|block| block.has_text())
        {
            return Err(ItemError::EmptyChangelogText { version: *last });
        }

        Ok(Self(
            texts
                .into_iter()
                .map(|(version, blocks)| Ok((version, document.source(&blocks)?)))
                .collect::<Result<_, _>>()?,
        ))
    }

    pub(super) fn texts(&self) -> &[(NonZeroU8, String)] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU8;

    use super::Changelog;
    use crate::item::document::Document;
    use crate::item::error::ItemError;

    const THREE: NonZeroU8 = NonZeroU8::new(3).unwrap();

    const TWO: NonZeroU8 = NonZeroU8::new(2).unwrap();

    #[test]
    fn verbatim_changelog_parse() {
        let parse = |text: &str, version| {
            let document = Document::parse(text).unwrap();
            let blocks: Vec<_> = document.blocks().iter().collect();
            Changelog::parse(&document, &blocks, version)
        };

        assert_eq!(
            parse("### 2\n\nA.\n\n### 3\n\nB.\n", THREE),
            Ok(Changelog(vec![
                (TWO, "A.".to_owned()),
                (THREE, "B.".to_owned()),
            ])),
        );
        assert_eq!(parse("", THREE), Ok(Changelog(vec![])));
        assert_eq!(parse("A.\n", THREE), Err(ItemError::ChangelogText));
        assert_eq!(
            parse("### 1\n\nA.\n", THREE),
            Err(ItemError::ChangelogVersion { version: THREE }),
        );
        assert_eq!(
            parse("### 3\n\nA.\n\n### 2\n\nB.\n", THREE),
            Err(ItemError::ChangelogVersion { version: THREE }),
        );
        assert_eq!(
            parse("### 4\n\nA.\n", THREE),
            Err(ItemError::ChangelogVersion { version: THREE }),
        );
        assert_eq!(
            parse("### 2\n\n### 3\n\nB.\n", THREE),
            Err(ItemError::EmptyChangelogText { version: TWO }),
        );
        assert_eq!(
            parse("### 2\n\n#### Notes\n", THREE),
            Err(ItemError::EmptyChangelogText { version: TWO }),
        );
        assert_eq!(
            parse("### +2\n\nA.\n", THREE),
            Err(ItemError::ChangelogVersion { version: THREE }),
        );
        assert_eq!(
            parse("### 02\n\nA.\n", THREE),
            Err(ItemError::ChangelogVersion { version: THREE }),
        );
        assert_eq!(
            parse("### 2\n\nA.\n", NonZeroU8::MIN),
            Err(ItemError::ChangelogAtVersionOne),
        );
    }
}
