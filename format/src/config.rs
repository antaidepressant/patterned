use std::collections::HashSet;

use serde::Deserialize;
use strum::IntoEnumIterator;

use crate::error::Error;
use crate::item::{Id, Kind};

/// The config file `patterned.toml`: the ids that a project selects, with one list for each kind.
#[derive(Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    choices: Vec<Id>,
    #[serde(default)]
    layers: Vec<Id>,
    #[serde(default)]
    patterns: Vec<Id>,
}

impl Config {
    /// The name of the config file.
    pub const FILE: &str = "patterned.toml";

    /// The selected ids of the kind `kind`, in the order of the file.
    pub fn ids(&self, kind: Kind) -> &[Id] {
        match kind {
            Kind::Choice => &self.choices,
            Kind::Layer => &self.layers,
            Kind::Pattern => &self.patterns,
        }
    }

    /// Parses the text of `patterned.toml`. Each list is optional.
    ///
    /// ```
    /// use patterned_format::{Config, Id, Kind};
    ///
    /// let config = Config::parse(r#"choices = ["a-levels", "writing-style/ste"]"#).unwrap();
    /// let ids: Vec<&str> = config.ids(Kind::Choice).iter().map(Id::as_str).collect();
    /// assert_eq!(ids, ["a-levels", "writing-style/ste"]);
    /// assert!(config.ids(Kind::Pattern).is_empty());
    ///
    /// assert_eq!(
    ///     Config::parse(r#"choices = ["A-levels"]"#).unwrap_err().to_string(),
    ///     "patterned.toml: TOML parse error at line 1, column 11\n  |\n1 | choices = [\"A-levels\"]\n  |           ^^^^^^^^^^^^\nthe name `A-levels` must be kebab-case\n",
    /// );
    ///
    /// assert_eq!(
    ///     Config::parse(r#"patterns = ["values/domain-value-rust"]"#).unwrap_err().to_string(),
    ///     "patterned.toml: the pattern `values/domain-value-rust` has a group, but only a choice can have a group",
    /// );
    ///
    /// let twice = Config::parse(r#"layers = ["clients-rust", "clients-rust"]"#);
    /// assert_eq!(
    ///     twice.unwrap_err().to_string(),
    ///     "patterned.toml: the layer `clients-rust` is selected twice",
    /// );
    /// ```
    pub fn parse(text: &str) -> Result<Self, Error> {
        let config: Self = toml::from_str(text).map_err(Error::Config)?;

        for kind in Kind::iter() {
            let mut ids = HashSet::new();
            for id in config.ids(kind) {
                if !kind.has_groups() && id.group().is_some() {
                    return Err(Error::UnexpectedGroup {
                        file: Self::FILE,
                        id: id.clone(),
                        kind,
                    });
                }
                if !ids.insert(id) {
                    return Err(Error::DuplicateSelection {
                        id: id.clone(),
                        kind,
                    });
                }
            }
        }

        Ok(config)
    }
}
