use std::fmt;

use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

use super::error::ItemError;
use super::frontmatter::Ecosystem;
use super::kebab_case::KebabCase;

/// The id of an item: `<group>/<name>` for a choice in a group, and `<name>` for each other item.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(into = "String", try_from = "String")]
pub struct Id(String);

impl Id {
    /// The text of the id.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Checks that the name ends with `-<ecosystem>` for an ecosystem other than `any`, and that a name of the ecosystem `any` ends with no such suffix.
    pub(super) fn check_suffix(&self, ecosystem: Ecosystem) -> Result<(), ItemError> {
        let suffix = Ecosystem::iter().find(|other| self.name().ends_with(&format!("-{other}")));

        match (ecosystem, suffix) {
            (Ecosystem::Any, None) => Ok(()),
            (Ecosystem::Any, Some(suffix)) => Err(ItemError::UnexpectedSuffix {
                name: self.name().to_owned(),
                suffix,
            }),
            (_, suffix) if suffix == Some(ecosystem) => Ok(()),
            _ => Err(ItemError::MissingSuffix {
                ecosystem,
                name: self.name().to_owned(),
            }),
        }
    }

    /// The group of a choice in a group.
    ///
    /// ```
    /// use patterned_format::Id;
    ///
    /// assert_eq!(Id::parse("mod-files/self-named-rust").unwrap().group(), Some("mod-files"));
    /// assert_eq!(Id::parse("terse-docs-rust").unwrap().group(), None);
    /// ```
    pub fn group(&self) -> Option<&str> {
        self.0.split_once('/').map(|(group, _)| group)
    }

    /// The name of the item: the id without its group.
    ///
    /// ```
    /// use patterned_format::Id;
    ///
    /// assert_eq!(Id::parse("mod-files/self-named-rust").unwrap().name(), "self-named-rust");
    /// assert_eq!(Id::parse("terse-docs-rust").unwrap().name(), "terse-docs-rust");
    /// ```
    pub fn name(&self) -> &str {
        self.0.split_once('/').map_or(&self.0, |(_, name)| name)
    }

    /// Parses an id: a name, or a group and a name separated by `/`, each in kebab-case.
    ///
    /// ```
    /// use patterned_format::{Id, ItemError};
    ///
    /// assert_eq!(Id::parse("writing-style/ste").unwrap().as_str(), "writing-style/ste");
    /// assert_eq!(
    ///     Id::parse("writing-style/ste/v2"),
    ///     Err(ItemError::NotKebabCase { name: "ste/v2".to_owned() }),
    /// );
    /// ```
    pub fn parse(text: &str) -> Result<Self, ItemError> {
        for part in text.splitn(2, '/') {
            KebabCase::parse(part)?;
        }

        Ok(Self(text.to_owned()))
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<Id> for String {
    fn from(id: Id) -> Self {
        id.0
    }
}

impl TryFrom<String> for Id {
    type Error = ItemError;

    fn try_from(text: String) -> Result<Self, ItemError> {
        Self::parse(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::Id;
    use crate::item::error::ItemError;
    use crate::item::frontmatter::Ecosystem;

    #[test]
    fn verbatim_id_check_suffix() {
        let check = |id, ecosystem| Id::parse(id).unwrap().check_suffix(ecosystem);

        assert_eq!(check("terse-docs-rust", Ecosystem::Rust), Ok(()));
        assert_eq!(check("writing-style/ste", Ecosystem::Any), Ok(()));
        assert_eq!(
            check("mod-files/self-named", Ecosystem::Rust),
            Err(ItemError::MissingSuffix {
                ecosystem: Ecosystem::Rust,
                name: "self-named".to_owned(),
            }),
        );
        assert_eq!(
            check("ste-rust", Ecosystem::Any),
            Err(ItemError::UnexpectedSuffix {
                name: "ste-rust".to_owned(),
                suffix: Ecosystem::Rust,
            }),
        );
        assert_eq!(
            check("ste-any", Ecosystem::Any),
            Err(ItemError::UnexpectedSuffix {
                name: "ste-any".to_owned(),
                suffix: Ecosystem::Any,
            }),
        );
    }
}
