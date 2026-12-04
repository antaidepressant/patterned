---
authors:
  - Joern Barthel
checked-by:
  - clippy::mod_module_files
description: Puts each Rust module into `<name>.rs`, also when it has submodules, so that each file name is the name of its module.
ecosystem: rust
version: 1
---

# Self-named module files

1. Put the code of each Rust module into `<name>.rs`, also when the module has submodules in the folder `<name>/`. Never create a `mod.rs` file outside `tests/`.

## Rationale

In each project, clippy rejects each `mod.rs` file outside `tests/`, so each module `<name>` is at `<name>.rs`. Editor tabs, search results and diffs then name the module.

## Setup

Add `mod_module_files = "deny"` to `[lints.clippy]` in `Cargo.toml`. Move each `<path>/mod.rs` outside `tests/` to `<path>.rs`.

## Teardown

Delete `mod_module_files` from `[lints.clippy]`.
