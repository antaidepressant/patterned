---
authors:
  - Joern Barthel
contexts: [fintech]
description: Keeps each Rust file well below 500 lines, the tests included, so that a reviewer can read each file completely.
ecosystem: rust
version: 1
---

# Compact files

1. Keep each Rust file well below 500 lines. Count all lines of the file: the code, the test module, the comments and the blank lines.
2. Before a change takes a Rust file past about 500 lines, split the file. Each file of the split is well below 500 lines, not just below the limit.
3. Split a Rust file along its types and the visibility of its items. Move the types into submodules. Keep each type together with the impls that each user of the type needs. Keep an item that only one submodule uses private in that submodule. Keep in the parent module only the items that several submodules share.
4. Move an impl that adds optional functionality into a submodule of its own. Examples are an impl behind a Cargo feature, and the impl of a trait that a caller must import. A type can have several inherent impls in one crate, so this split also works for the methods of one type.
5. When the test module takes a Rust file past the limit, move the test module into a file of its own with `#[cfg(test)] mod tests;`.
6. When neither rule 3 nor rule 4 gives a split, the Rust file can stay above 500 lines.

A reviewer looks for a Rust file above about 500 lines that rule 3 or rule 4 can split, and for a file of a split that is close to 500 lines.

## Rationale

In each project, a reviewer can expect most Rust files to be well below 500 lines. Human reviewers struggle with a large quantity of code in one file. The number 500 is a rough value, not a specific threshold.
