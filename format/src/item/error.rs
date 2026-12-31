use std::num::NonZeroU8;

use super::frontmatter::Ecosystem;
use super::kind::Kind;
use super::section::Section;

/// A break of the format of an item file.
#[derive(Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum ItemError {
    #[error("an item at version 1 has no `## Changelog`")]
    ChangelogAtVersionOne,
    #[error("`## Changelog` needs an H3 heading with a version number before each text")]
    ChangelogText,
    #[error("the H3 headings of `## Changelog` must be versions that ascend, from 2 to {version}")]
    ChangelogVersion { version: NonZeroU8 },
    #[error(
        "the text `{text}` follows an HTML comment at the start of a line, and CommonMark reads it as raw HTML: put the comment on a line of its own"
    )]
    CommentText { text: String },
    #[error("the context `{context}` must be lowercase kebab-case")]
    Context { context: String },
    #[error("the key `description` must be one paragraph of Markdown")]
    Description,
    #[error("the changelog text of version {version} is empty")]
    EmptyChangelogText { version: NonZeroU8 },
    #[error("the key `description` must not be empty")]
    EmptyDescription,
    #[error("each entry of the list `{key}` must hold text")]
    EmptyEntry { key: &'static str },
    #[error("a heading is empty")]
    EmptyHeading,
    #[error("`## {section}` has no text")]
    EmptySection { section: Section },
    #[error("the frontmatter breaks its format: {message}")]
    Frontmatter { message: String },
    #[error(
        "an intro must follow the title: a flat numbered list from 1, with one paragraph in each item of the list"
    )]
    Intro,
    #[error("`## Invariant` must be one paragraph")]
    Invariant,
    #[error(
        "the key `{key}` must come before the key `{previous}`: write the keys in alphabetical order"
    )]
    KeyOrder { key: String, previous: String },
    #[error("the link target `{target}` must start with `https://`")]
    LinkTarget { target: String },
    #[error(
        "the block that starts with `{text}` merges into the block before it, because only an HTML comment separates them, and the texts that patterned generates have no HTML comments"
    )]
    MergedBlocks { text: String },
    #[error("a pattern must have the key `example`")]
    MissingExample,
    #[error(
        "the file must start with a YAML frontmatter: a line `---`, the YAML, and a line `---`"
    )]
    MissingFrontmatter,
    #[error("a {kind} must have `## {section}`")]
    MissingSection { kind: Kind, section: Section },
    #[error("the name `{name}` must end with `-{ecosystem}`, the suffix of its ecosystem")]
    MissingSuffix { ecosystem: Ecosystem, name: String },
    #[error("an H1 title must follow the frontmatter")]
    MissingTitle,
    #[error("the name `{name}` must be kebab-case")]
    NotKebabCase { name: String },
    #[error(
        "the path must be `choices/<topic>/<name>.md`, `choices/<topic>/<group>/<name>.md`, `patterns/<name>.md` or `layers/<name>.md`"
    )]
    Path,
    #[error("raw HTML other than an HTML comment is not allowed: `{html}`")]
    RawHtml { html: String },
    #[error("a link reference definition is not allowed: use an inline link")]
    ReferenceDefinition,
    #[error(
        "after the first reserved section, each H1 or H2 heading must be a reserved section, not `{heading}`"
    )]
    ReservedHeading { heading: String },
    #[error("`## Review` must be a numbered list from 1, or the text `None.`")]
    Review,
    #[error("a {kind} must not have `## {section}`")]
    SectionNotAllowed { kind: Kind, section: Section },
    #[error(
        "the reserved sections must come in the order Invariant, Review, Rationale, Misapplications, Setup, Teardown, Changelog, each at most once"
    )]
    SectionOrder,
    #[error(
        "the name `{name}` must not end with `-{suffix}`, because an item with the ecosystem `any` has no suffix"
    )]
    UnexpectedSuffix { name: String, suffix: Ecosystem },
    #[error("the topic `{topic}` does not exist")]
    UnknownTopic { topic: String },
}
