use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU8;

use semver::Version;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

use crate::error::Error;
use crate::item::{Id, Item, Kind};

/// The lock file `patterned.lock`: the release of patterned that wrote it, and the version of each item that the last `sync` applied, with one table for each kind.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    choices: BTreeMap<Id, NonZeroU8>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    layers: BTreeMap<Id, NonZeroU8>,
    /// The release of patterned that wrote the lock file.
    pub patterned: Version,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    patterns: BTreeMap<Id, NonZeroU8>,
}

/// The release of patterned that wrote a lock file. Each release writes the key `patterned`, also when it changes the rest of the format.
#[derive(Debug, Deserialize, Eq, PartialEq)]
pub struct LockRelease {
    pub patterned: Version,
}

impl Lock {
    /// The name of the lock file.
    pub const FILE: &str = "patterned.lock";

    /// The lock of the items `items`, with the version of each item, written by the release `patterned`.
    pub fn new<'a>(patterned: Version, items: impl IntoIterator<Item = &'a Item>) -> Self {
        let mut lock = Self {
            choices: BTreeMap::new(),
            layers: BTreeMap::new(),
            patterned,
            patterns: BTreeMap::new(),
        };

        for item in items {
            lock.versions_mut(item.kind)
                .insert(item.id.clone(), item.version);
        }

        lock
    }

    /// Parses the text of `patterned.lock`. [`Lock`] prints the same form.
    ///
    /// ```
    /// use patterned_format::{Id, Kind, Lock};
    ///
    /// let text = "patterned = \"0.1.0\"\n\n[choices]\na-levels = 1\n\"writing-style/ste\" = 2\n";
    /// let lock = Lock::parse(text).unwrap();
    /// let ste = Id::parse("writing-style/ste").unwrap();
    /// assert_eq!(lock.versions(Kind::Choice)[&ste].get(), 2);
    /// assert_eq!(lock.patterned.to_string(), "0.1.0");
    /// assert_eq!(lock.to_string(), text);
    ///
    /// assert_eq!(
    ///     Lock::parse("patterned = \"0.1.0\"\n[layers]\n\"a/b\" = 1\n").unwrap_err().to_string(),
    ///     "patterned.lock: the layer `a/b` has a group, but only a choice can have a group",
    /// );
    /// assert_eq!(
    ///     Lock::parse("[choices]\na-levels = 1\n").unwrap_err().to_string(),
    ///     "patterned.lock: TOML parse error at line 1, column 1\n  |\n1 | [choices]\n  | ^\nmissing field `patterned`\n",
    /// );
    /// ```
    pub fn parse(text: &str) -> Result<Self, Error> {
        let lock: Self = toml::from_str(text).map_err(Error::Lock)?;

        for kind in Kind::iter().filter(|kind| !kind.has_groups()) {
            if let Some(id) = lock.versions(kind).keys().find(|id| id.group().is_some()) {
                return Err(Error::UnexpectedGroup {
                    file: Self::FILE,
                    id: id.clone(),
                    kind,
                });
            }
        }

        Ok(lock)
    }

    /// The locked versions of the kind `kind`, by id.
    pub fn versions(&self, kind: Kind) -> &BTreeMap<Id, NonZeroU8> {
        match kind {
            Kind::Choice => &self.choices,
            Kind::Layer => &self.layers,
            Kind::Pattern => &self.patterns,
        }
    }

    fn versions_mut(&mut self, kind: Kind) -> &mut BTreeMap<Id, NonZeroU8> {
        match kind {
            Kind::Choice => &mut self.choices,
            Kind::Layer => &mut self.layers,
            Kind::Pattern => &mut self.patterns,
        }
    }
}

impl LockRelease {
    /// Parses only the key `patterned` of the text of `patterned.lock`.
    ///
    /// ```
    /// use patterned_format::LockRelease;
    ///
    /// let release = LockRelease::parse("patterned = \"2.0.0\"\n\n[unknown]\nx = 1\n").unwrap();
    /// assert_eq!(release.patterned.to_string(), "2.0.0");
    ///
    /// assert_eq!(
    ///     LockRelease::parse("").unwrap_err().to_string(),
    ///     "patterned.lock: TOML parse error at line 1, column 1\n  |\n1 | \n  | ^\nmissing field `patterned`\n",
    /// );
    /// ```
    pub fn parse(text: &str) -> Result<Self, Error> {
        toml::from_str(text).map_err(Error::Lock)
    }
}

impl fmt::Display for Lock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&toml::to_string(self).map_err(|_| fmt::Error)?)
    }
}
