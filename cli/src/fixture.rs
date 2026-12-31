use crate::source::Source;

/// The files of a small skill for tests: a group `g` with two choices, a choice at version 3 with two changelog texts, and two patterns with their executable examples.
const FILES: &[(&str, &[u8])] = &[
    ("SKILL.md", b"# Skill\n"),
    (
        "examples-rust/pattern/p-rust/Cargo.toml",
        b"[package]\nname = \"p-rust\"\n",
    ),
    (
        "examples-rust/pattern/q-rust/Cargo.toml",
        b"[package]\nname = \"q-rust\"\n",
    ),
    (
        "library/choices/code-style/c-rust.md",
        b"---\ndescription: Does C | D.\necosystem: rust\nversion: 3\n---\n\n# C\n\n1. Rule one of C.\n2. Rule two of C,\n   on two lines.\n\n## Changelog\n\n### 2\n\nChange C to 2.\n\n### 3\n\nChange C to 3.\n",
    ),
    (
        "library/choices/docs/g/a-rust.md",
        b"---\ndescription: Does A.\necosystem: rust\nversion: 1\n---\n\n# A\n\n1. Rule of A.\n\n## Teardown\n\nUndo A.\n",
    ),
    (
        "library/choices/docs/g/b-rust.md",
        b"---\ndescription: Does B.\necosystem: rust\nversion: 1\n---\n\n# B\n\n1. Rule of B.\n\n## Setup\n\nDo B.\n",
    ),
    (
        "library/patterns/p-rust.md",
        b"---\ndescription: Does P.\necosystem: rust\nexample: style-transfer\nversion: 1\n---\n\n# P\n\n1. Rule of P.\n\n## Review\n\nNone.\n\n## Setup\n\nDo P.\n",
    ),
    (
        "library/patterns/q-rust.md",
        b"---\ndescription: \"Does Q,\\non two lines.\"\necosystem: rust\nexample: testing\nversion: 1\n---\n\n# Q\n\n1. Rule of Q.\n\n## Review\n\nNone.\n",
    ),
];

impl Source {
    pub(crate) fn fixture() -> Self {
        Self::new(FILES, "# Rule\n")
    }
}
