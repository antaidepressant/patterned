use std::path::Path;

use patterned_format::Library;
use semver::Version;

include!(concat!(env!("OUT_DIR"), "/patterned_source.rs"));

/// The skill and the rule that the binary embeds.
pub(crate) struct Source {
    /// Each file of the skill, with its path relative to the skill folder.
    pub(crate) files: &'static [(&'static str, &'static [u8])],
    pub(crate) library: Library,
    /// The release of patterned that this binary is.
    pub(crate) release: Version,
    /// The text of the rule `patterned.md`.
    pub(crate) rule: &'static str,
}

impl Source {
    /// The source that `build.rs` embeds.
    pub(crate) fn embedded() -> Self {
        Self::new(FILES, RULE)
    }

    /// The source of the skill files `files` and of the rule `rule`.
    pub(crate) fn new(files: &'static [(&'static str, &'static [u8])], rule: &'static str) -> Self {
        let paths: Vec<(&Path, &[u8])> = files
            .iter()
            .map(|(path, bytes)| (Path::new(path), *bytes))
            .collect();
        let library = Library::parse(&paths).expect("build.rs checks the library");

        Self {
            files,
            library,
            release: Version::parse(env!("CARGO_PKG_VERSION")).expect("Cargo checks the version"),
            rule,
        }
    }
}
