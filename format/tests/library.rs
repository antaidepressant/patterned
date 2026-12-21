//! Checks each item file of the library of this repository, and the selections that use it.

use std::fs;
use std::path::Path;

use patterned_format::{Config, Library, Lock};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const SKILL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../.claude/skills/patterned");

#[test]
fn each_item_of_the_library_follows_the_format() {
    let library = Library::read(Path::new(SKILL)).unwrap_or_else(|error| panic!("{error}"));

    assert!(!library.items().is_empty());
}

#[test]
fn each_selection_of_this_repository_resolves() {
    let library = Library::read(Path::new(SKILL)).unwrap_or_else(|error| panic!("{error}"));

    for folder in [
        Path::new(ROOT).to_owned(),
        Path::new(SKILL).join("examples-rust"),
    ] {
        let path = folder.join(Config::FILE);
        let text = fs::read_to_string(&path).unwrap();
        let config =
            Config::parse(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let items = library
            .select(&config)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let lock = Lock::new(semver::Version::new(0, 1, 0), items);

        assert_eq!(Lock::parse(&lock.to_string()).unwrap(), lock);
    }
}
