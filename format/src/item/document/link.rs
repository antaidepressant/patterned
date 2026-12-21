use pulldown_cmark::Tag;

use crate::item::error::ItemError;

/// A link or an image of a Markdown document.
pub(super) struct Link<'t> {
    target: &'t str,
}

impl<'t> Link<'t> {
    pub(super) fn check(&self) -> Result<(), ItemError> {
        if self.target.starts_with("https://") {
            return Ok(());
        }

        Err(ItemError::LinkTarget {
            target: self.target.to_owned(),
        })
    }

    pub(super) fn new(tag: &'t Tag) -> Option<Self> {
        match tag {
            Tag::Image { dest_url, .. } | Tag::Link { dest_url, .. } => {
                Some(Self { target: dest_url })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Link;
    use crate::item::error::ItemError;

    #[test]
    fn verbatim_link_check() {
        let check = |target| Link { target }.check();

        assert_eq!(check("https://doc.rust-lang.org/"), Ok(()));
        assert_eq!(
            check("http://a-levels.antaidepressant.com/"),
            Err(ItemError::LinkTarget {
                target: "http://a-levels.antaidepressant.com/".to_owned(),
            }),
        );
        assert_eq!(
            check("items.md:12"),
            Err(ItemError::LinkTarget {
                target: "items.md:12".to_owned(),
            }),
        );
    }
}
