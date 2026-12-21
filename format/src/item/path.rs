use std::path::{Component, Path};

use strum::IntoEnumIterator;

use super::error::ItemError;
use super::id::Id;
use super::kind::Kind;
use crate::topic::Topic;

/// The parts of an item that its path in the folder `library/` determines.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct ItemPath {
    pub(super) id: Id,
    pub(super) kind: Kind,
    pub(super) topic: Option<Topic>,
}

impl ItemPath {
    pub(super) fn parse(path: &Path) -> Result<Self, ItemError> {
        let parts: Vec<&str> = path
            .components()
            .map(|component| match component {
                Component::Normal(part) => part.to_str().ok_or(ItemError::Path),
                _ => Err(ItemError::Path),
            })
            .collect::<Result<_, _>>()?;

        let (folder, rest) = parts.split_first().ok_or(ItemError::Path)?;

        let kind = Kind::iter()
            .find(|kind| kind.folder() == *folder)
            .ok_or(ItemError::Path)?;

        let (file, folders) = rest.split_last().ok_or(ItemError::Path)?;

        let name = file.strip_suffix(".md").ok_or(ItemError::Path)?;

        let (topic, id) = match (kind, folders) {
            (Kind::Choice, [topic]) => (Some(*topic), Id::parse(name)?),
            (Kind::Choice, [topic, group]) => {
                (Some(*topic), Id::parse(&format!("{group}/{name}"))?)
            }
            (Kind::Layer | Kind::Pattern, []) => (None, Id::parse(name)?),
            _ => return Err(ItemError::Path),
        };

        let topic = topic
            .map(|topic| {
                Topic::parse(topic).ok_or_else(|| ItemError::UnknownTopic {
                    topic: topic.to_owned(),
                })
            })
            .transpose()?;

        Ok(Self { id, kind, topic })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{ItemPath, Kind};
    use crate::item::error::ItemError;
    use crate::topic::Topic;

    #[test]
    fn verbatim_item_path_parse() {
        let parse = |path| {
            ItemPath::parse(Path::new(path))
                .map(|path| (path.kind, path.topic, path.id.to_string()))
        };

        assert_eq!(
            parse("choices/docs/terse-docs-rust.md"),
            Ok((
                Kind::Choice,
                Some(Topic::Docs),
                "terse-docs-rust".to_owned()
            )),
        );
        assert_eq!(
            parse("choices/docs/writing-style/ste.md"),
            Ok((
                Kind::Choice,
                Some(Topic::Docs),
                "writing-style/ste".to_owned()
            )),
        );
        assert_eq!(
            parse("layers/clients-rust.md"),
            Ok((Kind::Layer, None, "clients-rust".to_owned())),
        );
        assert_eq!(parse("rules/clients-rust.md"), Err(ItemError::Path));
        assert_eq!(
            parse("patterns/value/domain-value-rust.md"),
            Err(ItemError::Path)
        );
        assert_eq!(parse("choices/docs/a/b/ste.md"), Err(ItemError::Path));
        assert_eq!(
            parse("patterns/domain-value-rust.txt"),
            Err(ItemError::Path)
        );
        assert_eq!(
            parse("choices/docs/Writing_Style/ste.md"),
            Err(ItemError::NotKebabCase {
                name: "Writing_Style".to_owned(),
            }),
        );
        assert_eq!(
            parse("choices/tooling/nextest-rust.md"),
            Err(ItemError::UnknownTopic {
                topic: "tooling".to_owned(),
            }),
        );
    }
}
