---
authors:
  - Joern Barthel
checked-by:
  - cargo test --doc
  - rustdoc::broken_intra_doc_links
  - rustdoc::private_intra_doc_links
contexts: [fintech]
description: Keeps the Rust docs short and tested, and allows a plain comment only as a NOTE, a FIXME or a SAFETY comment, so that a reviewer finds a comment only where the code surprises.
ecosystem: rust
version: 1
---

# Terse docs

1. Keep each Rust doc comment as short as possible. State what the item is or does, and do not describe its implementation.
2. When a Rust doc comment holds a code block, make the block pass as a doctest. A doc comment does not always need a code block.
3. Make each link in a Rust doc comment point to a target that exists. The doc of a public item links to no private item, because the public docs do not contain that item.
4. In Rust code, write a plain comment (`//` or `/* */`) only as a `// NOTE:`, a `// FIXME:` or a `// SAFETY:`, in a function body and between items alike. Give all other information to names, types and doc comments.
5. Write a `// NOTE:` in Rust code only where the code does something unexpected, for example a deviation from a standard. State what is unexpected, and why. Do not describe what the code does.
6. Write a `// FIXME:` in Rust code only at a defect that a ticket tracks. Name the ticket in it: `// FIXME: <what the fix changes> (<ticket>)`. Delete the `// FIXME:` with the change that resolves the ticket.

A reviewer looks for a doc that describes the implementation or repeats the signature, for a plain comment that is no `// NOTE:`, `// FIXME:` or `// SAFETY:`, and for a `// FIXME:` whose ticket is resolved. Rule 4 does not apply to a REVIEW marker of the patterned rule, because no commit contains such a marker.

Only `cargo doc` runs the rustdoc lints, and clippy does not. Without `--document-private-items`, `cargo doc` does not check the links in the docs of private items. rustdoc checks no URL, so each URL needs review.

rustdoc runs the doctests of a library target only, and `cargo test --doc` fails in a package without one. Rule 2 thus allows no Rust code block in the docs of a binary target.

## Rationale

In each project, each example in the docs passes as a doctest, and each intra-doc link resolves in the public docs, because `cargo test --doc` and `cargo doc` check them. A doc that does not describe the implementation cannot drift from it, and a reviewer reads less. Each plain comment marks something unexpected, a tracked defect or the safety of `unsafe` code, so each comment deserves the attention of a reviewer.

## Setup

Add `broken_intra_doc_links = "deny"` and `private_intra_doc_links = "deny"` to `[lints.rustdoc]` in `Cargo.toml`. Add `cargo doc --no-deps --document-private-items` to the scripts and to CI. Make sure that the scripts and CI run the doctests of each library target, with `cargo test` or `cargo test --doc`. Then change each doc and each plain comment as the rules describe.

## Teardown

Delete `broken_intra_doc_links` and `private_intra_doc_links` from `[lints.rustdoc]`, and `cargo doc --no-deps --document-private-items` from the scripts and CI.
