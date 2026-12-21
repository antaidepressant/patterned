use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Tag};

/// A top-level block of a Markdown document: its events, each with its byte range.
pub(in crate::item) struct Block<'a> {
    pub(super) events: Vec<(Event<'a>, Range<usize>)>,
}

impl<'a> Block<'a> {
    /// Whether the block holds text: it is no heading and no thematic break.
    pub(in crate::item) fn has_text(&self) -> bool {
        !matches!(
            self.events[0].0,
            Event::Rule | Event::Start(Tag::Heading { .. })
        )
    }

    pub(in crate::item) fn heading(&self) -> Option<HeadingLevel> {
        match self.events[0].0 {
            Event::Start(Tag::Heading { level, .. }) => Some(level),
            _ => None,
        }
    }

    pub(super) fn inner(&self) -> &[(Event<'a>, Range<usize>)] {
        self.events
            .get(1..self.events.len() - 1)
            .unwrap_or_default()
    }

    pub(in crate::item) fn is_paragraph(&self) -> bool {
        matches!(self.events[0].0, Event::Start(Tag::Paragraph))
    }

    pub(in crate::item) fn list_start(&self) -> Option<u64> {
        match self.events[0].0 {
            Event::Start(Tag::List(start)) => start,
            _ => None,
        }
    }

    pub(super) fn range(&self) -> Range<usize> {
        self.events[0].1.clone()
    }
}

#[cfg(test)]
mod tests {
    use crate::item::document::Document;

    #[test]
    fn verbatim_block_has_text() {
        let document = Document::parse("Text.\n\n***\n\n### Notes\n").unwrap();
        let has_text: Vec<_> = document
            .blocks()
            .iter()
            .map(|block| block.has_text())
            .collect();

        assert_eq!(has_text, [true, false, false]);
    }
}
