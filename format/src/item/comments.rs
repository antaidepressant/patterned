use std::ops::Range;

use super::error::ItemError;

/// An HTML comment of a Markdown document: its byte range and its place.
#[derive(Debug)]
struct Comment {
    place: Place,
    range: Range<usize>,
}

/// The HTML comments of a Markdown document, in the order of the document. The texts of an item leave them out.
#[derive(Debug, Default)]
pub(super) struct Comments(Vec<Comment>);

/// The place of an HTML comment, which decides what a text keeps in place of the comment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Place {
    /// A comment inside a line: a text keeps the rest of the line.
    Inline,
    /// An HTML block of comments, which no other block of its container follows or precedes: a text keeps nothing of its lines.
    Lines,
    /// An HTML block of comments between two blocks of its container, for example in a list item: a text keeps a blank line, so that the two blocks stay apart.
    Separator,
}

impl Comments {
    /// Adds the HTML block `html` at `range`, which must hold only comments.
    pub(super) fn add_block(
        &mut self,
        html: &str,
        range: Range<usize>,
        place: Place,
    ) -> Result<(), ItemError> {
        let mut rest = html;
        let mut text = String::new();

        while let Some(start) = rest.find("<!--") {
            let Some(end) = rest[start..].find("-->").map(|end| start + end + 3) else {
                return Err(ItemError::RawHtml {
                    html: html.trim().to_owned(),
                });
            };

            text += &rest[..start];
            rest = &rest[end..];
        }

        text += rest;

        match text.trim() {
            "" => {
                self.0.push(Comment { place, range });
                Ok(())
            }

            text if html.trim_start().starts_with("<!--") => Err(ItemError::CommentText {
                text: text.to_owned(),
            }),

            _ => Err(ItemError::RawHtml {
                html: html.trim().to_owned(),
            }),
        }
    }

    /// Adds the inline HTML `html` at `range`, which must be a comment.
    pub(super) fn add_inline(&mut self, html: &str, range: Range<usize>) -> Result<(), ItemError> {
        if !html.starts_with("<!--") || !html.ends_with("-->") {
            return Err(ItemError::RawHtml {
                html: html.trim().to_owned(),
            });
        }

        self.0.push(Comment {
            place: Place::Inline,
            range,
        });

        Ok(())
    }

    /// The text `text[range]` without the comments in `range`.
    pub(super) fn cut(&self, text: &str, range: Range<usize>) -> String {
        let mut cut = String::new();
        let mut at = range.start;

        for comment in self.within(&range) {
            let line = text[..comment.range.start]
                .rfind('\n')
                .map_or(0, |n| n + 1)
                .max(range.start);

            let before = &text[line..comment.range.start];

            let (removed, blank) = match comment.place {
                Place::Inline => {
                    let rest = text[comment.range.end..range.end]
                        .split('\n')
                        .next()
                        .unwrap_or_default();
                    if rest.trim().is_empty() {
                        let start = line + before.trim_end_matches([' ', '\t']).len();
                        (start..comment.range.end, None)
                    } else {
                        (comment.range.clone(), None)
                    }
                }
                Place::Lines => (line..comment.range.end, None),
                Place::Separator => (line..comment.range.end, Some(before.trim_end())),
            };

            cut += &text[at..removed.start.max(at)];

            if let Some(prefix) = blank {
                cut += prefix;
                cut += "\n";
            }

            at = at.max(removed.end);
        }

        cut += &text[at..range.end];
        cut
    }

    /// Whether a comment in `range` separates two blocks.
    pub(super) fn separates(&self, range: &Range<usize>) -> bool {
        self.within(range)
            .any(|comment| comment.place == Place::Separator)
    }

    fn within(&self, range: &Range<usize>) -> impl Iterator<Item = &Comment> {
        self.0.iter().filter(move |comment| {
            range.start <= comment.range.start && comment.range.end <= range.end
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Comment, Comments, Place};
    use crate::item::error::ItemError;

    #[test]
    fn verbatim_comments_add_block() {
        let add = |html| Comments::default().add_block(html, 0..1, Place::Lines);

        assert_eq!(add("<!-- a -->\n"), Ok(()));
        assert_eq!(add("<!-- a\nb --> <!-- c -->\n"), Ok(()));
        assert_eq!(
            add("<!-- a --> Do it.\n"),
            Err(ItemError::CommentText {
                text: "Do it.".to_owned(),
            }),
        );
        assert_eq!(
            add("<div>x</div>\n<!-- b -->\n"),
            Err(ItemError::RawHtml {
                html: "<div>x</div>\n<!-- b -->".to_owned(),
            }),
        );
        assert_eq!(
            add("<!-- a\n"),
            Err(ItemError::RawHtml {
                html: "<!-- a".to_owned(),
            }),
        );
    }

    #[test]
    fn verbatim_comments_add_inline() {
        let add = |html| Comments::default().add_inline(html, 0..1);

        assert_eq!(add("<!-- a\n   b -->"), Ok(()));
        assert_eq!(
            add("<span>"),
            Err(ItemError::RawHtml {
                html: "<span>".to_owned(),
            }),
        );
    }

    #[test]
    fn verbatim_comments_cut() {
        let cut = |text: &str, comment: &str, place| {
            let start = text.find(comment).unwrap();
            let mut comments = Comments::default();
            comments.0.push(Comment {
                place,
                range: start..start + comment.len(),
            });
            comments.cut(text, 0..text.len())
        };

        assert_eq!(
            cut("A <!-- c --> rule.\n", "<!-- c -->", Place::Inline),
            "A  rule.\n"
        );
        assert_eq!(
            cut("A rule.  <!-- c -->\nnext.\n", "<!-- c -->", Place::Inline),
            "A rule.\nnext.\n",
        );
        assert_eq!(
            cut(
                "1. A.\n   <!-- c -->\n2. B.\n",
                "<!-- c -->\n",
                Place::Lines
            ),
            "1. A.\n2. B.\n",
        );
        assert_eq!(
            cut(
                "> A.\n> <!-- c -->\n> B.\n",
                "<!-- c -->\n",
                Place::Separator
            ),
            "> A.\n>\n> B.\n",
        );
    }
}
