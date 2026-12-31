use strum::{EnumIter, IntoEnumIterator};

/// A topic of the choices. A project gets one topic file for each topic of its choices.
#[derive(Clone, Copy, Debug, EnumIter, Eq, PartialEq)]
#[non_exhaustive]
pub enum Topic {
    CodeStyle,
    Dependencies,
    Docs,
    Process,
    Testing,
}

impl Topic {
    /// The globs of the files that load the topic file, or `None` when each file loads it.
    pub fn globs(self) -> Option<&'static [&'static str]> {
        match self {
            Self::CodeStyle | Self::Testing => Some(&["**/*.rs"]),
            Self::Dependencies => Some(&["**/Cargo.toml", ".github/workflows/**"]),
            Self::Docs | Self::Process => None,
        }
    }

    /// The name of the topic folder in `library/choices/` and of the topic file.
    pub fn name(self) -> &'static str {
        match self {
            Self::CodeStyle => "code-style",
            Self::Dependencies => "dependencies",
            Self::Docs => "docs",
            Self::Process => "process",
            Self::Testing => "testing",
        }
    }

    /// The topic with the name `name`.
    ///
    /// ```
    /// use patterned_format::Topic;
    ///
    /// assert_eq!(Topic::parse("code-style"), Some(Topic::CodeStyle));
    /// assert_eq!(Topic::parse("tooling"), None);
    /// ```
    pub fn parse(name: &str) -> Option<Self> {
        Self::iter().find(|topic| topic.name() == name)
    }
}
