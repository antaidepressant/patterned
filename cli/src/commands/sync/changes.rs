use std::fmt;

use patterned_format::{Id, Item, Kind, Library, Lock, Section};
use strum::IntoEnumIterator;

/// The texts that `sync` prints for the difference between the lock file and the selected items: first each teardown text, then each changelog text, then each setup text. Each phase is sorted by id.
pub(super) struct Changes<'a> {
    texts: Vec<Text<'a>>,
}

/// A printed text, with a heading that names its item.
struct Text<'a> {
    heading: String,
    text: &'a str,
}

impl<'a> Changes<'a> {
    /// The texts for the change from the lock file `lock` to the selected items `items` of the library `library`. Without a lock file, each selected item is new.
    pub(super) fn new(library: &'a Library, items: &[&'a Item], lock: Option<&Lock>) -> Self {
        let mut teardowns: Vec<(&Id, Text)> = Vec::new();
        let mut changelogs: Vec<(&Id, Text)> = Vec::new();
        let mut setups: Vec<(&Id, Text)> = Vec::new();

        for kind in Kind::iter() {
            let ids = lock.into_iter().flat_map(|lock| lock.versions(kind).keys());
            for id in ids {
                if items.iter().any(|item| item.kind == kind && item.id == *id) {
                    continue;
                }

                let heading = format!("Teardown of the {kind} `{id}`");
                let text = match library.get(kind, id) {
                    Some(item) => item.section(Section::Teardown),
                    None => Some(
                        "The library no longer has this item, so `sync` has no teardown text for it.",
                    ),
                };

                if let Some(text) = text {
                    teardowns.push((id, Text { heading, text }));
                }
            }
        }

        for item in items {
            let (kind, id) = (item.kind, &item.id);
            let Some(locked) = lock.and_then(|lock| lock.versions(kind).get(id)) else {
                if let Some(text) = item.section(Section::Setup) {
                    let heading = format!("Setup of the {kind} `{id}`");
                    setups.push((id, Text { heading, text }));
                }
                continue;
            };

            for (version, text) in &item.changelog {
                if version > locked {
                    let heading = format!("Changelog of the {kind} `{id}`, version {version}");
                    changelogs.push((id, Text { heading, text }));
                }
            }
        }

        let mut texts = Vec::new();
        for mut phase in [teardowns, changelogs, setups] {
            phase.sort_by_key(|(id, _)| *id);
            texts.extend(phase.into_iter().map(|(_, text)| text));
        }

        Self { texts }
    }
}

impl fmt::Display for Changes<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, Text { heading, text }) in self.texts.iter().enumerate() {
            if index > 0 {
                f.write_str("\n")?;
            }
            write!(f, "## {heading}\n\n{text}\n")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use patterned_format::{Config, Item, Lock};

    use super::Changes;
    use crate::source::Source;

    #[test]
    fn verbatim_changes_new() {
        let source = Source::fixture();
        let config = Config::parse(r#"choices = ["g/b-rust", "c-rust"]"#).unwrap();
        let items: Vec<&Item> = source.library.select(&config).unwrap();
        let changes = |lock| {
            Changes::new(&source.library, &items, Some(&Lock::parse(lock).unwrap())).to_string()
        };

        assert_eq!(
            changes("patterned = \"0.1.0\"\n[choices]\nc-rust = 1\nd-rust = 1\n\"g/a-rust\" = 1\n"),
            "## Teardown of the choice `d-rust`

The library no longer has this item, so `sync` has no teardown text for it.

## Teardown of the choice `g/a-rust`

Undo A.

## Changelog of the choice `c-rust`, version 2

Change C to 2.

## Changelog of the choice `c-rust`, version 3

Change C to 3.

## Setup of the choice `g/b-rust`

Do B.
",
        );
        assert_eq!(
            changes("patterned = \"0.1.0\"\n[choices]\nc-rust = 2\n\"g/b-rust\" = 1\n"),
            "## Changelog of the choice `c-rust`, version 3\n\nChange C to 3.\n"
        );
        assert_eq!(
            changes(
                "patterned = \"0.1.0\"\n[choices]\nc-rust = 3\n\"g/b-rust\" = 1\n[patterns]\np-rust = 1\n"
            ),
            ""
        );
        assert_eq!(
            Changes::new(&source.library, &items, None).to_string(),
            "## Setup of the choice `g/b-rust`\n\nDo B.\n"
        );
        assert_eq!(
            changes(
                Lock::new(source.release.clone(), items.iter().copied())
                    .to_string()
                    .as_str()
            ),
            ""
        );
    }
}
