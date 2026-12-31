use std::fmt;
use std::num::NonZeroU8;

use serde::de::{IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_saphyr::SnippetMode;
use strum::EnumIter;

use super::error::ItemError;
use super::kebab_case::KebabCase;
use super::kind::Kind;

/// The technical context of an item: a language and its tools.
#[derive(Clone, Copy, Debug, Deserialize, EnumIter, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Ecosystem {
    Any,
    Rust,
}

/// The purpose of the executable example of an item.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Example {
    StyleTransfer,
    Testing,
}

/// The YAML frontmatter of an item file.
#[derive(Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(super) struct Frontmatter {
    #[serde(default)]
    pub(super) authors: Vec<String>,
    #[serde(default)]
    pub(super) checked_by: Vec<String>,
    #[serde(default)]
    pub(super) contexts: Vec<String>,
    pub(super) description: String,
    pub(super) ecosystem: Ecosystem,
    pub(super) example: Option<Example>,
    pub(super) version: NonZeroU8,
}

/// The keys of a YAML mapping, in the order of the text.
struct Keys(Vec<String>);

impl Ecosystem {
    /// The file in the folder of each executable example of the ecosystem, or `None` when the ecosystem has no such file.
    pub(crate) fn example_indicator(self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::Rust => Some("Cargo.toml"),
        }
    }

    /// The folder of the build output in the folder of the executable examples of the ecosystem, or `None` when the ecosystem has no such folder.
    pub(crate) fn example_output(self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::Rust => Some("target"),
        }
    }

    /// The value of the key `ecosystem`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::Rust => "rust",
        }
    }
}

impl Frontmatter {
    pub(super) fn parse(yaml: &str, kind: Kind) -> Result<Self, ItemError> {
        let render = |error: serde_saphyr::Error| ItemError::Frontmatter {
            message: error.render_with_options(serde_saphyr::render_options! {
                line_offset: 1,
                snippets: SnippetMode::Off,
            }),
        };

        let options = serde_saphyr::options! { no_schema: true };

        let frontmatter: Self =
            serde_saphyr::from_str_with_options(yaml, options).map_err(render)?;

        let Keys(keys) = serde_saphyr::from_str(yaml).map_err(render)?;

        if let Some([previous, key]) = keys.windows(2).find(|pair| pair[1] < pair[0]) {
            return Err(ItemError::KeyOrder {
                key: key.clone(),
                previous: previous.clone(),
            });
        }

        if frontmatter.description.trim().is_empty() {
            return Err(ItemError::EmptyDescription);
        }

        for (key, entries) in [
            ("authors", &frontmatter.authors),
            ("checked-by", &frontmatter.checked_by),
        ] {
            if entries.iter().any(|entry| entry.trim().is_empty()) {
                return Err(ItemError::EmptyEntry { key });
            }
        }

        if let Some(context) = frontmatter
            .contexts
            .iter()
            .find(|context| KebabCase::parse(context).is_err())
        {
            return Err(ItemError::Context {
                context: context.clone(),
            });
        }

        if kind == Kind::Pattern && frontmatter.example.is_none() {
            return Err(ItemError::MissingExample);
        }

        Ok(frontmatter)
    }
}

impl<'de> Deserialize<'de> for Keys {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Self(Vec::new()))
    }
}

impl fmt::Display for Ecosystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl<'de> Visitor<'de> for Keys {
    type Value = Self;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a mapping")
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut map: A) -> Result<Self, A::Error> {
        while let Some((key, IgnoredAny)) = map.next_entry::<String, IgnoredAny>()? {
            self.0.push(key);
        }

        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU8;

    use super::{Ecosystem, Example, Frontmatter};
    use crate::item::error::ItemError;
    use crate::item::kind::Kind;

    #[test]
    fn verbatim_frontmatter_parse() {
        let parse = |yaml| Frontmatter::parse(yaml, Kind::Pattern);
        let ok = |description: &str| {
            let yaml = format!(
                "description: {description}\necosystem: rust\nexample: testing\nversion: 1"
            );
            Frontmatter::parse(&yaml, Kind::Pattern).map(|frontmatter| frontmatter.description)
        };

        assert_eq!(
            parse(
                "checked-by: [cargo test]\ncontexts: [fintech]\ndescription: D.\necosystem: rust\nexample: testing\nversion: 2"
            ),
            Ok(Frontmatter {
                authors: vec![],
                checked_by: vec!["cargo test".to_owned()],
                contexts: vec!["fintech".to_owned()],
                description: "D.".to_owned(),
                ecosystem: Ecosystem::Rust,
                example: Some(Example::Testing),
                version: NonZeroU8::new(2).unwrap(),
            }),
        );
        assert_eq!(
            parse("description: D.\necosystem: rust\nexample: testing\nstatus: draft\nversion: 1"),
            Err(ItemError::Frontmatter { message: "unknown field `status`, expected one of `authors`, `checked-by`, `contexts`, `description`, `ecosystem`, `example`, `version` at line 5, column 1".to_owned() }),
        );
        assert_eq!(
            parse("description: D.\necosystem: rust\nexample: testing"),
            Err(ItemError::Frontmatter {
                message: "missing field `version` at line 2, column 1".to_owned()
            }),
        );
        assert_eq!(
            parse("description: D.\necosystem: go\nexample: testing\nversion: 1"),
            Err(ItemError::Frontmatter {
                message: "unknown variant `go`, expected `any` or `rust` at line 3, column 12"
                    .to_owned()
            }),
        );
        assert_eq!(
            parse("description: D.\necosystem: rust\nexample: testing\nversion: 0"),
            Err(ItemError::Frontmatter {
                message: "invalid value: integer `0`, expected a nonzero u8 at line 5, column 1"
                    .to_owned()
            }),
        );
        assert_eq!(
            parse("description: D.\necosystem: rust\nexample: testing\nversion: 1\nauthors: [Ada]"),
            Err(ItemError::KeyOrder {
                key: "authors".to_owned(),
                previous: "version".to_owned(),
            }),
        );
        assert_eq!(
            parse("description: \" \"\necosystem: rust\nexample: testing\nversion: 1"),
            Err(ItemError::EmptyDescription),
        );
        assert_eq!(
            parse(
                "contexts: [FinTech]\ndescription: D.\necosystem: rust\nexample: testing\nversion: 1"
            ),
            Err(ItemError::Context {
                context: "FinTech".to_owned(),
            }),
        );
        assert_eq!(
            parse("description: D.\necosystem: rust\nversion: 1"),
            Err(ItemError::MissingExample),
        );
        assert_eq!(
            parse(
                "authors: [\"\"]\ndescription: D.\necosystem: rust\nexample: testing\nversion: 1"
            ),
            Err(ItemError::EmptyEntry { key: "authors" }),
        );
        assert_eq!(
            ok("12"),
            Err(ItemError::Frontmatter {
                message: "The string value [12] must be quoted at line 2, column 14".to_owned()
            })
        );
        assert_eq!(ok("\"A\n b: c.\""), Ok("A b: c.".to_owned()));
        assert_eq!(
            parse("{version: 1, description: D., ecosystem: rust, example: testing}"),
            Err(ItemError::KeyOrder {
                key: "description".to_owned(),
                previous: "version".to_owned(),
            }),
        );
    }
}
