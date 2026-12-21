mod block;
mod link;

use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

pub(super) use self::block::Block;
use self::link::Link;
use super::comments::{Comments, Place};
use super::error::ItemError;
use super::section::Section;

/// A Markdown document: its frontmatter, its top-level blocks and its HTML comments. The blocks hold no HTML comments.
pub(super) struct Document<'a> {
    blocks: Vec<Block<'a>>,
    comments: Comments,
    frontmatter: Option<&'a str>,
    text: &'a str,
}

impl<'a> Document<'a> {
    pub(super) fn blocks(&self) -> &[Block<'a>] {
        &self.blocks
    }

    pub(super) fn frontmatter(&self) -> Option<&'a str> {
        self.frontmatter
    }

    pub(super) fn heading_text(&self, block: &Block) -> Result<String, ItemError> {
        let inner = block.inner();

        let (Some(first), Some(last)) = (inner.first(), inner.last()) else {
            return Err(ItemError::EmptyHeading);
        };

        let text = self
            .comments
            .cut(self.text, self.text_start(first.1.start)..last.1.end);

        let lines: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();

        if lines.is_empty() {
            return Err(ItemError::EmptyHeading);
        }

        Ok(lines.join(" "))
    }

    fn list_item(&self, events: &[(Event, Range<usize>)]) -> Option<String> {
        let mut content: Option<Range<usize>> = None;
        let mut depth = 0;
        let mut paragraphs = 0;

        for (event, range) in events {
            if let Event::End(_) = event {
                depth -= 1;
            }

            if depth == 0 {
                match event {
                    Event::Start(Tag::Paragraph) => paragraphs += 1,
                    Event::Start(
                        Tag::Emphasis
                        | Tag::Image { .. }
                        | Tag::Link { .. }
                        | Tag::Strikethrough
                        | Tag::Strong,
                    ) => {}
                    Event::Rule | Event::Start(_) => return None,
                    _ => {}
                }

                let content = content.get_or_insert(range.clone());
                content.end = content.end.max(range.end);
            }

            if let Event::Start(_) = event {
                depth += 1;
            }
        }

        let content =
            content.filter(|content| paragraphs <= 1 && !self.comments.separates(content))?;

        let text = self
            .comments
            .cut(self.text, self.text_start(content.start)..content.end);

        let lines: Vec<String> = text
            .lines()
            .map(str::trim_start)
            .filter(|line| !line.is_empty())
            .map(|line| {
                let text = line.trim_end();
                let hard_break = line.len() - line.trim_end_matches(' ').len() >= 2;
                if hard_break {
                    format!("{text}  ")
                } else {
                    text.to_owned()
                }
            })
            .collect();

        Some(lines.join("\n"))
    }

    /// The text of each item of a flat numbered list from 1, or `None` when the block is no such list.
    pub(super) fn list_items(&self, block: &Block) -> Option<Vec<String>> {
        if block.list_start() != Some(1) {
            return None;
        }

        let mut depth = 0;
        let mut items = Vec::new();
        let mut start = 0;

        for (index, (event, _)) in block.events.iter().enumerate() {
            if let Event::End(_) = event {
                depth -= 1;
            }

            match event {
                Event::Start(Tag::Item) if depth == 1 => start = index + 1,
                Event::End(TagEnd::Item) if depth == 1 => {
                    items.push(self.list_item(&block.events[start..index])?);
                }
                _ => {}
            }

            if let Event::Start(_) = event {
                depth += 1;
            }
        }

        Some(items)
    }

    /// Parses a CommonMark text with LF line ends and without frontmatter.
    pub(super) fn markdown(text: &'a str) -> Result<Self, ItemError> {
        let mut parser = Parser::new(text).into_offset_iter();
        let mut all = parser.by_ref().collect::<Vec<_>>().into_iter().peekable();

        if parser.reference_definitions().iter().next().is_some() {
            return Err(ItemError::ReferenceDefinition);
        }

        let mut blocks = Vec::new();
        let mut comments = Comments::default();
        let mut depth = 0;
        let mut events: Vec<(Event, Range<usize>)> = Vec::new();

        while let Some((event, range)) = all.next() {
            match &event {
                Event::Start(Tag::HtmlBlock) => {
                    let mut html = String::new();
                    for (event, _) in all.by_ref() {
                        match event {
                            Event::End(TagEnd::HtmlBlock) => break,
                            Event::Html(text) => html += &text,
                            _ => {}
                        }
                    }

                    let between = depth > 0
                        && !matches!(events.last(), Some((Event::Start(_), _)))
                        && !matches!(all.peek(), Some((Event::End(_), _)) | None);
                    let place = if between {
                        Place::Separator
                    } else {
                        Place::Lines
                    };

                    comments.add_block(&html, range, place)?;
                    continue;
                }
                Event::Html(html) | Event::InlineHtml(html) => {
                    comments.add_inline(html, range)?;
                    continue;
                }
                Event::Start(tag) => {
                    if let Some(link) = Link::new(tag) {
                        link.check()?;
                    }
                }
                _ => {}
            }

            match event {
                Event::End(_) => depth -= 1,
                Event::Start(_) => depth += 1,
                _ => {}
            }

            events.push((event, range));

            if depth == 0 {
                blocks.push(Block {
                    events: std::mem::take(&mut events),
                });
            }
        }

        Ok(Self {
            blocks,
            comments,
            frontmatter: None,
            text,
        })
    }

    /// The text of a document that is one paragraph, without HTML comments, or `None` when the document is no such paragraph.
    pub(super) fn paragraph(&self) -> Option<String> {
        match self.blocks.as_slice() {
            [block] if block.is_paragraph() => self.source(&[block]).ok(),
            _ => None,
        }
    }

    /// Parses a text with LF line ends. The frontmatter is the text between a first line `---` and the next line `---`, and the rest is CommonMark.
    pub(super) fn parse(text: &'a str) -> Result<Self, ItemError> {
        let mut frontmatter = None;
        let mut body = text;
        if let Some(rest) = text.strip_prefix("---\n") {
            let mut at = 0;
            for line in rest.split_inclusive('\n') {
                if line.trim_end() == "---" {
                    frontmatter = Some(&rest[..at]);
                    body = &rest[at + line.len()..];
                    break;
                }
                at += line.len();
            }
        }

        let mut document = Self::markdown(body)?;
        document.frontmatter = frontmatter;

        Ok(document)
    }

    pub(super) fn reserved(&self, block: &Block) -> Option<Section> {
        if block.heading() != Some(HeadingLevel::H2) {
            return None;
        }

        Section::parse(&self.heading_text(block).ok()?)
    }

    /// The text of the blocks `blocks`, without HTML comments, with one blank line between two blocks. Fails when a block merges into the block before it, because only an HTML comment separated them.
    pub(super) fn source(&self, blocks: &[&Block]) -> Result<String, ItemError> {
        let mut source = String::new();

        for (index, block) in blocks.iter().enumerate() {
            let range = block.range();
            let line = self.text[..range.start].rfind('\n').map_or(0, |n| n + 1);
            let start = if self.text[line..range.start].trim().is_empty() {
                line
            } else {
                range.start
            };
            let text = self.comments.cut(self.text, start..range.end);

            if index > 0 {
                source += "\n\n";
            }
            source += text.trim_end();

            if Document::markdown(&source)?.blocks.len() != index + 1 {
                return Err(ItemError::MergedBlocks {
                    text: text.trim().lines().next().unwrap_or_default().to_owned(),
                });
            }
        }

        Ok(source)
    }

    /// The start of a text whose first event starts at `start`.
    fn text_start(&self, start: usize) -> usize {
        // NOTE: pulldown-cmark starts the range of an escaped character after its backslash.
        if self.text[..start].ends_with('\\') {
            start - 1
        } else {
            start
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Document;
    use crate::item::error::ItemError;
    use crate::item::section::Section;

    #[test]
    fn verbatim_document_heading_text() {
        let document = Document::parse("Title\nmore\n=====\n\n#\n\n# `x`\n\n# \\*T\\*\n").unwrap();
        let headings: Vec<_> = document
            .blocks
            .iter()
            .map(|block| document.heading_text(block))
            .collect();

        assert_eq!(
            headings,
            [
                Ok("Title more".to_owned()),
                Err(ItemError::EmptyHeading),
                Ok("`x`".to_owned()),
                Ok("\\*T\\*".to_owned()),
            ],
        );
    }

    #[test]
    fn verbatim_document_list_items() {
        let items = |text| {
            let document = Document::parse(text).unwrap();
            document.list_items(&document.blocks[0])
        };

        assert_eq!(
            items("1. One *rule*.\n2. Two lines\n   of a rule.\n"),
            Some(vec![
                "One *rule*.".to_owned(),
                "Two lines\nof a rule.".to_owned()
            ]),
        );
        assert_eq!(
            items("1. A hard  \n   break.\n"),
            Some(vec!["A hard  \nbreak.".to_owned()]),
        );
        assert_eq!(
            items("1. A loose item.\n\n2. Another.\n"),
            Some(vec!["A loose item.".to_owned(), "Another.".to_owned()]),
        );
        assert_eq!(
            items("1. \\* not a bullet.\n"),
            Some(vec!["\\* not a bullet.".to_owned()]),
        );
        assert_eq!(
            items("1. A rule.  <!-- c -->\n   next.\n"),
            Some(vec!["A rule.\nnext.".to_owned()]),
        );
        assert_eq!(
            items("1. A.\n   <!-- c -->\n2. B.\n"),
            Some(vec!["A.".to_owned(), "B.".to_owned()]),
        );
        assert_eq!(items("1. A.\n   <!-- c -->\n   More.\n"), None);
        assert_eq!(items("- A bullet.\n"), None);
        assert_eq!(items("2. Starts at two.\n"), None);
        assert_eq!(items("1. Nested:\n   1. Inner.\n"), None);
        assert_eq!(items("1. One paragraph.\n\n   A second one.\n"), None);
        assert_eq!(items("A paragraph.\n"), None);
    }

    #[test]
    fn verbatim_document_paragraph() {
        let paragraph = |text| Document::parse(text).unwrap().paragraph();

        assert_eq!(
            paragraph("One <!-- c -->paragraph.\n"),
            Some("One paragraph.".to_owned()),
        );
        assert_eq!(paragraph("A.\n\nB.\n"), None);
    }

    #[test]
    fn verbatim_document_parse() {
        let parse = |text| {
            Document::parse(text).map(|document| (document.frontmatter, document.blocks.len()))
        };

        assert_eq!(
            parse("---\nversion: 1\n---\n\n# Title\n\nText.\n"),
            Ok((Some("version: 1\n"), 2)),
        );
        assert_eq!(parse("# Title\n"), Ok((None, 1)));
        assert_eq!(
            parse("# Title\n\n<!-- c -->\n\n1. A rule.\n"),
            Ok((None, 2))
        );
        assert_eq!(
            parse("<!-- c --> Do it.\n"),
            Err(ItemError::CommentText {
                text: "Do it.".to_owned(),
            }),
        );
        assert_eq!(parse("---\nversion: 1\n...\n\n# Title\n"), Ok((None, 3)));
        assert_eq!(parse("## Setup\n\n---\nfoo: bar\n---\n"), Ok((None, 3)));
        assert_eq!(
            parse("See [items](items.md).\n"),
            Err(ItemError::LinkTarget {
                target: "items.md".to_owned(),
            }),
        );
        assert_eq!(
            parse("<a href=\"https://example.org/\">x</a>\n"),
            Err(ItemError::RawHtml {
                html: "<a href=\"https://example.org/\">".to_owned(),
            }),
        );
        assert_eq!(
            parse("A `Vec<String>` and <https://example.org/>.\n"),
            Ok((None, 1)),
        );
        assert_eq!(
            parse("See [items].\n\n[items]: https://example.org/\n"),
            Err(ItemError::ReferenceDefinition),
        );
    }

    #[test]
    fn verbatim_document_reserved() {
        let document = Document::parse("## Setup\n\n## Notes\n\n### Setup\n").unwrap();
        let reserved: Vec<_> = document
            .blocks
            .iter()
            .map(|block| document.reserved(block))
            .collect();

        assert_eq!(reserved, [Some(Section::Setup), None, None]);
    }

    #[test]
    fn verbatim_document_source() {
        let source = |text| {
            let document = Document::parse(text).unwrap();
            let blocks: Vec<_> = document.blocks.iter().collect();
            document.source(&blocks)
        };

        assert_eq!(
            source("Text.\n\n1. An item.\n\n```toml\nkey = 1\n```\n"),
            Ok("Text.\n\n1. An item.\n\n```toml\nkey = 1\n```".to_owned()),
        );
        assert_eq!(
            source("> A.\n> <!-- c -->\n> B.\n"),
            Ok("> A.\n>\n> B.".to_owned())
        );
        assert_eq!(
            source("1. Do.\n\n<!-- c -->\n\n    code\n"),
            Err(ItemError::MergedBlocks {
                text: "code".to_owned(),
            }),
        );
    }
}
